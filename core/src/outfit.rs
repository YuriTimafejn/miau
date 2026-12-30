//! What the cat is wearing, and the colours the person gave each item.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::item::{Item, Slot, Wardrobe};
use crate::look::Color;

/// Saved with the settings. It names items by id, so it outlives their folders.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outfit {
    pub worn: BTreeMap<Slot, String>,
    /// By item id and colour key. Kept when an item is taken off.
    pub dyes: BTreeMap<String, BTreeMap<String, Color>>,
}

/// One item on the cat, ready to draw.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Piece {
    /// Of the item drawn, which a mod may have put there.
    pub id: String,
    pub awake: String,
    /// Empty when the item has no sleeping drawing: it is not seen then.
    pub sleeping: String,
    /// By colour key, with the choice of the person or the default of the item.
    pub colors: BTreeMap<String, Color>,
}

impl Outfit {
    pub fn wear(&mut self, item: &Item) {
        self.worn.insert(item.slot, item.id.clone());
    }

    pub fn take_off(&mut self, slot: Slot) {
        self.worn.remove(&slot);
    }

    pub fn dye(&mut self, item: &Item, key: &str, color: Color) {
        if item.colors.iter().any(|dye| dye.key == key) {
            let dyes = self.dyes.entry(item.id.clone()).or_default();
            dyes.insert(key.to_string(), color);
        }
    }

    /// The pieces to draw. An item that is no longer in the wardrobe is left out.
    /// `lent` is what mods put on for now: it covers the choice of the person.
    pub fn pieces(
        &self,
        wardrobe: &Wardrobe,
        lent: &BTreeMap<Slot, String>,
    ) -> BTreeMap<Slot, Piece> {
        let mut shown = self.worn.clone();
        shown.extend(lent.clone());
        shown
            .iter()
            .filter_map(|(&slot, id)| {
                let item = wardrobe.get(id).filter(|item| item.slot == slot)?;
                Some((slot, self.piece(item)))
            })
            .collect()
    }

    fn piece(&self, item: &Item) -> Piece {
        let chosen = self.dyes.get(&item.id);
        let color_of = |key: &str| chosen.and_then(|dyes| dyes.get(key)).copied();
        Piece {
            id: item.id.clone(),
            awake: item.awake.clone(),
            sleeping: item.sleeping.clone().unwrap_or_default(),
            colors: item
                .colors
                .iter()
                .map(|dye| (dye.key.clone(), color_of(&dye.key).unwrap_or(dye.default)))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::tests::hat;

    fn wardrobe() -> Wardrobe {
        let mut wardrobe = Wardrobe::default();
        wardrobe.add(hat("red-hat")).unwrap();
        wardrobe.add(hat("other-hat")).unwrap();
        wardrobe
    }

    fn color(text: &str) -> Color {
        Color::try_from(text.to_string()).unwrap()
    }

    fn worn_color(outfit: &Outfit) -> Color {
        outfit.pieces(&wardrobe(), &BTreeMap::new())[&Slot::Head].colors["main"]
    }

    #[test]
    fn one_item_per_slot() {
        let mut outfit = Outfit::default();
        outfit.wear(&hat("red-hat"));
        outfit.wear(&hat("other-hat"));
        assert_eq!(outfit.worn.len(), 1);
        assert_eq!(outfit.worn[&Slot::Head], "other-hat");
        outfit.take_off(Slot::Head);
        assert!(outfit.pieces(&wardrobe(), &BTreeMap::new()).is_empty());
    }

    #[test]
    fn each_item_keeps_its_own_color() {
        let mut outfit = Outfit::default();
        outfit.wear(&hat("red-hat"));
        assert_eq!(worn_color(&outfit), color("#d94f4f"));
        outfit.dye(&hat("red-hat"), "main", color("#000000"));
        outfit.wear(&hat("other-hat"));
        assert_eq!(worn_color(&outfit), color("#d94f4f"));
        outfit.wear(&hat("red-hat"));
        assert_eq!(worn_color(&outfit), color("#000000"));
    }

    #[test]
    fn ignores_a_color_the_item_does_not_have() {
        let mut outfit = Outfit::default();
        outfit.dye(&hat("red-hat"), "nothing", color("#000000"));
        assert!(outfit.dyes.is_empty());
    }

    #[test]
    fn a_lent_item_covers_the_choice_without_replacing_it() {
        let mut outfit = Outfit::default();
        outfit.wear(&hat("red-hat"));
        outfit.dye(&hat("red-hat"), "main", color("#000000"));
        let lent = BTreeMap::from([(Slot::Head, "other-hat".to_string())]);
        let pieces = outfit.pieces(&wardrobe(), &lent);
        assert_eq!(pieces[&Slot::Head].colors["main"], color("#d94f4f"));
        assert_eq!(outfit.worn[&Slot::Head], "red-hat");
        // The person dyes it too, and the studio must know which item is seen.
        assert_eq!(pieces[&Slot::Head].id, "other-hat");
        outfit.dye(&hat("other-hat"), "main", color("#ffffff"));
        let pieces = outfit.pieces(&wardrobe(), &lent);
        assert_eq!(pieces[&Slot::Head].colors["main"], color("#ffffff"));
    }

    #[test]
    fn leaves_out_an_item_that_disappeared() {
        let mut outfit = Outfit::default();
        outfit.wear(&hat("deleted-hat"));
        assert!(outfit.pieces(&wardrobe(), &BTreeMap::new()).is_empty());
    }
}
