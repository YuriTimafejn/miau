//! Miau rules. Pure logic: no window, no OS input library.
//! The typed key stops here: only the hand leaves this crate.

mod builtin;
mod cat;
mod drawing;
mod item;
mod look;
mod outfit;
mod settings;

pub use builtin::BUILT_IN_ITEMS;
pub use cat::{Button, Cat, Hand, Offset, Reaction};
pub use item::{Dye, Item, ItemError, ItemFiles, Slot, Wardrobe};
pub use look::{Color, Fur, Look, Pattern, Preset};
pub use outfit::{Outfit, Piece};
pub use settings::{Area, Choice, Opacity, Settings, Size, Style};
