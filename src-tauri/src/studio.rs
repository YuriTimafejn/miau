//! The window where the cat is painted, and the commands it calls.

use std::collections::BTreeMap;
use std::thread;

use miau_core::{Look, Preset, Settings};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::store::Store;

const LABEL: &str = "look";

/// What a window needs to draw the cat.
#[derive(Clone, Serialize)]
pub(crate) struct View {
    #[serde(flatten)]
    settings: Settings,
    colors: BTreeMap<&'static str, String>,
}

impl From<Settings> for View {
    fn from(settings: Settings) -> Self {
        View {
            colors: settings.look.colors(),
            settings,
        }
    }
}

pub(crate) fn open(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        if let Err(error) = window.show().and_then(|()| window.set_focus()) {
            eprintln!("miau: could not show the studio: {error}");
        }
        return;
    }
    let app = app.clone();
    // Building a window inside a menu handler deadlocks on Windows.
    thread::spawn(move || {
        let built = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App("look.html".into()))
            .title("Personalizar gato")
            .inner_size(420.0, 720.0)
            .build();
        if let Err(error) = built {
            eprintln!("miau: could not open the studio: {error}");
        }
    });
}

#[tauri::command]
pub(crate) fn current_settings(store: State<'_, Store>) -> View {
    store.settings().into()
}

#[tauri::command]
pub(crate) fn look_presets() -> Vec<(&'static str, Look)> {
    Preset::ALL
        .into_iter()
        .map(|preset| (name(preset), preset.look()))
        .collect()
}

#[tauri::command]
pub(crate) fn set_look(app: AppHandle, store: State<'_, Store>, look: Look) -> Result<(), String> {
    let view = View::from(store.change(|settings| settings.paint(look)));
    app.emit("settings", view)
        .map_err(|error| error.to_string())
}

fn name(preset: Preset) -> &'static str {
    match preset {
        Preset::Orange => "Laranja",
        Preset::Gray => "Cinza",
        Preset::White => "Branco",
        Preset::Black => "Preto",
        Preset::Tuxedo => "Frajola",
    }
}
