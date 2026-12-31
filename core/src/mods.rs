//! What a mod can know and what it can ask for. A mod never learns which keys were typed.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::cat::{Button, Hand, Reaction};
use crate::item::{Slot, is_plain_name};
use crate::text::{LocalText, Message};

/// The version of events and commands. It grows when a mod may need the new ones.
const API: u32 = 4;
const MAX_COMMANDS: usize = 8;
const MAX_BALLOON_CHARS: usize = 80;

/// What a mod is told. It is sent as JSON, such as `{"kind":"tap","hand":"left"}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ModEvent {
    /// The mod was just turned on, or the app opened with it on.
    Start,
    Tap {
        hand: Hand,
    },
    Click {
        button: Button,
    },
    Petted,
    Sleep,
    Wake,
    /// Once a minute, with the local time.
    Minute {
        hour: u8,
        minute: u8,
    },
}

impl ModEvent {
    /// Where the pointer goes is not told.
    pub fn from_reaction(reaction: Reaction) -> Option<Self> {
        match reaction {
            Reaction::Tap(hand) => Some(ModEvent::Tap { hand }),
            Reaction::Click(button) => Some(ModEvent::Click { button }),
            Reaction::Petted => Some(ModEvent::Petted),
            Reaction::FallAsleep => Some(ModEvent::Sleep),
            Reaction::WakeUp => Some(ModEvent::Wake),
            Reaction::MouseMoved(_) | Reaction::Looked(_) => None,
        }
    }
}

/// What a mod asks the cat to do. Item names are those of the mod's own `items` folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ModCommand {
    /// Since api 4 the text can be one by language.
    Say {
        text: LocalText,
    },
    Hearts,
    Wear {
        item: String,
    },
    TakeOff {
        item: String,
    },
    Sleep,
    Wake,
    /// Since api 2. The cat moves its head to music that only it hears.
    Dance,
    StopDancing,
}

/// The reply of a mod: a JSON list of commands, or nothing.
/// Item names come back as full ids, so a mod reaches only its own items.
pub fn parse_commands(mod_id: &str, reply: &str) -> Result<Vec<ModCommand>, Message> {
    if reply.trim().is_empty() {
        return Ok(Vec::new());
    }
    let commands: Vec<ModCommand> =
        serde_json::from_str(reply).map_err(|error| Message::new("error.reply").arg(error))?;
    if commands.len() > MAX_COMMANDS {
        return Err(Message::new("error.too_many_requests").arg(MAX_COMMANDS));
    }
    commands
        .into_iter()
        .map(|command| command.checked(mod_id))
        .collect()
}

impl ModCommand {
    fn checked(self, mod_id: &str) -> Result<Self, Message> {
        let own = |item: String| {
            if !is_plain_name(&item) {
                return Err(Message::new("error.item_name").arg(format!("{item:?}")));
            }
            Ok(format!("{mod_id}/{item}"))
        };
        Ok(match self {
            ModCommand::Say { text } => ModCommand::Say {
                text: text.map(balloon),
            },
            ModCommand::Wear { item } => ModCommand::Wear { item: own(item)? },
            ModCommand::TakeOff { item } => ModCommand::TakeOff { item: own(item)? },
            other => other,
        })
    }
}

fn balloon(text: &str) -> String {
    let plain = text.replace(char::is_control, " ");
    plain.trim().chars().take(MAX_BALLOON_CHARS).collect()
}

/// The `mod.json` of a mod folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModManifest {
    pub api: u32,
    pub name: LocalText,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: LocalText,
}

impl ModManifest {
    pub fn parse(mod_id: &str, text: &str) -> Result<Self, Message> {
        if !is_plain_name(mod_id) {
            return Err(Message::new("error.bad_name"));
        }
        let manifest: ModManifest =
            serde_json::from_str(text).map_err(|error| Message::invalid_file("mod.json", error))?;
        if manifest.api > API {
            return Err(Message::new("error.newer_mod"));
        }
        Ok(manifest)
    }
}

/// What mods put on and make the cat do for now. It is not saved and does not change the choice of
/// the person.
#[derive(Debug, Default)]
pub struct Lent {
    /// Oldest first: the newest item of a slot is seen.
    worn: Vec<(Slot, String)>,
    /// The mods that want the cat to dance.
    dancers: BTreeSet<String>,
}

impl Lent {
    /// `item` is a full id, `mod/item`. Each mod has one item per slot. True if it changed.
    pub fn wear(&mut self, slot: Slot, item: String) -> bool {
        let before = self.by_slot();
        let owner = owner_of(&item);
        self.worn
            .retain(|(used, worn)| *used != slot || owner_of(worn) != owner);
        self.worn.push((slot, item));
        self.by_slot() != before
    }

    /// True if it changed.
    pub fn take_off(&mut self, item: &str) -> bool {
        let count = self.worn.len();
        self.worn.retain(|(_, worn)| worn != item);
        self.worn.len() != count
    }

    /// True if the cat started to dance.
    pub fn dance(&mut self, mod_id: &str) -> bool {
        let before = self.dancing();
        self.dancers.insert(mod_id.to_string());
        !before
    }

    /// True if the cat stopped dancing.
    pub fn stop_dancing(&mut self, mod_id: &str) -> bool {
        self.dancers.remove(mod_id) && !self.dancing()
    }

    pub fn dancing(&self) -> bool {
        !self.dancers.is_empty()
    }

    /// Drops what comes from the mods that are not in `enabled`.
    pub fn keep_only(&mut self, enabled: &BTreeSet<String>) {
        self.worn
            .retain(|(_, item)| enabled.contains(owner_of(item)));
        self.dancers.retain(|one| enabled.contains(one));
    }

