//! macOS can stop giving the input to the app while the settings still show it as
//! allowed. The app then warns the person.

use std::time::Duration;

use miau_core::{Hearing, HearingChange};
use objc2_core_graphics::{
    CGEventSource, CGEventSourceStateID, CGEventType, CGPreflightListenEventAccess,
};
use tauri::{AppHandle, Emitter};

use crate::window;

const WARNING: &str = "Não estou sentindo o teclado. Veja Monitoramento de Entrada.";
/// The kinds of input that the listener receives.
const HEARD: [CGEventType; 5] = [
    CGEventType::KeyDown,
    CGEventType::MouseMoved,
    CGEventType::LeftMouseDown,
    CGEventType::RightMouseDown,
    CGEventType::ScrollWheel,
];

fn system_idle() -> Duration {
    let seconds = HEARD
        .into_iter()
        .map(|kind| {
            CGEventSource::seconds_since_last_event_type(CGEventSourceStateID::HIDSystemState, kind)
        })
        .fold(f64::INFINITY, f64::min);
    Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX / 2)
}

pub(crate) fn log_permission() {
    log::info!(
        "input monitoring allowed: {}",
        CGPreflightListenEventAccess()
    );
}

#[derive(Default)]
pub(crate) struct Warning {
    hearing: Hearing,
    shown: bool,
}

impl Warning {
    /// Call once a second.
    pub(crate) fn tick(&mut self, app: &AppHandle, app_silence: Duration) {
        match self.hearing.check(system_idle(), app_silence) {
            Some(HearingChange::Lost) => {
                log::warn!("the system sees input that the app does not receive");
                log_permission();
                // Once per run: the person was told.
                if !std::mem::replace(&mut self.shown, true) {
                    notify(app, Some(WARNING));
                }
            }
            Some(HearingChange::Back) => {
                log::info!("the input is back");
                notify(app, None);
            }
            None => {}
        }
    }
}

/// `None` takes the warning away.
fn notify(app: &AppHandle, text: Option<&str>) {
    if let Err(error) = app.emit_to(window::CAT, "notice", text) {
        log::error!("could not show the warning: {error}");
    }
}
