//! The mod folders, and mods that arrive as a `.zip` file. The file comes from someone else:
//! nothing in it is written outside the folder of its mod.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use miau_core::ModManifest;
use zip::ZipArchive;

const MANIFEST: &str = "mod.json";
/// Room for a few mods that carry an interpreter, and far less than what fills a disk.
const MAX_UNPACKED_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ENTRIES: usize = 2000;
/// `mod.json` itself, inside the folder of the mod, inside a folder that wraps the package.
const MAX_MANIFEST_DEPTH: usize = 3;

type Archive = ZipArchive<File>;

/// Installs every mod in `archive` into `mods`, and says which. A mod is a folder with `mod.json`.
/// Either all of them are installed or none.
pub fn install(archive: &Path, mods: &Path) -> Result<Vec<String>, String> {
    install_within(archive, mods, MAX_UNPACKED_BYTES)
}

fn install_within(archive: &Path, mods: &Path, limit: u64) -> Result<Vec<String>, String> {
    let mut zip = File::open(archive)
        .map_err(|error| error.to_string())
        .and_then(|file| ZipArchive::new(file).map_err(|error| error.to_string()))
        .map_err(|error| format!("não é um arquivo .zip: {error}"))?;
    if zip.len() > MAX_ENTRIES {
        return Err("o pacote tem arquivos demais".into());
    }
    let files = paths(&mut zip)?;
    let found = roots(&mut zip, &files, &stem(archive))?;

    // Unpacked aside first, so that a failure leaves the installed mods as they were.
    let staging = mods.join(".instalando");
    let done = unpack(&mut zip, &files, &found, &staging, limit)
        .and_then(|()| move_into(&staging, mods, found.keys()));
    // Nothing to do if it cannot be removed: the next install removes it.
    let _ = fs::remove_dir_all(&staging);
    done.map(|()| found.into_keys().collect())
}

/// The path of each file entry, by index. Refuses a path that could leave its folder.
fn paths(zip: &mut Archive) -> Result<Vec<(usize, PathBuf)>, String> {
    let mut found = Vec::new();
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(|error| error.to_string())?;
        if entry.is_dir() || entry.is_symlink() {
            continue;
        }
        let name = entry.name().map_err(|error| error.to_string())?;
        let path = PathBuf::from(name.as_ref());
        if !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(format!("caminho não permitido no pacote: {name}"));
        }
        // Compressing a folder on macOS adds a second copy of the names here.
        if !path.starts_with("__MACOSX") {
            found.push((index, path));
        }
    }
    Ok(found)
}

/// The folder of each mod inside the package, by the name the mod will have.
fn roots(
    zip: &mut Archive,
    files: &[(usize, PathBuf)],
    stem: &str,
) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut found = BTreeMap::new();
    let manifests = files.iter().filter(|(_, path)| {
        path.ends_with(MANIFEST) && path.components().count() <= MAX_MANIFEST_DEPTH
    });
    for (index, path) in manifests {
        let root = path.parent().unwrap_or(Path::new("")).to_path_buf();
        let id = match root.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => stem.to_string(),
        };
        let mut text = String::new();
        zip.by_index(*index)
            .map_err(|error| error.to_string())?
            .take(64 * 1024)
            .read_to_string(&mut text)
            .map_err(|error| format!("{id}: {error}"))?;
        ModManifest::parse(&id, &text).map_err(|error| format!("{id}: {error}"))?;
        if found.insert(id.clone(), root).is_some() {
            return Err(format!("{id}: o pacote tem duas vezes o mesmo mod"));
        }
    }
    if found.is_empty() {
        return Err("o pacote não tem nenhum mod (falta o arquivo mod.json)".into());
    }
    Ok(found)
}

fn unpack(
    zip: &mut Archive,
    files: &[(usize, PathBuf)],
    roots: &BTreeMap<String, PathBuf>,
    staging: &Path,
    limit: u64,
) -> Result<(), String> {
    let failed = |error: io::Error| format!("não foi possível gravar o mod: {error}");
    let mut left = limit;
    for (index, path) in files {
        let Some((id, inside)) = roots
            .iter()
            .find_map(|(id, root)| Some((id, path.strip_prefix(root).ok()?)))
        else {
            continue;
        };
        let target = staging.join(id).join(inside);
        fs::create_dir_all(target.parent().unwrap_or(staging)).map_err(failed)?;
        let entry = zip.by_index(*index).map_err(|error| error.to_string())?;
        // The sizes written in the file are not trusted: what comes out is counted.
        let mut output = File::create(&target).map_err(failed)?;
        let written = io::copy(&mut entry.take(left + 1), &mut output).map_err(failed)?;
        left = left
            .checked_sub(written)
            .ok_or("o pacote é grande demais")?;
    }
    Ok(())
}

