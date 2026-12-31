//! The menu of the tray icon, also opened by a right click on the cat.

use miau_core::{Choice, Opacity, Settings, Size, Style};
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle, Manager, State, WebviewWindow, Wry};

use crate::diagnostics;
use crate::store::Store;
use crate::studio;
use crate::window;

const QUIT: &str = "quit";
const CUSTOMIZE: &str = "customize";
const LOGS: &str = "logs";

type Entry = (Choice, &'static str);

const SIZES: &[Entry] = &[
    (Choice::Size(Size::Small), "Pequeno"),
    (Choice::Size(Size::Medium), "Médio"),
    (Choice::Size(Size::Large), "Grande"),
];
const OPACITIES: &[Entry] = &[
    (Choice::Opacity(Opacity::Full), "100%"),
    (Choice::Opacity(Opacity::ThreeQuarters), "75%"),
    (Choice::Opacity(Opacity::Half), "50%"),
];
const STYLES: &[Entry] = &[
    (Choice::Style(Style::Vector), "Vetor"),
    (Choice::Style(Style::Pixel), "Pixel art"),
];
const SWITCHES: &[Entry] = &[
    (Choice::ClickThrough, "Clique atravessa"),
    (Choice::Visible, "Mostrar pet"),
];

pub(crate) struct CatMenu {
    menu: Menu<Wry>,
    items: Vec<(Choice, CheckMenuItem<Wry>)>,
}

impl CatMenu {
    fn build(app: &App, settings: &Settings) -> tauri::Result<Self> {
        let menu = Menu::new(app)?;
        menu.append(&MenuItem::with_id(
            app,
            CUSTOMIZE,
            "Personalizar pet…",
            true,
            None::<&str>,
        )?)?;
        let mut items = Vec::new();
        let mut check = |(choice, label): Entry| -> tauri::Result<CheckMenuItem<Wry>> {
            let item =
                CheckMenuItem::new(app, label, true, settings.is_selected(choice), None::<&str>)?;
            items.push((choice, item.clone()));
            Ok(item)
        };
        for (title, entries) in [
            ("Tamanho", SIZES),
            ("Opacidade", OPACITIES),
            ("Estilo", STYLES),
        ] {
            let submenu = Submenu::new(app, title, true)?;
            for &entry in entries {
                submenu.append(&check(entry)?)?;
            }
            menu.append(&submenu)?;
        }
        for &entry in SWITCHES {
            menu.append(&check(entry)?)?;
        }
        menu.append(&PredefinedMenuItem::separator(app)?)?;
        menu.append(&MenuItem::with_id(
            app,
            LOGS,
            "Abrir pasta de logs",
            true,
            None::<&str>,
        )?)?;
        menu.append(&MenuItem::with_id(app, QUIT, "Sair", true, None::<&str>)?)?;
        Ok(CatMenu { menu, items })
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
    let menu = CatMenu::build(app, &app.state::<Store>().settings())?;
    TrayIconBuilder::with_id("miau")
        // macOS paints the shape in the colour of its menu bar; others show it as drawn.
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .menu(&menu.menu)
        .tooltip("MiAu")
        .build(app)?;
    app.manage(menu);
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
    let menu = app.state::<CatMenu>();
    let Some(choice) = menu.choice(event.id()) else {
        return;
    };
    let settings = app
        .state::<Store>()
        .change(|settings| settings.apply(choice));
    if let Err(error) = refresh(app, &menu, &settings) {
        log::error!("could not apply the menu choice: {error}");
    }
}

fn refresh(app: &AppHandle, menu: &CatMenu, settings: &Settings) -> tauri::Result<()> {
    menu.mark(settings)?;
    let window = app
        .get_webview_window(window::CAT)
        .ok_or(tauri::Error::WindowNotFound)?;
    window::apply(&window, settings)
}

#[tauri::command]
pub(crate) fn open_menu(window: WebviewWindow, menu: State<'_, CatMenu>) -> Result<(), String> {
    window
        .popup_menu(&menu.menu)
        .map_err(|error| error.to_string())
}
