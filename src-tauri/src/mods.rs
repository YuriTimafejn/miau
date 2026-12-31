//! The mods: which are installed, which are on, and the thread that runs their logic.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use miau_core::{
    Lent, LocalText, Message, ModCommand, ModEvent, ModManifest, Reaction, Settings, Slot,
};
use miau_host::{LogicMod, mod_folders};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::closet::{Closet, missing, read_capped};
use crate::store::Store;
use crate::{LiveCat, emit_reaction, studio, window};

const LOGIC: &str = "plugin.wasm";
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
/// Enough for a mod that carries an interpreter.
const MAX_LOGIC_BYTES: u64 = 64 * 1024 * 1024;
/// Events waiting for slow mods. Past this, new ones are dropped.
const QUEUE: usize = 32;

enum Order {
    Tell(ModEvent),
    /// The mods that must be running.
    Run(BTreeSet<String>),
}

/// What lasts only while the app runs.
#[derive(Default)]
struct Live {
    /// Items that mods put on, over the choice of the person.
    lent: Lent,
    /// Why a mod was turned off.
    problems: BTreeMap<String, Message>,
}

/// Where mods are: the ones that people add, and the examples that come inside the app.
#[derive(Clone)]
pub(crate) struct ModFolders {
    pub(crate) own: PathBuf,
    pub(crate) bundled: PathBuf,
}

pub(crate) struct Mods {
    folders: ModFolders,
    orders: SyncSender<Order>,
    live: Mutex<Live>,
}

pub(crate) struct Installed {
    pub(crate) id: String,
    pub(crate) folder: PathBuf,
    pub(crate) manifest: ModManifest,
}

/// The mods of both folders, and why some of them could not be read. A mod that the person
/// added wins over an example of the same name.
pub(crate) fn installed(folders: &ModFolders) -> (Vec<Installed>, Vec<Message>) {
    let mut found = Vec::new();
    let mut rejected = Vec::new();
    for (id, path) in mod_folders(&[&folders.own, &folders.bundled]) {
        let manifest = read_capped(&path.join("mod.json"), MAX_MANIFEST_BYTES)
            .and_then(|read| read.ok_or_else(|| missing("mod.json")))
            .and_then(|bytes| ModManifest::parse(&id, &String::from_utf8_lossy(&bytes)));
        match manifest {
            Ok(manifest) => found.push(Installed {
                id,
                folder: path,
                manifest,
            }),
            Err(error) => rejected.push(error.within(id)),
        }
    }
    (found, rejected)
}

impl Mods {
    fn lock(&self) -> MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn lent(&self) -> BTreeMap<Slot, String> {
        self.lock().lent.by_slot()
    }

    pub(crate) fn dancing(&self) -> bool {
        self.lock().lent.dancing()
    }

    /// Never waits: a slow mod loses events instead of slowing the cat.
    pub(crate) fn tell(&self, event: ModEvent) {
        // A full queue is the expected way to drop an event.
        let _ = self.orders.try_send(Order::Tell(event));
    }

    fn run_only(&self, enabled: BTreeSet<String>) {
        self.lock().lent.keep_only(&enabled);
        if self.orders.send(Order::Run(enabled)).is_err() {
            log::error!("the mods stopped running");
        }
    }
}

/// Registers the mods and starts their thread, running those in `enabled`.
pub(crate) fn start(app: &AppHandle, folders: ModFolders, enabled: BTreeSet<String>) {
    let (orders, received) = sync_channel(QUEUE);
    // Registered before the thread starts: a mod that fails at once looks for it.
    app.manage(Mods {
        folders: folders.clone(),
        orders,
        live: Mutex::default(),
    });
    app.state::<Mods>().run_only(enabled);
    let app = app.clone();
    thread::spawn(move || run(app, &folders, received));
}

