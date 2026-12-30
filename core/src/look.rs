//! How the cat is painted: each part has its own colour and pattern.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A colour written as `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color([u8; 3]);

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let invalid = || format!("not a #rrggbb colour: {text:?}");
        let digits = text.strip_prefix('#').ok_or_else(invalid)?;
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid());
        }
        let packed = u32::from_str_radix(digits, 16).map_err(|_| invalid())?;
        Ok(Color::hex(packed))
    }
}

impl From<Color> for String {
    fn from(Color([red, green, blue]): Color) -> String {
        format!("#{red:02x}{green:02x}{blue:02x}")
    }
}

impl Color {
    const fn hex(packed: u32) -> Self {
        let [_, red, green, blue] = packed.to_be_bytes();
        Color([red, green, blue])
    }

    /// The same colour with `percent` of its light.
    fn shade(self, percent: u16) -> Self {
        Color(
            self.0
                .map(|channel| (u16::from(channel) * percent / 100) as u8),
        )
    }

    fn is_dark(self) -> bool {
        let [red, green, blue] = self.0.map(u32::from);
        // Perceived brightness: the eye sees green best and blue worst.
        (red * 299 + green * 587 + blue * 114) / 1000 < 128
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    #[default]
    Solid,
    Striped,
    Patched,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fur {
    pub color: Color,
    pub pattern: Pattern,
}

/// The parts a person paints. Outline, mouth and pattern tones follow from these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub ears: Fur,
    pub body: Fur,
    pub tail_tip: Fur,
    pub paws: Fur,
    pub chest: Color,
    pub eyes: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Orange,
    Gray,
    White,
    Black,
    Tuxedo,
}

impl Preset {
    pub const ALL: [Preset; 5] = [
        Preset::Orange,
        Preset::Gray,
        Preset::White,
        Preset::Black,
        Preset::Tuxedo,
    ];

    pub fn look(self) -> Look {
        use Pattern::{Solid, Striped};
        const WHITE: u32 = 0xffffff;
        const BLACK_FUR: u32 = 0x45414f;
        // coat, pattern, paws and chest, eyes
        let (coat, pattern, paws, chest, eyes) = match self {
            Preset::Orange => (0xf4a259, Striped, 0xffe8cc, 0xffe8cc, 0x4a2f22),
            Preset::Gray => (0xa7adba, Striped, 0xeef0f4, 0xeef0f4, 0x353a46),
            Preset::White => (0xfbf8f2, Solid, WHITE, WHITE, 0x3f6fb5),
            Preset::Black => (BLACK_FUR, Solid, 0x57525f, 0x57525f, 0xffd84d),
            Preset::Tuxedo => (BLACK_FUR, Solid, WHITE, WHITE, 0x8fd66b),
        };
        let fur = |color, pattern| Fur {
            color: Color::hex(color),
            pattern,
        };
        Look {
            ears: fur(coat, Solid),
            body: fur(coat, pattern),
            tail_tip: fur(coat, Solid),
            paws: fur(paws, Solid),
            chest: Color::hex(chest),
            eyes: Color::hex(eyes),
        }
    }
}

impl Default for Look {
    fn default() -> Self {
        Preset::Orange.look()
    }
}

impl Look {
    /// The colours the art reads, by CSS variable name.
    pub fn colors(&self) -> BTreeMap<&'static str, String> {
        const MARK: u16 = 75;
        let body = self.body.color;
        let dark = body.is_dark();
        let outline = body.shade(if dark { 35 } else { 30 });
        // The mouth sits on the body colour, so it turns light on a dark cat.
        let face = if dark { Color::hex(0xe8e2f0) } else { outline };
        [
            ("ears", self.ears.color),
            ("ears-mark", self.ears.color.shade(MARK)),
            ("body", body),
            ("body-mark", body.shade(MARK)),
            ("tail", self.tail_tip.color),
            ("tail-mark", self.tail_tip.color.shade(MARK)),
            ("paws", self.paws.color),
            ("paws-mark", self.paws.color.shade(MARK)),
            ("belly", self.chest),
            ("eye", self.eyes),
            ("line", outline),
            ("face", face),
        ]
        .into_iter()
        .map(|(name, color)| (name, color.into()))
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(text: &str) -> Color {
        Color::try_from(text.to_string()).unwrap()
    }

    fn brightness(text: &str) -> u32 {
        color(text)
            .0
            .iter()
            .map(|&channel| u32::from(channel))
            .sum()
    }

    #[test]
    fn reads_and_writes_a_hex_color() {
        assert_eq!(String::from(color("#F4a259")), "#f4a259");
    }

    #[test]
    fn rejects_what_is_not_a_hex_color() {
        for text in ["", "#fff", "f4a259", "#f4a25g", "#f4a2590", "red", "#ção12"] {
            assert!(Color::try_from(text.to_string()).is_err(), "{text}");
        }
    }

    #[test]
    fn every_part_reaches_the_art() {
        let paint = |text| Fur {
            color: color(text),
            pattern: Pattern::Solid,
        };
        let look = Look {
            ears: paint("#111111"),
            body: paint("#222222"),
            tail_tip: paint("#333333"),
            paws: paint("#444444"),
            chest: color("#555555"),
            eyes: color("#666666"),
        };
        let colors = look.colors();
        for (name, expected) in [
            ("ears", "#111111"),
            ("body", "#222222"),
            ("tail", "#333333"),
            ("paws", "#444444"),
            ("belly", "#555555"),
            ("eye", "#666666"),
        ] {
            assert_eq!(colors[name], expected, "{name}");
        }
    }

    #[test]
    fn pattern_marks_are_darker_than_their_part() {
        let colors = Preset::Orange.look().colors();
        for part in ["ears", "body", "tail", "paws"] {
            let mark = format!("{part}-mark");
            assert!(brightness(&colors[mark.as_str()]) < brightness(&colors[part]));
        }
    }

    #[test]
    fn the_face_stays_visible_on_dark_and_light_fur() {
        for preset in Preset::ALL {
            let colors = preset.look().colors();
            let contrast = brightness(&colors["face"]).abs_diff(brightness(&colors["body"]));
            assert!(contrast > 200, "{preset:?}: {contrast}");
        }
    }

    #[test]
    fn a_tuxedo_is_black_with_white_paws_and_chest() {
        let look = Preset::Tuxedo.look();
        assert_eq!(look.body, Preset::Black.look().body);
        assert_eq!(look.paws.color, color("#ffffff"));
        assert_eq!(look.chest, color("#ffffff"));
    }
}
