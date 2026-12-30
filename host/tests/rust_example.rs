//! The Rust examples, compiled for real. They need `plugin.wasm`, built as the guide says.

use std::fs;
use std::path::Path;

use miau_core::{BREED_PARTS, Breed, Item, ItemFiles, ModCommand, ModEvent, ModManifest};
use miau_host::LogicMod;

fn example(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/mods")
        .join(path)
}

fn minute() -> ModEvent {
    ModEvent::Minute {
        hour: 10,
        minute: 0,
    }
}

#[test]
#[ignore = "build the example for wasm32-unknown-unknown first"]
fn a_caress_lends_the_bow_for_two_minutes() {
    let wasm = fs::read(example("carinho/plugin.wasm")).unwrap();
    let mut party = LogicMod::load("carinho", wasm).unwrap();
    let bow = || "carinho/laco".to_string();
    let caress = party.tell(&ModEvent::Petted).unwrap();
    assert!(caress.contains(&ModCommand::Wear { item: bow() }));
    assert_eq!(party.tell(&minute()).unwrap(), vec![]);
    assert_eq!(
        party.tell(&minute()).unwrap(),
        vec![ModCommand::TakeOff { item: bow() }]
    );
    assert_eq!(party.tell(&ModEvent::Sleep).unwrap(), vec![]);
}

#[test]
#[ignore = "build the example for wasm32-unknown-unknown first"]
fn the_music_mod_puts_headphones_on_and_dances() {
    let wasm = fs::read(example("curtindo-um-som/plugin.wasm")).unwrap();
    let mut music = LogicMod::load("curtindo-um-som", wasm).unwrap();
    let headphones = "curtindo-um-som/fone".to_string();
    assert_eq!(
        music.tell(&ModEvent::Start).unwrap(),
        vec![ModCommand::Wear { item: headphones }, ModCommand::Dance]
    );
    assert_eq!(music.tell(&ModEvent::Petted).unwrap(), vec![]);
}

#[test]
fn the_example_files_are_accepted() {
    let read = |path: &str| fs::read_to_string(example(path)).unwrap();
    let examples = [
        ("carinho", ["laco", "teclado-rosa"].as_slice()),
        ("curtindo-um-som", ["fone"].as_slice()),
    ];
    for (id, items) in examples {
        ModManifest::parse(id, &read(&format!("{id}/mod.json"))).unwrap();
        for item in items {
            let folder = format!("{id}/items/{item}");
            let manifest = read(&format!("{folder}/item.json"));
            let awake = read(&format!("{folder}/awake.svg"));
            let sleeping = fs::read_to_string(example(&format!("{folder}/sleeping.svg"))).ok();
            let files = ItemFiles {
                manifest: &manifest,
                awake: &awake,
                sleeping: sleeping.as_deref(),
            };
            Item::parse(item, files).unwrap();
        }
    }
}

#[test]
fn the_five_breeds_are_accepted() {
    let manifest = fs::read_to_string(example("racas/mod.json")).unwrap();
    ModManifest::parse("racas", &manifest).unwrap();
    let ids = [
        "border-collie",
        "labrador",
        "lulu-da-pomerania",
        "pinscher",
        "shiba",
    ];
    for id in ids {
        let file = |name: &str| fs::read_to_string(example(&format!("racas/breeds/{id}/{name}")));
        let drawings = BREED_PARTS
            .iter()
            .filter_map(|part| Some((part.to_string(), file(&format!("{part}.svg")).ok()?)))
            .collect();
        Breed::parse(id, &file("breed.json").unwrap(), &drawings).unwrap();
    }
}
