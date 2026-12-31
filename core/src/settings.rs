//! What the person chose in the menu, and how it survives a restart.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::look::{Look, Pet, Preset};
use crate::outfit::Outfit;
use crate::text::Language;

/// The size of the pet, as a percentage of the art.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedSize", into = "u16")]
pub struct Size(u16);

/// How a size is found in the file: a percentage, or the name that versions up to 0.1 wrote.
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedSize {
    Percent(u16),
    Name(SizeName),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SizeName {
    Small,
    Medium,
    Large,
}

impl From<SavedSize> for Size {
    fn from(saved: SavedSize) -> Self {
        match saved {
            SavedSize::Percent(percent) => Size::new(percent),
            SavedSize::Name(SizeName::Small) => Size::SMALL,
            SavedSize::Name(SizeName::Medium) => Size::MEDIUM,
            SavedSize::Name(SizeName::Large) => Size::LARGE,
        }
    }
}

impl From<Size> for u16 {
    fn from(size: Size) -> Self {
        size.0
    }
}

impl Default for Size {
    fn default() -> Self {
        Size::MEDIUM
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opacity {
    #[default]
    Full,
    ThreeQuarters,
    Half,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    Vector,
    Pixel,
}

/// One menu entry that changes the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Size(Size),
    Opacity(Opacity),
    Style(Style),
    ClickThrough,
    Visible,
    /// `None` follows the system.
    Language(Option<Language>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// The coat and clothes of the pet that is not on the desk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dressing {
    pub look: Look,
    pub custom: Option<Look>,
    pub outfit: Outfit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub size: Size,
    pub opacity: Opacity,
    pub style: Style,
    /// `look`, `custom` and `outfit` are of this pet.
    pub pet: Pet,
    pub kept: Option<Dressing>,
    /// Id of the breed of the dog. Without it, or without its mod, the dog is a mutt.
    pub breed: Option<String>,
    pub look: Look,
    /// The last painting that is not a ready coat, so that trying one does not lose it.
    pub custom: Option<Look>,
    pub outfit: Outfit,
    /// Ids of the mods turned on. A mod starts off.
    pub mods: BTreeSet<String>,
    /// Without it, the language of the system.
    pub language: Option<Language>,
    pub click_through: bool,
    /// Top left corner of the window, in screen pixels.
    pub position: Option<(i32, i32)>,
    /// Not saved: a cat that starts hidden looks like a broken app.
    #[serde(skip_deserializing)]
    pub visible: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            size: Size::default(),
            opacity: Opacity::default(),
            style: Style::default(),
            pet: Pet::default(),
            kept: None,
            breed: None,
            look: Look::default(),
            custom: None,
            outfit: Outfit::default(),
            mods: BTreeSet::new(),
            language: None,
            click_through: false,
            position: None,
            visible: true,
        }
    }
}

impl Size {
    pub const MINI: Size = Size(50);
    pub const SMALL: Size = Size(75);
    pub const MEDIUM: Size = Size(100);
    pub const LARGE: Size = Size(150);
    pub const HUGE: Size = Size(200);

    /// Any percentage, brought into the range that is offered.
    pub fn new(percent: u16) -> Self {
        Size(percent.clamp(Size::MINI.0, Size::HUGE.0))
    }

    /// Multiplier over the size of the art.
    pub fn scale(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

/// How much of the window, in each direction, must stay on a screen to be grabbed.
const GRAB_PIXELS: i64 = 40;

impl Settings {
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Puts the other pet on the desk, as it was left.
    pub fn choose_pet(&mut self, pet: Pet) {
        if self.pet == pet {
            return;
        }
        // Only two pets: what is kept aside is always of the one chosen now.
        let incoming = self.kept.take().unwrap_or_else(|| Dressing {
            look: pet.first_look(),
            custom: None,
            outfit: Outfit::default(),
        });
        self.kept = Some(Dressing {
            look: std::mem::replace(&mut self.look, incoming.look),
            custom: std::mem::replace(&mut self.custom, incoming.custom),
            outfit: std::mem::replace(&mut self.outfit, incoming.outfit),
        });
        self.pet = pet;
    }

    /// Changes the breed of the dog and gives it a usual coat of it. A personal painting stays
    /// in `custom`.
    pub fn choose_breed(&mut self, breed: Option<String>, coat: Look) {
        self.breed = breed;
        self.look = coat;
    }

    /// Puts on a ready coat of a breed. It is not a personal painting, so it is not kept as one.
    pub fn wear_coat(&mut self, coat: Look) {
        self.look = coat;
    }

    pub fn paint(&mut self, look: Look) {
        self.look = look;
        let ready_made = Preset::ALL.iter().any(|preset| preset.look() == self.look);
        if !ready_made {
            self.custom = Some(self.look);
        }
    }

    pub fn apply(&mut self, choice: Choice) {
        match choice {
            Choice::Size(size) => self.size = size,
            Choice::Opacity(opacity) => self.opacity = opacity,
            Choice::Style(style) => self.style = style,
            Choice::ClickThrough => self.click_through = !self.click_through,
            Choice::Visible => self.visible = !self.visible,
            Choice::Language(language) => self.language = language,
        }
    }

    pub fn is_selected(&self, choice: Choice) -> bool {
        match choice {
            Choice::Size(size) => self.size == size,
            Choice::Opacity(opacity) => self.opacity == opacity,
            Choice::Style(style) => self.style == style,
            Choice::ClickThrough => self.click_through,
            Choice::Visible => self.visible,
            Choice::Language(language) => self.language == language,
        }
    }

    /// Where a window that changes size goes, so that the pet stays on the same spot: the
    /// middle of its bottom edge does not move. Sizes are in screen pixels.
    pub fn position_after_resize(&self, from: (u32, u32), to: (u32, u32)) -> Option<(i32, i32)> {
        let (x, y) = self.position?;
        let shift = |before: u32, after: u32| i64::from(before) - i64::from(after);
        let moved = |start: i32, by: i64| i32::try_from(i64::from(start) + by).unwrap_or(start);
        Some((
            moved(x, shift(from.0, to.0) / 2),
            moved(y, shift(from.1, to.1)),
        ))
    }

    /// The saved position, when enough of the window is still on some screen to grab it.
    pub fn reachable_position(&self, window: (u32, u32), screens: &[Area]) -> Option<(i32, i32)> {
        let position = self.position?;
        let overlap = |start: i32, length: u32, screen_start: i32, screen_length: u32| {
            let end = i64::from(start) + i64::from(length);
            let screen_end = i64::from(screen_start) + i64::from(screen_length);
            end.min(screen_end) - i64::from(start.max(screen_start))
        };
        let reachable = screens.iter().any(|screen| {
            overlap(position.0, window.0, screen.x, screen.width) >= GRAB_PIXELS
                && overlap(position.1, window.1, screen.y, screen.height) >= GRAB_PIXELS
        });
        reachable.then_some(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::Slot;

    const SCREEN: Area = Area {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };

    fn at_position(position: (i32, i32)) -> Settings {
        Settings {
            position: Some(position),
            ..Settings::default()
        }
    }

    #[test]
    fn a_choice_becomes_the_selected_one() {
        let mut settings = Settings::default();
        let cases = [
            (Choice::Size(Size::LARGE), Choice::Size(Size::MEDIUM)),
            (
                Choice::Opacity(Opacity::Half),
                Choice::Opacity(Opacity::Full),
            ),
            (Choice::Style(Style::Pixel), Choice::Style(Style::Vector)),
        ];
        for (new, old) in cases {
            settings.apply(new);
            assert!(settings.is_selected(new), "{new:?}");
            assert!(!settings.is_selected(old), "{old:?}");
        }
    }

    #[test]
    fn a_chosen_language_is_saved_and_can_be_given_back_to_the_system() {
        let mut settings = Settings::default();
        assert!(settings.is_selected(Choice::Language(None)));
        settings.apply(Choice::Language(Some(Language::Fr)));
        let text = settings.to_json().unwrap();
        let mut loaded = Settings::from_json(&text).unwrap();
        assert!(loaded.is_selected(Choice::Language(Some(Language::Fr))));
        loaded.apply(Choice::Language(None));
        assert_eq!(loaded.language, None);
    }

    #[test]
    fn switches_flip_on_each_choice() {
        let mut settings = Settings::default();
        assert!(settings.is_selected(Choice::Visible));
        assert!(!settings.is_selected(Choice::ClickThrough));
        settings.apply(Choice::Visible);
        settings.apply(Choice::ClickThrough);
        assert!(!settings.is_selected(Choice::Visible));
        assert!(settings.is_selected(Choice::ClickThrough));
    }

    #[test]
    fn survives_a_save_and_load() {
        let mut settings = at_position((10, 20));
        settings.apply(Choice::Size(Size::SMALL));
        settings.apply(Choice::ClickThrough);
        let text = settings.to_json().unwrap();
        assert_eq!(Settings::from_json(&text).unwrap(), settings);
    }

    #[test]
    fn a_hidden_cat_comes_back_visible() {
        let mut settings = Settings::default();
        settings.apply(Choice::Visible);
        let text = settings.to_json().unwrap();
        assert!(Settings::from_json(&text).unwrap().visible);
    }

    #[test]
    fn missing_fields_take_the_default() {
        let settings = Settings::from_json(r#"{"style":"pixel"}"#).unwrap();
        assert_eq!(settings.style, Style::Pixel);
        assert_eq!(settings.size, Size::MEDIUM);
    }

    #[test]
    fn the_look_is_saved() {
        let settings = Settings {
            look: Preset::Tuxedo.look(),
            ..Settings::default()
        };
        let text = settings.to_json().unwrap();
        assert_eq!(Settings::from_json(&text).unwrap().look, settings.look);
    }

    fn painted() -> Look {
        Look {
            chest: Preset::Black.look().chest,
            ..Preset::Orange.look()
        }
    }

    #[test]
    fn a_ready_coat_keeps_the_personal_one_aside() {
        let mut settings = Settings::default();
        settings.paint(painted());
        settings.paint(Preset::White.look());
        assert_eq!(settings.look, Preset::White.look());
        assert_eq!(settings.custom, Some(painted()));
    }

    #[test]
    fn ready_coats_alone_make_no_personal_one() {
        let mut settings = Settings::default();
        settings.paint(Preset::Gray.look());
        assert_eq!(settings.custom, None);
    }

    #[test]
    fn the_clothes_are_saved() {
        let mut settings = Settings::default();
        let worn = &mut settings.outfit.worn;
        worn.insert(Slot::Neck, "bow".to_string());
        let text = settings.to_json().unwrap();
        assert_eq!(Settings::from_json(&text).unwrap().outfit, settings.outfit);
    }

    #[test]
    fn a_size_stays_between_the_smallest_and_the_largest() {
        assert_eq!(Size::new(5), Size::MINI);
        assert_eq!(Size::new(999), Size::HUGE);
        assert_eq!(Size::new(115).scale(), 1.15);
    }

    #[test]
    fn a_size_saved_by_name_keeps_meaning_the_same() {
        let cases = [
            ("small", Size::SMALL),
            ("medium", Size::MEDIUM),
            ("large", Size::LARGE),
        ];
        for (name, size) in cases {
            let text = format!(r#"{{"size":"{name}"}}"#);
            assert_eq!(Settings::from_json(&text).unwrap().size, size, "{name}");
        }
    }

    #[test]
    fn a_saved_size_out_of_range_is_brought_back() {
        let settings = Settings::from_json(r#"{"size":9000}"#).unwrap();
        assert_eq!(settings.size, Size::HUGE);
    }

    #[test]
    fn a_resized_window_keeps_its_feet_in_place() {
        let settings = at_position((1000, 800));
        assert_eq!(
            settings.position_after_resize((240, 200), (120, 100)),
            Some((1060, 900))
        );
        assert_eq!(
            settings.position_after_resize((240, 200), (480, 400)),
            Some((880, 600))
        );
        assert_eq!(
            Settings::default().position_after_resize((240, 200), (120, 100)),
            None
        );
    }

    #[test]
    fn a_broken_file_is_an_error() {
        assert!(Settings::from_json("not json").is_err());
    }

    #[test]
    fn keeps_a_position_that_is_on_a_screen() {
        let settings = at_position((100, 100));
        assert_eq!(
            settings.reachable_position((240, 200), &[SCREEN]),
            Some((100, 100))
        );
    }

    #[test]
    fn forgets_a_position_left_on_an_unplugged_screen() {
        for position in [(2500, 100), (-230, 100), (100, 1070)] {
            let settings = at_position(position);
            assert_eq!(settings.reachable_position((240, 200), &[SCREEN]), None);
        }
    }

    #[test]
    fn each_pet_keeps_its_own_coat_and_clothes() {
        let mut settings = Settings::default();
        settings.paint(painted());
        settings.outfit.worn.insert(Slot::Neck, "bow".to_string());
        settings.choose_pet(Pet::Dog);
        assert_eq!(settings.look, Preset::Caramel.look());
        assert_eq!(settings.custom, None);
        assert!(settings.outfit.worn.is_empty());
        settings.paint(Preset::Chocolate.look());

        let text = settings.to_json().unwrap();
        let mut loaded = Settings::from_json(&text).unwrap();
        loaded.choose_pet(Pet::Cat);
        assert_eq!(loaded.look, painted());
        assert_eq!(loaded.custom, Some(painted()));
        assert_eq!(loaded.outfit.worn[&Slot::Neck], "bow");
        loaded.choose_pet(Pet::Dog);
        assert_eq!(loaded.look, Preset::Chocolate.look());
    }

    #[test]
    fn a_breed_brings_its_coat_and_keeps_the_personal_one() {
        let mut settings = Settings::default();
        settings.choose_pet(Pet::Dog);
        settings.paint(painted());
        settings.choose_breed(Some("racas/shiba".into()), Preset::Cream.look());
        assert_eq!(settings.look, Preset::Cream.look());
        assert_eq!(settings.custom, Some(painted()));
        let text = settings.to_json().unwrap();
        assert_eq!(Settings::from_json(&text).unwrap().breed, settings.breed);
    }

    #[test]
    fn choosing_the_same_pet_changes_nothing() {
        let mut settings = Settings::default();
        settings.paint(painted());
        let before = settings.clone();
        settings.choose_pet(Pet::Cat);
        assert_eq!(settings, before);
    }

    #[test]
    fn a_file_from_before_the_dog_has_a_cat() {
        let settings = Settings::from_json(r#"{"style":"pixel"}"#).unwrap();
        assert_eq!(settings.pet, Pet::Cat);
    }
}
