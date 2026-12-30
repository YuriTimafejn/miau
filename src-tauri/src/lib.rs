mod closet;
mod input;
mod menu;
mod store;
mod studio;
mod window;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use miau_core::{Cat, Reaction};
use tauri::{AppHandle, Emitter, Manager, RunEvent};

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

fn show(app: &AppHandle, reaction: Reaction) {
    if let Err(error) = app.emit_to(window::CAT, "cat", reaction) {
        eprintln!("miau: could not send reaction to the window: {error}");
    }
}

/// Puts the cat to sleep and writes changed settings to disk.
fn start_timer(app: AppHandle, live: LiveCat) {
    thread::spawn(move || {
        loop {
            thread::sleep(TICK);
            let reaction = {
                let (mut cat, now) = live.lock();
                cat.tick(now)
            };
            if let Some(reaction) = reaction {
                show(&app, reaction);
            }
            app.state::<store::Store>().save_changes();
        }
    });
}

pub fn run() {
    let live = LiveCat::new();
    let placed = live.clone();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            menu::open_menu,
            studio::current_settings,
            studio::look_presets,
            studio::set_look,
            studio::list_items,
            studio::wear,
            studio::dye,
        ])
        .on_window_event(move |window, event| window::follow(window, event, &placed))
        .setup(move |app| {
            let config = app.path().app_config_dir()?;
            app.manage(closet::Closet::open(config.join("items")));
            app.manage(store::Store::open(config));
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