    pub fn by_slot(&self) -> BTreeMap<Slot, String> {
        self.worn.iter().cloned().collect()
    }
}

fn owner_of(item: &str) -> &str {
    item.split_once('/').map_or("", |(owner, _)| owner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cat::{Button, Hand, Offset, Reaction};
    use crate::text::Language;

    fn commands(reply: &str) -> Vec<ModCommand> {
        parse_commands("party", reply).unwrap()
    }

    #[test]
    fn a_tap_tells_only_the_hand() {
        let event = ModEvent::from_reaction(Reaction::Tap(Hand::Left)).unwrap();
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(json, r#"{"kind":"tap","hand":"left"}"#);
    }

    #[test]
    fn pointer_movement_is_not_told() {
        let offset = Offset { x: 1, y: 1 };
        for reaction in [Reaction::MouseMoved(offset), Reaction::Looked(offset)] {
            assert_eq!(ModEvent::from_reaction(reaction), None);
        }
        assert!(ModEvent::from_reaction(Reaction::Click(Button::Right)).is_some());
    }

    #[test]
    fn a_mod_can_only_name_its_own_items() {
        assert_eq!(
            commands(r#"[{"kind":"wear","item":"bow"}]"#),
            vec![ModCommand::Wear {
                item: "party/bow".into()
            }]
        );
        for item in ["other/bow", "../bow", ""] {
            let reply = format!(r#"[{{"kind":"wear","item":"{item}"}}]"#);
            assert!(parse_commands("party", &reply).is_err(), "{item}");
        }
    }

    #[test]
    fn a_balloon_is_short_and_plain() {
        let long = "a".repeat(200);
        let reply = format!(r#"[{{"kind":"say","text":"  oi\\n\\u0007{long}"}}]"#);
        let ModCommand::Say { text } = &commands(&reply)[0] else {
            panic!("not a balloon");
        };
        let text = text.get(Language::En);
        assert!(text.starts_with("oi"), "{text:?}");
        assert_eq!(text.chars().count(), 80);
        assert!(!text.chars().any(char::is_control));
    }

    #[test]
    fn a_balloon_can_have_one_text_by_language() {
        let reply = r#"[{"kind":"say","text":{"pt":" oi ","en":"hi"}}]"#;
        let ModCommand::Say { text } = &commands(reply)[0] else {
            panic!("not a balloon");
        };
        assert_eq!(
            (text.get(Language::Pt), text.get(Language::Fr)),
            ("oi", "hi")
        );
    }

    #[test]
    fn silence_asks_for_nothing() {
        assert!(commands("").is_empty());
        assert!(commands("[]").is_empty());
    }

    #[test]
    fn refuses_unknown_or_too_many_requests() {
        let many = format!("[{}]", [r#"{"kind":"hearts"}"#; 9].join(","));
        for reply in ["{}", r#"[{"kind":"format_disk"}]"#, "nonsense", &many] {
            assert!(parse_commands("party", reply).is_err(), "{reply}");
        }
    }

    #[test]
    fn reads_the_manifest() {
        let manifest =
            ModManifest::parse("party", r#"{"api":1,"name":"Festa","description":"d"}"#).unwrap();
        assert_eq!(
            (manifest.name, manifest.author.as_str()),
            ("Festa".into(), "")
        );
        assert!(ModManifest::parse("Bad Name", r#"{"api":1,"name":"x"}"#).is_err());
        assert!(ModManifest::parse("party", r#"{"api":1}"#).is_err());
        assert!(ModManifest::parse("party", r#"{"name":"x"}"#).is_err());
    }

    #[test]
    fn asks_to_update_for_a_newer_mod() {
        let error = ModManifest::parse("party", r#"{"api":5,"name":"x"}"#).unwrap_err();
        assert_eq!(error.key(), "error.newer_mod");
    }

    fn worn(lent: &Lent) -> Option<String> {
        lent.by_slot().remove(&Slot::Head)
    }

    #[test]
    fn taking_off_brings_back_the_item_of_the_other_mod() {
        let mut lent = Lent::default();
        assert!(lent.wear(Slot::Head, "one/hat".into()));
        assert!(lent.wear(Slot::Head, "two/hat".into()));
        assert_eq!(worn(&lent).as_deref(), Some("two/hat"));
        assert!(lent.take_off("two/hat"));
        assert_eq!(worn(&lent).as_deref(), Some("one/hat"));
    }

    #[test]
    fn says_when_nothing_changed() {
        let mut lent = Lent::default();
        lent.wear(Slot::Head, "one/hat".into());
        assert!(!lent.wear(Slot::Head, "one/hat".into()));
        assert!(!lent.take_off("one/other"));
    }

    #[test]
    fn a_mod_has_one_item_per_slot_and_loses_all_when_turned_off() {
        let mut lent = Lent::default();
        lent.wear(Slot::Head, "one/hat".into());
        lent.wear(Slot::Head, "one/crown".into());
        assert!(lent.take_off("one/crown"));
        assert_eq!(worn(&lent), None);
        lent.wear(Slot::Head, "one/hat".into());
        lent.keep_only(&BTreeSet::new());
        assert_eq!(worn(&lent), None);
    }

    #[test]
    fn dances_until_every_dancing_mod_stops_or_is_turned_off() {
        assert_eq!(
            commands(r#"[{"kind":"dance"},{"kind":"stop_dancing"}]"#),
            vec![ModCommand::Dance, ModCommand::StopDancing]
        );
        let mut lent = Lent::default();
        assert!(lent.dance("one"));
        assert!(!lent.dance("two"), "already dancing");
        assert!(!lent.stop_dancing("one"), "the other mod still dances");
        assert!(lent.dancing());
        lent.keep_only(&BTreeSet::new());
        assert!(!lent.dancing());
    }
}
