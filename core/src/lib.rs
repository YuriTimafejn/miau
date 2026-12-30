//! Miau rules. Pure logic: no window, no OS input library.
//! The typed key stops here: only the hand leaves this crate.

mod cat;
mod settings;

pub use cat::{Button, Cat, Hand, Offset, Reaction};
pub use settings::{Area, Choice, Opacity, Settings, Size, Style};
