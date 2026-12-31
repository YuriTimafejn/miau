//! The log file, for when something fails on another person's computer. It holds rare
//! events only: never keys, key counts or the pointer.

use std::time::{Duration, SystemTime};

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};
use tauri_plugin_opener::OpenerExt;

const MAX_LOG_BYTES: u128 = 1_000_000;
/// The timer ticks each second: a longer gap means the computer slept.
const PAUSE: Duration = Duration::from_secs(30);

pub(crate) fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .targets([
            Target::new(TargetKind::Stderr),
            Target::new(TargetKind::LogDir { file_name: None }),
        ])
        // Libraries only report problems.
        .level(log::LevelFilter::Warn)
        .level_for("miau_lib", log::LevelFilter::Info)
        .max_file_size(MAX_LOG_BYTES)
        .rotation_strategy(RotationStrategy::KeepOne)
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .build()
}

pub(crate) fn started(app: &AppHandle) {
    log::info!(
        "MiAu {} started on {} {}",
        app.package_info().version,
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
}

pub(crate) fn open_folder(app: &AppHandle) {
    let opened = app
        .path()
        .app_log_dir()
        .map_err(|error| error.to_string())
        .and_then(|folder| {
            app.opener()
                .open_path(folder.display().to_string(), None::<&str>)
                .map_err(|error| error.to_string())
        });
    if let Err(error) = opened {
        log::error!("could not open the log folder: {error}");
    }
}

/// Logs that the computer woke up, seen as a jump of the wall clock between two ticks.
pub(crate) struct Pauses {
    last_tick: SystemTime,
}

impl Pauses {
    pub(crate) fn new() -> Self {
        Pauses {
            last_tick: SystemTime::now(),
        }
    }

    pub(crate) fn tick(&mut self) {
        let now = SystemTime::now();
        // A clock set back gives an error: not a pause.
        if let Ok(gap) = now.duration_since(self.last_tick)
            && gap > PAUSE
        {
            log::info!("back after a pause of {} s", gap.as_secs());
        }
        self.last_tick = now;
    }
}
