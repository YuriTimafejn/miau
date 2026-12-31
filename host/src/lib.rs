//! Runs the logic of a mod, inside a WebAssembly sandbox: no network, no files,
//! and a limit of memory and time for each event.

mod package;

use std::time::Duration;

use extism::{Manifest, Plugin, Wasm};
use miau_core::{Message, ModCommand, ModEvent, parse_commands};

pub use package::{install, mod_folders};

/// The function that a mod exports. It takes an event and returns commands, both as JSON.
const ENTRY: &str = "on_event";
const TIME_LIMIT: Duration = Duration::from_millis(250);
/// In pages of 64 KiB: 64 MiB, enough for a mod that carries an interpreter.
const MEMORY_PAGES: u32 = 1024;
const MAX_REPLY_BYTES: usize = 4096;

/// The logic of one mod, loaded and ready for events.
pub struct LogicMod {
    id: String,
    plugin: Plugin,
}

impl LogicMod {
    /// `wasm` is the contents of `plugin.wasm`.
    pub fn load(id: &str, wasm: Vec<u8>) -> Result<Self, Message> {
        let manifest = Manifest::new([Wasm::data(wasm)])
            .with_timeout(TIME_LIMIT)
            .with_memory_max(MEMORY_PAGES);
        // WASI is needed by some languages. No folder or host is given to it.
        let plugin = Plugin::new(&manifest, [], true)
            .map_err(|error| Message::new("error.wasm").arg(error))?;
        if !plugin.function_exists(ENTRY) {
            return Err(Message::new("error.no_function").arg(ENTRY));
        }
        Ok(LogicMod {
            id: id.to_string(),
            plugin,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// After an error the mod must not be used again.
    pub fn tell(&mut self, event: &ModEvent) -> Result<Vec<ModCommand>, Message> {
        let failed = |error: String| Message::new("error.mod_failed").arg(error);
        let input = serde_json::to_string(event).map_err(|error| failed(error.to_string()))?;
        let reply: &str = self
            .plugin
            .call(ENTRY, input.as_str())
            .map_err(|error| failed(error.to_string()))?;
        if reply.len() > MAX_REPLY_BYTES {
            return Err(Message::new("error.reply_too_big"));
        }
        parse_commands(&self.id, reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVENT: ModEvent = ModEvent::Petted;

    fn load(wat: &str) -> Result<LogicMod, Message> {
        LogicMod::load("test", wat.as_bytes().to_vec())
    }

    #[test]
    fn a_mod_that_says_nothing_asks_for_nothing() {
        let mut quiet =
            load(r#"(module (func (export "on_event") (result i32) i32.const 0))"#).unwrap();
        assert_eq!(quiet.tell(&EVENT).unwrap(), vec![]);
    }

    #[test]
    fn a_mod_that_never_ends_is_stopped() {
        let mut stuck =
            load(r#"(module (func (export "on_event") (result i32) (loop br 0) i32.const 0))"#)
                .unwrap();
        assert!(stuck.tell(&EVENT).is_err());
    }

    #[test]
    fn a_mod_cannot_take_too_much_memory() {
        let wat = r#"(module (memory 5000)
            (func (export "on_event") (result i32) i32.const 0))"#;
        assert!(
            load(wat)
                .and_then(|mut greedy| greedy.tell(&EVENT))
                .is_err()
        );
    }

    #[test]
    fn refuses_what_is_not_a_mod() {
        for wat in ["not wasm", r#"(module (func (export "other")))"#] {
            assert!(load(wat).is_err(), "{wat}");
        }
    }
}
