mod closet;
#[cfg(target_os = "macos")]
mod deafness;
mod diagnostics;
mod input;
mod menu;
mod mods;
mod store;
mod studio;
mod window;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Timelike;
use miau_core::{Cat, ModEvent, Reaction};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};

const SLEEP_AFTER: Duration = Duration::from_secs(30);
const TICK: Duration = Duration::from_secs(1);

/// The cat and the clock it lives by, shared by the input and timer threads.
#[derive(Clone)]
struct LiveCat {
    cat: Arc<Mutex<Cat>>,
    started: Instant,
    /// When the listener last gave an event, in milliseconds since `started`.
    heard: Arc<AtomicU64>,
}

impl LiveCat {
    fn new() -> Self {
        LiveCat {
            cat: Arc::new(Mutex::new(Cat::new(SLEEP_AFTER))),
            started: Instant::now(),
            heard: Arc::new(AtomicU64::new(0)),
        }
    }

    fn lock(&self) -> (MutexGuard<'_, Cat>, Duration) {
        let cat = self.cat.lock().unwrap_or_else(PoisonError::into_inner);
        (cat, self.started.elapsed())
    }

    fn hear(&self) {
        let now = self.started.elapsed().as_millis() as u64;
        self.heard.store(now, Ordering::Relaxed);
    }

    /// How long the listener has given nothing.
    #[cfg(target_os = "macos")]
    fn silence(&self) -> Duration {
        let heard = Duration::from_millis(self.heard.load(Ordering::Relaxed));
        self.started.elapsed().saturating_sub(heard)
    }
}

/// Something the cat did because of the person: drawn, and told to the mods.
fn show(app: &AppHandle, reaction: Reaction) {
    emit_reaction(app, reaction);
    if let Some(event) = ModEvent::from_reaction(reaction) {
        app.state::<mods::Mods>().tell(event);
    }
}

fn emit_reaction(app: &AppHandle, reaction: Reaction) {
    if let Err(error) = app.emit_to(window::CAT, "cat", reaction) {
        log::error!("could not send reaction to the window: {error}");
    }
}

/// The window saw a caress.
#[tauri::command]
fn pet(app: AppHandle, live: State<'_, LiveCat>) {
    let reaction = {
        let (mut cat, now) = live.lock();
        cat.pet(now)
    };
    if let Some(reaction) = reaction {
        show(&app, reaction);
    }
}

fn minute_now() -> ModEvent {
    let now = chrono::Local::now();
    ModEvent::Minute {
        hour: now.hour() as u8,
        minute: now.minute() as u8,
    }
}

/// Puts the cat to sleep, tells the mods the time, writes changed settings to disk and
/// watches for the computer waking and, on macOS, for the input being lost.
fn start_timer(app: AppHandle, live: LiveCat) {
    thread::spawn(move || {
        let mut told = minute_now();
        let mut pauses = diagnostics::Pauses::new();
        #[cfg(target_os = "macos")]
        let mut warning = deafness::Warning::default();
        loop {
            thread::sleep(TICK);
            let reaction = {
                let (mut cat, now) = live.lock();
                cat.tick(now)
            };
            if let Some(reaction) = reaction {
                show(&app, reaction);
            }
            let minute = minute_now();
            if minute != told {
                told = minute;
                app.state::<mods::Mods>().tell(minute);
            }
            app.state::<store::Store>().save_changes();
            pauses.tick();
            #[cfg(target_os = "macos")]
            warning.tick(&app, live.silence());
        }
    });
}

pub fn run() {
    let live = LiveCat::new();
    let placed = live.clone();
    tauri::Builder::default()
        .plugin(diagnostics::plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            menu::open_menu,
            menu::set_size,
            studio::current_settings,
            studio::look_presets,
            studio::set_look,
            studio::set_pet,
            studio::list_breeds,
            studio::set_breed,
            studio::set_coat,
            studio::list_items,
            studio::wear,
            studio::dye,
            mods::list_mods,
            mods::set_mod,
            mods::install_mod,
            pet,
        ])
        .on_window_event(move |window, event| window::follow(window, event, &placed))
        .setup(move |app| {
            diagnostics::started(app.handle());
            #[cfg(target_os = "macos")]
            deafness::log_permission();
            let config = app.path().app_config_dir()?;
            let store = store::Store::open(config.clone());
            let enabled = store.settings().mods;
            let mods_folders = mods::ModFolders {
                own: config.join("mods"),
                bundled: app.path().resource_dir()?.join("mods"),
            };
            app.manage(closet::Closet::open(
                config.join("items"),
                mods_folders.clone(),
                &enabled,
            ));
            app.manage(store);
            app.manage(live.clone());
            mods::start(app.handle(), mods_folders, enabled);
            menu::create(app)?;
            window::open(app, &live)?;
            input::start(app.handle().clone(), live.clone());
            start_timer(app.handle().clone(), live);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // Whatever ends the app, keep the last change.
            if let RunEvent::Exit = event {
                log::info!("MiAu closed");
                app.state::<store::Store>().save_changes();
            }
        });
}
