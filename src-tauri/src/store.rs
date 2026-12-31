//! The settings in memory and in `settings.json`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{fs, io};

use miau_core::{Language, Message, Settings};

pub(crate) struct Store {
    file: PathBuf,
    settings: Mutex<Settings>,
    changed: AtomicBool,
    system_language: Language,
}

impl Store {
    pub(crate) fn open(directory: PathBuf) -> Self {
        let file = directory.join("settings.json");
        Store {
            settings: Mutex::new(load(&file)),
            file,
            changed: AtomicBool::new(false),
            system_language: sys_locale::get_locale()
                .map_or(Language::En, |tag| Language::from_tag(&tag)),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Settings> {
        self.settings.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn settings(&self) -> Settings {
        self.lock().clone()
    }

    /// The one the person chose, or else the one of the system.
    pub(crate) fn language(&self) -> Language {
        self.lock().language.unwrap_or(self.system_language)
    }

    /// A message in the language in use.
    pub(crate) fn say(&self, message: &Message) -> String {
        message.in_language(self.language())
    }

    /// Changes the settings in memory. `save_changes` writes them later.
    pub(crate) fn change(&self, edit: impl FnOnce(&mut Settings)) -> Settings {
        let mut settings = self.lock();
        edit(&mut settings);
        self.changed.store(true, Ordering::Relaxed);
        settings.clone()
    }

    pub(crate) fn save_changes(&self) {
        if !self.changed.swap(false, Ordering::Relaxed) {
            return;
        }
        if let Err(error) = save(&self.file, &self.settings()) {
            log::error!("could not save {}: {error}", self.file.display());
        }
    }
}

fn load(file: &Path) -> Settings {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Settings::default(),
        Err(error) => {
            log::error!("could not read {}: {error}", file.display());
            return Settings::default();
        }
    };
    Settings::from_json(&text).unwrap_or_else(|error| {
        log::warn!("ignoring broken {}: {error}", file.display());
        Settings::default()
    })
}

// Writes beside the file and renames, so a crash never leaves half a file.
fn save(file: &Path, settings: &Settings) -> io::Result<()> {
    let text = settings.to_json()?;
    if let Some(directory) = file.parent() {
        fs::create_dir_all(directory)?;
    }
    let draft = file.with_extension("json.new");
    fs::write(&draft, text)?;
    fs::rename(draft, file)
}
