//! MiAu rules. Pure logic: no window, no OS input library.
//! The typed key stops here: only the hand leaves this crate.

mod breed;
mod builtin;
mod cat;
mod drawing;
mod hearing;
mod item;
mod look;
mod mods;
mod outfit;
mod settings;
mod text;

pub use breed::{BREED_PARTS, Breed, Coat};
pub use builtin::BUILT_IN_ITEMS;
pub use cat::{Button, Cat, Hand, Offset, Reaction};
pub use hearing::{Hearing, HearingChange};
pub use item::{Dye, Item, ItemFiles, Slot, Wardrobe};
pub use look::{Color, Fur, Look, Pattern, Pet, Preset};
pub use mods::{Lent, ModCommand, ModEvent, ModManifest, parse_commands};
pub use outfit::{Outfit, Piece};
pub use settings::{Area, Choice, Opacity, Settings, Size, Style};
pub use text::{Language, LocalText, Message};
