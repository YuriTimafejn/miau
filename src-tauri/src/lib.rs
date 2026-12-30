mod closet;
mod input;
mod menu;
mod mods;
mod store;
mod studio;
mod window;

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
}

impl LiveCat {
    fn new() -> Self {
        LiveCat {
            cat: Arc::new(Mutex::new(Cat::new(SLEEP_AFTER))),
            started: Instant::now(),
        }
    }

    fn lock(&self) -> (MutexGuard<'_, Cat>, Duration) {
        let cat = self.cat.lock().unwrap_or_else(PoisonError::into_inner);
        (cat, self.started.elapsed())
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
        eprintln!("miau: could not send reaction to the window: {error}");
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

/// Puts the cat to sleep, tells the mods the time and writes changed settings to disk.
fn start_timer(app: AppHandle, live: LiveCat) {
    thread::spawn(move || {
        let mut told = minute_now();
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
        }
    });
}

pub fn run() {
    let live = LiveCat::new();
    let placed = live.clone();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            menu::open_menu,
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
                app.state::<store::Store>().save_changes();
            }
        });
}
