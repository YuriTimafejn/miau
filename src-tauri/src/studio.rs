//! The window where the cat is painted, and the commands it calls.

use std::collections::BTreeMap;
use std::thread;

use miau_core::{Breed, Color, Item, Language, Look, Message, Pet, Piece, Preset, Settings, Slot};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::closet::Closet;
use crate::mods::Mods;
use crate::store::Store;

const LABEL: &str = "look";

/// What a window needs to draw the cat.
#[derive(Clone, Serialize)]
pub(crate) struct View {
    #[serde(flatten)]
    settings: Settings,
    colors: BTreeMap<&'static str, String>,
    pieces: BTreeMap<Slot, Piece>,
    dancing: bool,
    /// The language in use, also when the person did not choose one.
    locale: Language,
    /// The drawings of the breed of the dog, by part. Absent for a cat or a mutt.
    breed_art: Option<BTreeMap<&'static str, String>>,
}

impl View {
    pub(crate) fn of(app: &AppHandle, settings: Settings) -> Self {
        let mods = app.state::<Mods>();
        // Asked before the closet is locked, so that the two locks are never held together.
        let (lent, dancing) = (mods.lent(), mods.dancing());
        let closet = app.state::<Closet>();
        let loaded = closet.lock();
        let breed_art = settings
            .breed
            .as_ref()
            .filter(|_| settings.pet == Pet::Dog)
            .and_then(|id| loaded.breeds.get(id))
            .map(|breed| breed.art.clone());
        View {
            breed_art,
            dancing,
            locale: app.state::<Store>().language(),
            colors: settings.look.colors(),
            pieces: settings.outfit.pieces(&loaded.wardrobe, &lent),
            settings,
        }
    }
}

/// The items to choose from, and the folders that were refused.
#[derive(Serialize)]
pub(crate) struct Catalog {
    items: Vec<Item>,
    rejected: Vec<String>,
    folder: String,
}

pub(crate) fn open(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        if let Err(error) = window.show().and_then(|()| window.set_focus()) {
            log::error!("could not show the studio: {error}");
        }
        return;
    }
    let app = app.clone();
    // Building a window inside a menu handler deadlocks on Windows.
    thread::spawn(move || {
        let built = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App("look.html".into()))
            .title(title(&app))
            .inner_size(420.0, 720.0)
            .build();
        if let Err(error) = built {
            log::error!("could not open the studio: {error}");
        }
    });
}

#[tauri::command]
pub(crate) fn current_settings(app: AppHandle, store: State<'_, Store>) -> View {
    View::of(&app, store.settings())
}

fn title(app: &AppHandle) -> &'static str {
    app.state::<Store>().language().text("studio.title")
}

/// Puts the open studio in the language in use. Its page reloads by itself.
pub(crate) fn retitle(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(LABEL) {
        Some(window) => window.set_title(title(app)),
        None => Ok(()),
    }
}

// Async: reading the folders must not hold the thread that draws the windows.
#[tauri::command(async)]
pub(crate) fn list_items(closet: State<'_, Closet>, store: State<'_, Store>) -> Catalog {
    let language = store.language();
    let loaded = closet.reload(&store.settings().mods);
    Catalog {
        items: loaded.wardrobe.items().cloned().collect(),
        rejected: loaded
            .rejected
            .iter()
            .map(|reason| reason.in_language(language))
            .collect(),
        folder: closet.folder().display().to_string(),
    }
}

#[tauri::command]
pub(crate) fn look_presets() -> Vec<(Pet, &'static str, Look)> {
    Preset::ALL
        .into_iter()
        .map(|preset| (preset.pet(), name_key(preset), preset.look()))
        .collect()
}

#[tauri::command]
pub(crate) fn set_pet(app: AppHandle, store: State<'_, Store>, pet: Pet) -> Result<(), String> {
    publish(&app, store.change(|settings| settings.choose_pet(pet)))
}

#[tauri::command]
pub(crate) fn set_look(app: AppHandle, store: State<'_, Store>, look: Look) -> Result<(), String> {
    publish(&app, store.change(|settings| settings.paint(look)))
}

/// The breeds that the enabled mods bring.
#[tauri::command]
pub(crate) fn list_breeds(closet: State<'_, Closet>) -> Vec<Breed> {
    closet.lock().breeds.values().cloned().collect()
}

/// Without an id the dog is a mutt again.
#[tauri::command]
pub(crate) fn set_breed(
    app: AppHandle,
    store: State<'_, Store>,
    id: Option<String>,
) -> Result<(), String> {
    let coat = match &id {
        Some(id) => app
            .state::<Closet>()
            .lock()
            .breeds
            .get(id)
            .and_then(|breed| breed.coats.first().map(|coat| coat.look))
            .ok_or_else(|| refuse(&app, Message::new("error.unknown_breed").arg(id)))?,
        None => Pet::Dog.first_look(),
    };
    publish(
        &app,
        store.change(|settings| settings.choose_breed(id, coat)),
    )
}

#[tauri::command]
pub(crate) fn set_coat(app: AppHandle, store: State<'_, Store>, look: Look) -> Result<(), String> {
    publish(&app, store.change(|settings| settings.wear_coat(look)))
}

/// Puts `item` on the cat, or empties the slot when there is none.
#[tauri::command]
pub(crate) fn wear(
    app: AppHandle,
    store: State<'_, Store>,
    slot: Slot,
    item: Option<String>,
) -> Result<(), String> {
    let item = item.map(|id| find(&app, &id)).transpose()?;
    let settings = store.change(|settings| match &item {
        Some(item) => settings.outfit.wear(item),
        None => settings.outfit.take_off(slot),
    });
    publish(&app, settings)
}

#[tauri::command]
pub(crate) fn dye(
    app: AppHandle,
    store: State<'_, Store>,
    item: String,
    key: String,
    color: Color,
) -> Result<(), String> {
    let item = find(&app, &item)?;
    publish(
        &app,
        store.change(|settings| settings.outfit.dye(&item, &key, color)),
    )
}

fn find(app: &AppHandle, id: &str) -> Result<Item, String> {
    let closet = app.state::<Closet>();
    let loaded = closet.lock();
    loaded
        .wardrobe
        .get(id)
        .cloned()
        .ok_or_else(|| refuse(app, Message::new("error.unknown_item").arg(id)))
}

fn refuse(app: &AppHandle, message: Message) -> String {
    app.state::<Store>().say(&message)
}

/// Tells every window about a change.
pub(crate) fn publish(app: &AppHandle, settings: Settings) -> Result<(), String> {
    app.emit("settings", View::of(app, settings))
        .map_err(|error| error.to_string())
}

/// The key of the name of the coat, which the window translates.
fn name_key(preset: Preset) -> &'static str {
    match preset {
        Preset::Orange => "preset.orange",
        Preset::Gray => "preset.gray",
        Preset::White => "preset.white",
        Preset::Black | Preset::DogBlack => "preset.black",
        Preset::Tuxedo => "preset.tuxedo",
        Preset::Caramel => "preset.caramel",
        Preset::Cream => "preset.cream",
        Preset::Chocolate => "preset.chocolate",
        Preset::BlackAndWhite => "preset.black_and_white",
    }
}
