//! The cat's window: size, place and whether clicks go through it.

use miau_core::{Area, Settings, Size};
use tauri::{
    App, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, Window,
    WindowEvent,
};

use crate::LiveCat;
use crate::store::Store;
use crate::studio::View;

/// The label of the cat window, as in `tauri.conf.json`.
pub(crate) const CAT: &str = "main";
/// Same size as the art in `src/art/cat.svg`.
const ART_SIZE: (f64, f64) = (240.0, 200.0);
/// Height of the face inside the art, as a fraction of it. The eyes look from here.
const FACE_HEIGHT: f64 = 0.38;

pub(crate) fn open(app: &App, live: &LiveCat) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(CAT) else {
        return Err(tauri::Error::WindowNotFound);
    };
    let settings = app.state::<Store>().settings();
    let size = size_of(settings.size);
    // The window starts hidden: on some Linux window managers, a visible window keeps the
    // height of the title bar that it never shows.
    resize(&window, size)?;
    // A screen may be gone since the last run: forget a place nobody can reach.
    let position = saved_position(&window, &settings, size)?;
    let settings = app
        .state::<Store>()
        .change(|settings| settings.position = position);
    place(&window, &settings)?;
    apply(&window, &settings)?;
    watch_from(live, &window.as_ref().window())
}

/// Locks the window at `size`. It stays resizable for the system: GTK keeps a window that
/// is not resizable at 200x200 or more, which would hide the small size.
fn resize(window: &WebviewWindow, size: LogicalSize<f64>) -> tauri::Result<()> {
    window.set_min_size(None::<LogicalSize<f64>>)?;
    window.set_max_size(None::<LogicalSize<f64>>)?;
    window.set_size(size)?;
    window.set_min_size(Some(size))?;
    window.set_max_size(Some(size))
}

/// Puts the window where the person left it.
fn place(window: &WebviewWindow, settings: &Settings) -> tauri::Result<()> {
    match settings.position {
        Some((x, y)) => window.set_position(PhysicalPosition::new(x, y)),
        None => Ok(()),
    }
}

/// Moves the window before it changes from `before` to the size in the settings.
pub(crate) fn keep_feet_in_place(window: &WebviewWindow, before: Size) -> tauri::Result<()> {
    let store = window.state::<Store>();
    let factor = window.scale_factor()?;
    let pixels = |size: Size| {
        let physical: PhysicalSize<u32> = size_of(size).to_physical(factor);
        (physical.width, physical.height)
    };
    let after = store.settings().size;
    store.change(|settings| {
        let moved = settings.position_after_resize(pixels(before), pixels(after));
        settings.position = moved;
    });
    Ok(())
}

/// Applies a change made in the menu or in the studio.
pub(crate) fn apply(window: &WebviewWindow, settings: &Settings) -> tauri::Result<()> {
    resize(window, size_of(settings.size))?;
    if settings.visible {
        window.show()?;
        // Window managers may move a window each time they show it.
        place(window, settings)?;
        window.set_ignore_cursor_events(settings.click_through)?;
    } else {
        window.hide()?;
    }
    window.emit("settings", View::of(window.app_handle(), settings.clone()))
}

/// Remembers where the person left the cat, and tells its eyes where they are.
pub(crate) fn follow(window: &Window, event: &WindowEvent, live: &LiveCat) {
    // Only the cat has a place to remember. A hidden window reports places that nobody chose.
    if window.label() != CAT || !window.is_visible().unwrap_or(false) {
        return;
    }
    match event {
        WindowEvent::Moved(position) => {
            window
                .state::<Store>()
                .change(|settings| settings.position = Some((position.x, position.y)));
        }
        WindowEvent::Resized(_) => {}
        _ => return,
    }
    if let Err(error) = watch_from(live, window) {
        log::error!("could not measure the window: {error}");
    }
}

fn size_of(size: Size) -> LogicalSize<f64> {
    let scale = size.scale();
    LogicalSize::new(ART_SIZE.0 * scale, ART_SIZE.1 * scale)
}

fn saved_position(
    window: &WebviewWindow,
    settings: &Settings,
    size: LogicalSize<f64>,
) -> tauri::Result<Option<(i32, i32)>> {
    let screens: Vec<Area> = window
        .available_monitors()?
        .iter()
        .map(|monitor| Area {
            x: monitor.position().x,
            y: monitor.position().y,
            width: monitor.size().width,
            height: monitor.size().height,
        })
        .collect();
    let physical: PhysicalSize<u32> = size.to_physical(window.scale_factor()?);
    Ok(settings.reachable_position((physical.width, physical.height), &screens))
}

fn watch_from(live: &LiveCat, window: &Window) -> tauri::Result<()> {
    // The pointer comes in the units of the operating system: points on macOS, pixels elsewhere.
    let units = if cfg!(target_os = "macos") {
        window.scale_factor()?
    } else {
        1.0
    };
    let position = window.outer_position()?.to_logical::<f64>(units);
    let size = window.outer_size()?.to_logical::<f64>(units);
    let face = (
        position.x + size.width / 2.0,
        position.y + size.height * FACE_HEIGHT,
    );
    let (mut cat, _) = live.lock();
    cat.placed_at(face);
    Ok(())
}
