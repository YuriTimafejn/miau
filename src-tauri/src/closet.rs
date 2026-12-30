//! Loads the items: the ones inside the app and the folders that people add.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{fs, io};

use miau_core::{BUILT_IN_ITEMS, Item, ItemError, ItemFiles, Wardrobe};

/// Far above any valid drawing: only stops a huge file from being read.
const MAX_FILE_BYTES: u64 = 256 * 1024;

#[derive(Default)]
pub(crate) struct Loaded {
    pub(crate) wardrobe: Wardrobe,
    /// Folders that could not be used, each with the reason.
    pub(crate) rejected: Vec<String>,
}

pub(crate) struct Closet {
    folder: PathBuf,
    loaded: Mutex<Loaded>,
}

impl Closet {
    pub(crate) fn open(folder: PathBuf) -> Self {
        // Made now, so that people can find where to put their items.
        if let Err(error) = fs::create_dir_all(&folder) {
            eprintln!("miau: could not create {}: {error}", folder.display());
        }
        let loaded = Mutex::new(load(&folder));
        Closet { folder, loaded }
    }

    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Loaded> {
        self.loaded.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads the folders again, to see what was added while the app runs.
    pub(crate) fn reload(&self) -> MutexGuard<'_, Loaded> {
        // Read the disk before taking the lock.
        let loaded = load(&self.folder);
        let mut current = self.lock();
        *current = loaded;
        current
    }
}

fn load(folder: &Path) -> Loaded {
    let mut loaded = Loaded::default();
    for (id, files) in BUILT_IN_ITEMS {
        loaded.take(id, Item::parse(id, files));
    }
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("miau: could not read {}: {error}", folder.display());
            return loaded;
        }
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    for path in folders {
        let id = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        loaded.take(&id, read_item(&id, &path));
    }
    loaded
}

impl Loaded {
    fn take(&mut self, id: &str, item: Result<Item, ItemError>) {
        if let Err(error) = item.and_then(|item| self.wardrobe.add(item)) {
            self.rejected.push(format!("{id}: {error}"));
        }
    }
}

fn read_item(id: &str, folder: &Path) -> Result<Item, ItemError> {
    let required = |name: &str| {
        read(&folder.join(name))?.ok_or_else(|| ItemError(format!("falta o arquivo {name}")))
    };
    let manifest = required("item.json")?;
    let awake = required("awake.svg")?;
    let sleeping = read(&folder.join("sleeping.svg"))?;
    let files = ItemFiles {
        manifest: &manifest,
        awake: &awake,
        sleeping: sleeping.as_deref(),
    };
    Item::parse(id, files)
}

/// `None` when the file does not exist.
fn read(file: &Path) -> Result<Option<String>, ItemError> {
    let failed = |error: io::Error| ItemError(format!("{}: {error}", file.display()));
    let size = match fs::metadata(file) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(failed(error)),
    };
    if size > MAX_FILE_BYTES {
        return Err(ItemError(format!("{} é grande demais", file.display())));
    }
    fs::read_to_string(file).map(Some).map_err(failed)
}
