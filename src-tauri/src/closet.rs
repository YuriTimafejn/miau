//! Loads the items: the ones inside the app and the folders that people add.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{fs, io};

use miau_core::{BREED_PARTS, BUILT_IN_ITEMS, Breed, Item, ItemError, ItemFiles, Wardrobe};

use crate::mods::{self, ModFolders};

/// Far above any valid drawing: only stops a huge file from being read.
const MAX_FILE_BYTES: u64 = 256 * 1024;

#[derive(Default)]
pub(crate) struct Loaded {
    pub(crate) wardrobe: Wardrobe,
    /// By id. Only mods bring breeds.
    pub(crate) breeds: BTreeMap<String, Breed>,
    /// Folders that could not be used, each with the reason.
    pub(crate) rejected: Vec<String>,
}

pub(crate) struct Closet {
    folder: PathBuf,
    mods: ModFolders,
    loaded: Mutex<Loaded>,
}

impl Closet {
    /// `enabled` are the mods whose items can be worn.
    pub(crate) fn open(folder: PathBuf, mods: ModFolders, enabled: &BTreeSet<String>) -> Self {
        // Made now, so that people can find where to put their items and mods.
        for made in [&folder, &mods.own] {
            if let Err(error) = fs::create_dir_all(made) {
                eprintln!("miau: could not create {}: {error}", made.display());
            }
        }
        let loaded = Mutex::new(load(&folder, &mods, enabled));
        Closet {
            folder,
            mods,
            loaded,
        }
    }

    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Loaded> {
        self.loaded.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads the folders again, to see what was added while the app runs.
    pub(crate) fn reload(&self, enabled: &BTreeSet<String>) -> MutexGuard<'_, Loaded> {
        // Read the disk before taking the lock.
        let loaded = load(&self.folder, &self.mods, enabled);
        let mut current = self.lock();
        *current = loaded;
        current
    }
}

fn load(folder: &Path, mods: &ModFolders, enabled: &BTreeSet<String>) -> Loaded {
    let mut loaded = Loaded::default();
    for (id, files) in BUILT_IN_ITEMS {
        loaded.take(id, Item::parse(id, files));
    }
    loaded.take_folder(folder, None);
    let (found, _) = mods::installed(mods);
    for one in found.iter().filter(|one| enabled.contains(&one.id)) {
        let items = one.folder.join("items");
        if items.is_dir() {
            loaded.take_folder(&items, Some(&one.id));
        }
        let breeds = one.folder.join("breeds");
        if breeds.is_dir() {
            loaded.take_breeds(&breeds, &one.id);
        }
    }
    loaded
}

impl Loaded {
    /// Each folder inside `folder` is an item. `owner` is the mod that brought them.
    fn take_folder(&mut self, folder: &Path, owner: Option<&str>) {
        for (name, path) in subfolders(folder) {
            let item = read_item(&name, &path);
            match owner {
                Some(owner) => {
                    let item = item.map(|item| item.owned_by(owner));
                    self.take(&format!("{owner}/{name}"), item);
                }
                None => self.take(&name, item),
            }
        }
    }

    fn take_breeds(&mut self, folder: &Path, owner: &str) {
        for (name, path) in subfolders(folder) {
            match read_breed(&name, &path) {
                Ok(breed) => {
                    let breed = breed.owned_by(owner);
                    self.breeds.insert(breed.id.clone(), breed);
                }
                Err(error) => self.rejected.push(format!("{owner}/{name}: {error}")),
            }
        }
    }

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

fn read_breed(id: &str, folder: &Path) -> Result<Breed, ItemError> {
    let manifest = read(&folder.join("breed.json"))?
        .ok_or_else(|| ItemError("falta o arquivo breed.json".into()))?;
    let mut drawings = BTreeMap::new();
    for part in BREED_PARTS {
        if let Some(drawing) = read(&folder.join(format!("{part}.svg")))? {
            drawings.insert(part.to_string(), drawing);
        }
    }
    Breed::parse(id, &manifest, &drawings)
}

/// The folders inside `folder`, by name.
pub(crate) fn subfolders(folder: &Path) -> Vec<(String, PathBuf)> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("miau: could not read {}: {error}", folder.display());
            return Vec::new();
        }
    };
    let mut found: Vec<(String, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .collect();
    found.sort();
    found
}

/// A file that people provide, no larger than `limit`. `None` when it does not exist.
pub(crate) fn read_capped(file: &Path, limit: u64) -> Result<Option<Vec<u8>>, String> {
    let failed = |error: io::Error| format!("{}: {error}", file.display());
    let size = match fs::metadata(file) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(failed(error)),
    };
    if size > limit {
        return Err(format!("{} é grande demais", file.display()));
    }
    fs::read(file).map(Some).map_err(failed)
}

/// `None` when the file does not exist.
fn read(file: &Path) -> Result<Option<String>, ItemError> {
    read_capped(file, MAX_FILE_BYTES)
        .map_err(ItemError)?
        .map(String::from_utf8)
        .transpose()
        .map_err(|_| ItemError(format!("{} não é texto", file.display())))
}
