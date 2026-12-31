//! The menu of the tray icon, also opened by a right click on the cat.
//!
//! Another language makes the menu again: on Linux, the title of a submenu cannot be
//! changed once it is shown.

use std::sync::{Mutex, MutexGuard, PoisonError};

use miau_core::{Choice, Language, Opacity, Settings, Size, Style};
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle, Manager, State, WebviewWindow, Wry};

use crate::diagnostics;
use crate::store::Store;
use crate::studio;
use crate::window;

const TRAY: &str = "miau";
const QUIT: &str = "quit";
const CUSTOMIZE: &str = "customize";
const LOGS: &str = "logs";

/// A choice and the key of its text.
type Entry = (Choice, &'static str);

/// Shortcuts: the studio offers every size in between.
const SIZES: &[Entry] = &[
    (Choice::Size(Size::MINI), "menu.mini"),
    (Choice::Size(Size::SMALL), "menu.small"),
    (Choice::Size(Size::MEDIUM), "menu.medium"),
    (Choice::Size(Size::LARGE), "menu.large"),
    (Choice::Size(Size::HUGE), "menu.huge"),
];
const OPACITIES: &[(Choice, &str)] = &[
    (Choice::Opacity(Opacity::Full), "100%"),
    (Choice::Opacity(Opacity::ThreeQuarters), "75%"),
    (Choice::Opacity(Opacity::Half), "50%"),
];
const STYLES: &[Entry] = &[
    (Choice::Style(Style::Vector), "menu.vector"),
    (Choice::Style(Style::Pixel), "menu.pixel"),
];
const SWITCHES: &[Entry] = &[
    (Choice::ClickThrough, "menu.click_through"),
    (Choice::Visible, "menu.show_pet"),
];

pub(crate) struct CatMenu {
    menu: Menu<Wry>,
    items: Vec<(Choice, CheckMenuItem<Wry>)>,
}

/// The menu in use.
pub(crate) struct CurrentMenu(Mutex<CatMenu>);

impl CurrentMenu {
    fn lock(&self) -> MutexGuard<'_, CatMenu> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Puts a menu together.
struct Builder<'a> {
    app: &'a AppHandle,
    settings: Settings,
    language: Language,
    items: Vec<(Choice, CheckMenuItem<Wry>)>,
}

impl Builder<'_> {
    fn item(&self, id: &str, key: &'static str) -> tauri::Result<MenuItem<Wry>> {
        MenuItem::with_id(self.app, id, self.language.text(key), true, None::<&str>)
    }

    /// `text` is shown as it is, for what is the same in every language.
    fn fixed(&mut self, choice: Choice, text: &str) -> tauri::Result<CheckMenuItem<Wry>> {
        let checked = self.settings.is_selected(choice);
        let item = CheckMenuItem::new(self.app, text, true, checked, None::<&str>)?;
        self.items.push((choice, item.clone()));
        Ok(item)
    }

    fn check(&mut self, (choice, key): Entry) -> tauri::Result<CheckMenuItem<Wry>> {
        self.fixed(choice, self.language.text(key))
    }

    fn submenu(&self, key: &'static str) -> tauri::Result<Submenu<Wry>> {
        Submenu::new(self.app, self.language.text(key), true)
    }

    /// Each language is named in itself, so that it can be found from any other.
    fn languages(&mut self) -> tauri::Result<Submenu<Wry>> {
        let submenu = self.submenu("menu.language")?;
        submenu.append(&self.check((Choice::Language(None), "menu.system_language"))?)?;
        for language in Language::ALL {
            let choice = Choice::Language(Some(language));
            submenu.append(&self.fixed(choice, language.own_name())?)?;
        }
        Ok(submenu)
    }
}