/// Owns the loaded mods. Only this thread calls them.
fn run(app: AppHandle, folders: &ModFolders, orders: Receiver<Order>) {
    let mut running: Vec<LogicMod> = Vec::new();
    for order in orders {
        match order {
            Order::Run(enabled) => {
                running.retain(|one| enabled.contains(one.id()));
                // Looked up now: a mod may have been installed while the app runs.
                let found = installed(folders).0;
                for id in enabled {
                    if running.iter().any(|one| one.id() == id) {
                        continue;
                    }
                    let Some(one) = found.iter().find(|one| one.id == id) else {
                        continue;
                    };
                    match load(&one.folder, &id) {
                        Ok(Some(mut loaded)) => {
                            if hand(&app, &mut loaded, &ModEvent::Start) {
                                running.push(loaded);
                            }
                        }
                        Ok(None) => {}
                        Err(error) => turn_off(&app, &id, error),
                    }
                }
            }
            Order::Tell(event) => running.retain_mut(|one| hand(&app, one, &event)),
        }
    }
}

/// Tells one mod and does what it asks. False when the mod failed and was turned off.
fn hand(app: &AppHandle, one: &mut LogicMod, event: &ModEvent) -> bool {
    let done = one
        .tell(event)
        .and_then(|commands| obey_all(app, one.id(), commands));
    match done {
        Ok(()) => true,
        Err(error) => {
            turn_off(app, one.id(), error);
            false
        }
    }
}

/// `None` for a mod that only brings items.
fn load(folder: &Path, id: &str) -> Result<Option<LogicMod>, Message> {
    read_capped(&folder.join(LOGIC), MAX_LOGIC_BYTES)?
        .map(|wasm| LogicMod::load(id, wasm))
        .transpose()
}

/// Runs a reply, and redraws once at most. An error here is the fault of the mod.
fn obey_all(app: &AppHandle, id: &str, commands: Vec<ModCommand>) -> Result<(), Message> {
    let mut changed = false;
    for command in commands {
        changed |= obey(app, id, command)?;
    }
    if changed {
        // A window that cannot be drawn is not the fault of the mod: only log it.
        let settings = app.state::<Store>().settings();
        if let Err(error) = studio::publish(app, settings) {
            log::error!("could not redraw after a mod: {error}");
        }
    }
    Ok(())
}

/// True when the windows must be redrawn: the clothes of the cat or its dancing changed.
fn obey(app: &AppHandle, id: &str, command: ModCommand) -> Result<bool, Message> {
    match command {
        ModCommand::Hearts => show(app, command),
        // The window gets the text of the language in use.
        ModCommand::Say { text } => {
            let language = app.state::<Store>().language();
            let text = LocalText::from(text.get(language));
            show(app, ModCommand::Say { text });
        }
        ModCommand::Wear { item } => {
            let slot: Slot = app
                .state::<Closet>()
                .lock()
                .wardrobe
                .get(&item)
                .map(|found| found.slot)
                .ok_or_else(|| Message::new("error.mod_item").arg(&item))?;
            return Ok(app.state::<Mods>().lock().lent.wear(slot, item));
        }
        ModCommand::TakeOff { item } => {
            return Ok(app.state::<Mods>().lock().lent.take_off(&item));
        }
        ModCommand::Dance => return Ok(app.state::<Mods>().lock().lent.dance(id)),
        ModCommand::StopDancing => {
            return Ok(app.state::<Mods>().lock().lent.stop_dancing(id));
        }
        // What a mod causes is not told back to any mod, so they cannot loop.
        ModCommand::Sleep => {
            let reaction = app.state::<LiveCat>().lock().0.nap();
            reaction.into_iter().for_each(|one| emit_reaction(app, one));
        }
        ModCommand::Wake => {
            let reaction: Option<Reaction> = {
                let cat = app.state::<LiveCat>();
                let (mut cat, now) = cat.lock();
                cat.activity(now)
            };
            reaction.into_iter().for_each(|one| emit_reaction(app, one));
        }
    }
    Ok(false)
}

/// Only `say` and `hearts` reach the window.
fn show(app: &AppHandle, command: ModCommand) {
    if let Err(error) = app.emit_to(window::CAT, "mod", command) {
        log::error!("could not send the mod request to the window: {error}");
    }
}

