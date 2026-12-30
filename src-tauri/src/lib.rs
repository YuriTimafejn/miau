mod input;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use miau_core::{Cat, Reaction};
use tauri::{AppHandle, Emitter, LogicalSize, Manager};

const SLEEP_AFTER: Duration = Duration::from_secs(30);
const TICK: Duration = Duration::from_secs(1);
/// Same size as the art in `src/art/cat.svg`.
const WINDOW_SIZE: LogicalSize<f64> = LogicalSize::new(240.0, 200.0);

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
    if let Err(error) = app.emit("cat", reaction) {
        eprintln!("miau: could not send reaction to the window: {error}");
    }
}

/// The window starts hidden: on some Linux window managers, a visible window keeps the
/// height of the title bar that it never shows.
fn show_window(app: &tauri::App) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Err(tauri::Error::WindowNotFound);
    };
    window.set_size(WINDOW_SIZE)?;
    window.show()
}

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
        }
    });
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let live = LiveCat::new();
            input::start(app.handle().clone(), live.clone());
            start_timer(app.handle().clone(), live);
            show_window(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