impl CatMenu {
    fn build(app: &AppHandle) -> tauri::Result<Self> {
        let store = app.state::<Store>();
        let mut builder = Builder {
            app,
            settings: store.settings(),
            language: store.language(),
            items: Vec::new(),
        };
        let menu = Menu::new(app)?;
        menu.append(&builder.item(CUSTOMIZE, "menu.customize")?)?;
        let size = builder.submenu("menu.size")?;
        for &entry in SIZES {
            size.append(&builder.check(entry)?)?;
        }
        let opacity = builder.submenu("menu.opacity")?;
        for &(choice, percent) in OPACITIES {
            opacity.append(&builder.fixed(choice, percent)?)?;
        }
        let style = builder.submenu("menu.style")?;
        for &entry in STYLES {
            style.append(&builder.check(entry)?)?;
        }
        for submenu in [size, opacity, style, builder.languages()?] {
            menu.append(&submenu)?;
        }
        for &entry in SWITCHES {
            menu.append(&builder.check(entry)?)?;
        }
        menu.append(&PredefinedMenuItem::separator(app)?)?;
        menu.append(&builder.item(LOGS, "menu.logs")?)?;
        menu.append(&builder.item(QUIT, "menu.quit")?)?;
        Ok(CatMenu {
            menu,
            items: builder.items,
        })
    }

    fn choice(&self, id: &MenuId) -> Option<Choice> {
        let (choice, _) = self.items.iter().find(|(_, item)| item.id() == id)?;
        Some(*choice)
    }

    fn mark(&self, settings: &Settings) -> tauri::Result<()> {
        for (choice, item) in &self.items {
            item.set_checked(settings.is_selected(*choice))?;
        }
        Ok(())
    }
}

pub(crate) fn create(app: &App) -> tauri::Result<()> {
    let menu = CatMenu::build(app.handle())?;
    TrayIconBuilder::with_id(TRAY)
        // macOS paints the shape in the colour of its menu bar; others show it as drawn.
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .menu(&menu.menu)
        .tooltip("MiAu")
        .build(app)?;
    app.manage(CurrentMenu(Mutex::new(menu)));
    app.on_menu_event(choose);
    Ok(())
}

fn choose(app: &AppHandle, event: MenuEvent) {
    if event.id().as_ref() == QUIT {
        app.exit(0);
        return;
    }
    if event.id().as_ref() == CUSTOMIZE {
        studio::open(app);
        return;
    }
    if event.id().as_ref() == LOGS {
        diagnostics::open_folder(app);
        return;
    }
    let current = app.state::<CurrentMenu>();
    let choice = current.lock().choice(event.id());
    let Some(choice) = choice else {
        return;
    };
    take(app, choice);
}

/// Keeps a choice and shows what it changes.
fn take(app: &AppHandle, choice: Choice) {
    let store = app.state::<Store>();
    let before = store.settings().size;
    let settings = store.change(|settings| settings.apply(choice));
    if let Err(error) = refresh(app, &settings, choice, before) {
        log::error!("could not apply a choice: {error}");
    }
}

fn refresh(
    app: &AppHandle,
    settings: &Settings,
    choice: Choice,
    before: Size,
) -> tauri::Result<()> {
    if matches!(choice, Choice::Language(_)) {
        replace(app)?;
        studio::retitle(app)?;
    } else {
        app.state::<CurrentMenu>().lock().mark(settings)?;
    }
    let window = app
        .get_webview_window(window::CAT)
        .ok_or(tauri::Error::WindowNotFound)?;
    if before == settings.size {
        return window::apply(&window, settings);
    }
    window::keep_feet_in_place(&window, before)?;
    window::apply(&window, &app.state::<Store>().settings())
}

/// The size from the bar of the studio. It is here because the menu marks its shortcut.
#[tauri::command]
pub(crate) fn set_size(app: AppHandle, percent: u16) {
    take(&app, Choice::Size(Size::new(percent)));
}

/// Makes the menu again, in the language in use.
fn replace(app: &AppHandle) -> tauri::Result<()> {
    let menu = CatMenu::build(app)?;
    if let Some(tray) = app.tray_by_id(TRAY) {
        tray.set_menu(Some(menu.menu.clone()))?;
    }
    *app.state::<CurrentMenu>().lock() = menu;
    Ok(())
}

#[tauri::command]
pub(crate) fn open_menu(
    window: WebviewWindow,
    current: State<'_, CurrentMenu>,
) -> Result<(), String> {
    // Not locked while it is open: choosing from it reads the menu again.
    let menu = current.lock().menu.clone();
    window.popup_menu(&menu).map_err(|error| error.to_string())
}