/// A mod that failed stays off, with the reason shown in the studio.
fn turn_off(app: &AppHandle, id: &str, error: Message) {
    log::warn!("mod {id} turned off: {error}");
    let mut was_on = false;
    let settings = app
        .state::<Store>()
        .change(|settings| was_on = settings.mods.remove(id));
    // Events still queued for a mod that the person turned off are not its fault.
    if !was_on {
        return;
    }
    let mods = app.state::<Mods>();
    {
        let mut live = mods.lock();
        live.problems.insert(id.to_string(), error);
        live.lent.keep_only(&settings.mods);
    }
    drop(app.state::<Closet>().reload(&settings.mods));
    // The studio lists the mods once: ask it to read them again.
    let told = app.emit("mods", ()).map_err(|error| error.to_string());
    if let Err(error) = told.and_then(|()| studio::publish(app, settings)) {
        log::error!("could not redraw after turning a mod off: {error}");
    }
}

#[derive(Serialize)]
pub(crate) struct Card {
    id: String,
    #[serde(flatten)]
    manifest: ModManifest,
    enabled: bool,
    problem: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct ModList {
    mods: Vec<Card>,
    rejected: Vec<String>,
    folder: String,
}

// Async: reading the folders must not hold the thread that draws the windows.
#[tauri::command(async)]
pub(crate) fn list_mods(mods: State<'_, Mods>, store: State<'_, Store>) -> ModList {
    let (found, rejected) = installed(&mods.folders);
    let enabled = store.settings().mods;
    let language = store.language();
    let live = mods.lock();
    let cards = found
        .into_iter()
        .map(|found| Card {
            enabled: enabled.contains(&found.id),
            problem: live
                .problems
                .get(&found.id)
                .map(|problem| problem.in_language(language)),
            manifest: found.manifest,
            id: found.id,
        })
        .collect();
    ModList {
        mods: cards,
        rejected: rejected
            .iter()
            .map(|reason| reason.in_language(language))
            .collect(),
        folder: mods.folders.own.display().to_string(),
    }
}

#[tauri::command(async)]
pub(crate) fn set_mod(app: AppHandle, id: String, enabled: bool) -> Result<(), String> {
    let mods = app.state::<Mods>();
    if enabled
        && !installed(&mods.folders)
            .0
            .iter()
            .any(|found| found.id == id)
    {
        let missing = Message::new("error.mod_not_found").arg(id);
        return Err(app.state::<Store>().say(&missing));
    }
    mods.lock().problems.remove(&id);
    let settings = app.state::<Store>().change(|settings| {
        if enabled {
            settings.mods.insert(id);
        } else {
            settings.mods.remove(&id);
        }
    });
    use_mods(&app, settings)
}

/// Loads what the mods that are on bring, runs them and redraws.
fn use_mods(app: &AppHandle, settings: Settings) -> Result<(), String> {
    // The items come first: a mod may wear one on its first event.
    drop(app.state::<Closet>().reload(&settings.mods));
    app.state::<Mods>().run_only(settings.mods.clone());
    studio::publish(app, settings)
}

/// Asks for a `.zip` file and installs its mods. `None` when the person gives up.
// Async: the file window blocks the thread that waits for it.
#[tauri::command(async)]
pub(crate) fn install_mod(app: AppHandle) -> Result<Option<Vec<String>>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Mod (.zip)", &["zip"])
        .blocking_pick_file();
    let Some(picked) = picked else {
        return Ok(None);
    };
    let file = picked.into_path().map_err(|error| error.to_string())?;
    let mods = app.state::<Mods>();
    let added = miau_host::install(&file, &mods.folders.own)
        .map_err(|error| app.state::<Store>().say(&error))?;
    // New code runs only after the person switches it on again.
    let settings = app
        .state::<Store>()
        .change(|settings| settings.mods.retain(|id| !added.contains(id)));
    mods.lock().problems.retain(|id, _| !added.contains(id));
    use_mods(&app, settings)?;
    Ok(Some(added))
}
