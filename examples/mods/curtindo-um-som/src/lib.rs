//! Example mod: the cat puts headphones on and dances for as long as the mod is on.
//! It does not know whether something is playing.

use extism_pdk::{FnResult, Json, plugin_fn};
use serde::{Deserialize, Serialize};

/// The events of Miau that this mod cares about.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Start,
    #[serde(other)]
    Other,
}

/// The requests of this mod. `item` is a folder of this mod's `items`.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Command {
    Wear { item: String },
    Dance,
}

#[plugin_fn]
pub fn on_event(Json(event): Json<Event>) -> FnResult<Json<Vec<Command>>> {
    let commands = match event {
        Event::Start => vec![
            Command::Wear {
                item: "fone".into(),
            },
            Command::Dance,
        ],
        Event::Other => Vec::new(),
    };
    Ok(Json(commands))
}
