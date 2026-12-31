//! Example mod in Rust: a caress puts a bow on the cat for one to two minutes.
//! Events it does not know are ignored, so that newer versions of MiAu can add some.

use std::collections::BTreeMap;

use extism_pdk::{FnResult, Json, plugin_fn, var};
use serde::{Deserialize, Serialize};

/// The events of MiAu that this mod cares about.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Petted,
    Minute,
    #[serde(other)]
    Other,
}

/// The requests of this mod. `item` is a folder of this mod's `items`.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    Say { text: BTreeMap<&'static str, &'static str> },
    Hearts,
    Wear { item: String },
    TakeOff { item: String },
}

const BOW: &str = "laco";
const BOW_MINUTES: u32 = 2;
/// Extism keeps these values while the mod is loaded.
const MINUTES_LEFT: &str = "minutes_left";

#[plugin_fn]
pub fn on_event(Json(event): Json<Event>) -> FnResult<Json<Vec<Command>>> {
    let left: u32 = var::get(MINUTES_LEFT)?.unwrap_or(0);
    let commands = match event {
        Event::Petted => {
            var::set(MINUTES_LEFT, BOW_MINUTES)?;
            vec![
                Command::Wear { item: BOW.into() },
                Command::Hearts,
                Command::Say {
                    text: BTreeMap::from([
                        ("pt", "Adorei! ♥"),
                        ("en", "Loved it! ♥"),
                        ("es", "¡Me encantó! ♥"),
                        ("it", "Che bello! ♥"),
                        ("fr", "J'adore ! ♥"),
                    ]),
                },
            ]
        }
        Event::Minute if left > 0 => {
            var::set(MINUTES_LEFT, left - 1)?;
            match left {
                1 => vec![Command::TakeOff { item: BOW.into() }],
                _ => Vec::new(),
            }
        }
        Event::Minute | Event::Other => Vec::new(),
    };
    Ok(Json(commands))
}