fn move_into<'a>(
    staging: &Path,
    mods: &Path,
    ids: impl Iterator<Item = &'a String>,
) -> Result<(), String> {
    for id in ids {
        let target = mods.join(id);
        if target.exists() {
            fs::remove_dir_all(&target)
                .map_err(|error| format!("{id}: não foi possível trocar o mod: {error}"))?;
        }
        fs::rename(staging.join(id), target)
            .map_err(|error| format!("{id}: não foi possível instalar: {error}"))?;
    }
    Ok(())
}

fn stem(file: &Path) -> String {
    file.file_stem()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// The mod folders in each of `folders`, by name. An earlier folder wins over a later one.
pub fn mod_folders(folders: &[&Path]) -> Vec<(String, PathBuf)> {
    let mut found = BTreeMap::new();
    for folder in folders {
        // A folder that does not exist has no mods.
        let Ok(entries) = fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_dir() && !name.starts_with('.') {
                found.entry(name).or_insert_with(|| entry.path());
            }
        }
    }
    found.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use tempfile::TempDir;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;

    const MANIFEST: &str = r#"{"api":1,"name":"Teste"}"#;

    fn package(folder: &TempDir, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let path = folder.path().join(name);
        let mut zip = ZipWriter::new(fs::File::create(&path).unwrap());
        for (file, text) in files {
            zip.start_file(*file, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    fn setup() -> (TempDir, PathBuf) {
        let folder = TempDir::new().unwrap();
        let mods = folder.path().join("mods");
        fs::create_dir(&mods).unwrap();
        (folder, mods)
    }

    fn entries(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn installs_every_mod_of_a_package_and_nothing_else() {
        let (folder, mods) = setup();
        let zip = package(
            &folder,
            "pacote.zip",
            &[
                ("um/mod.json", MANIFEST),
                ("um/items/laco/item.json", "{}"),
                ("Pacote/dois/mod.json", MANIFEST),
                ("__MACOSX/um/mod.json", "junk"),
                ("leia-me.txt", "junk"),
            ],
        );

        assert_eq!(install(&zip, &mods).unwrap(), ["dois", "um"]);
        assert_eq!(entries(&mods), ["dois", "um"]);
        assert!(mods.join("um/items/laco/item.json").is_file());
    }

    #[test]
    fn a_mod_zipped_without_its_folder_takes_the_name_of_the_file() {
        let (folder, mods) = setup();
        let zip = package(&folder, "Meu-Mod.zip", &[("mod.json", MANIFEST)]);

        assert_eq!(install(&zip, &mods).unwrap(), ["meu-mod"]);
    }

    #[test]
    fn an_installed_mod_is_replaced() {
        let (folder, mods) = setup();
        fs::create_dir(mods.join("um")).unwrap();
        fs::write(mods.join("um/velho.txt"), "").unwrap();
        let zip = package(&folder, "um.zip", &[("um/mod.json", MANIFEST)]);

        install(&zip, &mods).unwrap();

        assert_eq!(entries(&mods.join("um")), ["mod.json"]);
    }

    #[test]
    fn refuses_a_package_without_mods() {
        let (folder, mods) = setup();
        let zip = package(&folder, "nada.zip", &[("leia-me.txt", "oi")]);

        assert!(install(&zip, &mods).unwrap_err().contains("mod.json"));
    }

    #[test]
    fn one_bad_mod_installs_none() {
        let (folder, mods) = setup();
        let newer = r#"{"api":999,"name":"Futuro"}"#;
        let zip = package(
            &folder,
            "p.zip",
            &[("um/mod.json", MANIFEST), ("dois/mod.json", newer)],
        );

        assert!(install(&zip, &mods).is_err());
        assert!(entries(&mods).is_empty());
    }

    #[test]
    fn refuses_a_file_that_leaves_its_folder() {
        let (folder, mods) = setup();
        let zip = package(
            &folder,
            "p.zip",
            &[("um/mod.json", MANIFEST), ("um/../../fora.txt", "mal")],
        );

        assert!(install(&zip, &mods).is_err());
        assert!(!folder.path().join("fora.txt").exists());
        assert!(entries(&mods).is_empty());
    }

    #[test]
    fn refuses_more_content_than_the_limit() {
        let (folder, mods) = setup();
        let zip = package(
            &folder,
            "p.zip",
            &[("um/mod.json", MANIFEST), ("um/a", "12345")],
        );

        assert!(install_within(&zip, &mods, 10).is_err());
        assert!(entries(&mods).is_empty());
    }

    #[test]
    fn a_folder_of_the_person_wins_over_one_that_came_with_the_app() {
        let (folder, own) = setup();
        let bundled = folder.path().join("bundled");
        fs::create_dir_all(bundled.join("um")).unwrap();
        fs::create_dir_all(bundled.join("dois")).unwrap();
        fs::create_dir_all(own.join("um")).unwrap();
        fs::write(bundled.join(".gitkeep"), "").unwrap();

        let found = mod_folders(&[&own, &bundled, &folder.path().join("missing")]);

        assert_eq!(
            found,
            [
                ("dois".to_string(), bundled.join("dois")),
                ("um".to_string(), own.join("um"))
            ]
        );
    }
}
