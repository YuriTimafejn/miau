//! The JavaScript and Python examples, compiled for real.
//! They need `plugin.wasm`, built by `examples/mods/build-scripts.sh`.

use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use miau_core::{Hand, Language, ModCommand, ModEvent, ModManifest};
use miau_host::LogicMod;

fn example(id: &str, path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/mods")
        .join(id)
        .join(path)
}

fn load(id: &str) -> LogicMod {
    let wasm = fs::read(example(id, "plugin.wasm")).unwrap();
    let started = Instant::now();
    let loaded = LogicMod::load(id, wasm).unwrap();
    println!("{id}: loaded in {:?}", started.elapsed());
    loaded
}

/// Tells the event `times` times and returns what the last one asked for.
fn repeat(party: &mut LogicMod, event: ModEvent, times: u32) -> Vec<ModCommand> {
    for _ in 1..times {
        assert_eq!(party.tell(&event).unwrap(), vec![]);
    }
    let started = Instant::now();
    let commands = party.tell(&event).unwrap();
    println!("{}: answered in {:?}", party.id(), started.elapsed());
    commands
}

/// The text of the only balloon asked for, in `language`.
fn balloon(commands: &[ModCommand], language: Language) -> &str {
    let texts: Vec<_> = commands
        .iter()
        .filter_map(|command| match command {
            ModCommand::Say { text } => Some(text.get(language)),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 1, "{commands:?}");
    texts[0]
}

#[test]
#[ignore = "run examples/mods/build-scripts.sh first"]
fn the_javascript_example_celebrates_every_hundred_keys() {
    let mut counter = load("contador");
    let tap = ModEvent::Tap { hand: Hand::Left };
    for total in ["100", "200"] {
        let commands = repeat(&mut counter, tap, 100);
        assert_eq!(commands[0], ModCommand::Hearts);
        assert_eq!(
            balloon(&commands, Language::Pt),
            format!("Já são {total} teclas!")
        );
        assert_eq!(
            balloon(&commands, Language::En),
            format!("{total} keys already!")
        );
    }
    assert_eq!(counter.tell(&ModEvent::Petted).unwrap(), vec![]);
}

#[test]
#[ignore = "run examples/mods/build-scripts.sh first"]
fn the_python_example_asks_for_a_break_after_fifty_minutes_awake() {
    let mut breaks = load("pausa");
    let minute = ModEvent::Minute {
        hour: 10,
        minute: 0,
    };
    assert_eq!(repeat(&mut breaks, minute, 49), vec![]);
    assert_eq!(breaks.tell(&ModEvent::Sleep).unwrap(), vec![]);
    let commands = repeat(&mut breaks, minute, 50);
    assert_eq!(balloon(&commands, Language::Pt), "Hora de uma pausa!");
    assert_eq!(
        balloon(&commands, Language::Fr),
        "C'est l'heure d'une pause !"
    );
    assert_eq!(repeat(&mut breaks, minute, 49), vec![]);
}

#[test]
fn the_script_manifests_are_accepted() {
    for id in ["contador", "pausa"] {
        let manifest = fs::read_to_string(example(id, "mod.json")).unwrap();
        ModManifest::parse(id, &manifest).unwrap();
    }
}
