//! The Rust example, compiled for real. It needs `plugin.wasm`, built as the guide says.

use std::fs;
use std::path::Path;

use miau_core::{Item, ItemFiles, ModCommand, ModEvent, ModManifest};
use miau_host::LogicMod;

fn example(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/mods/carinho")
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
    let wasm = fs::read(example("plugin.wasm")).unwrap();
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
fn the_example_files_are_accepted() {
    let read = |path: &str| fs::read_to_string(example(path)).unwrap();
    ModManifest::parse("carinho", &read("mod.json")).unwrap();
    for item in ["laco", "teclado-rosa"] {
        let folder = format!("items/{item}");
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
