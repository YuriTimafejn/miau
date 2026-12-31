//! The languages of the app, the texts of the app and the texts that items and mods bring.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Pt,
    En,
    Es,
    It,
    Fr,
}

type Table = BTreeMap<String, String>;

impl Language {
    pub const ALL: [Language; 5] = [
        Language::Pt,
        Language::En,
        Language::Es,
        Language::It,
        Language::Fr,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Language::Pt => "pt",
            Language::En => "en",
            Language::Es => "es",
            Language::It => "it",
            Language::Fr => "fr",
        }
    }

    /// The name of the language in itself, for the person who is looking for it.
    pub fn own_name(self) -> &'static str {
        match self {
            Language::Pt => "Português",
            Language::En => "English",
            Language::Es => "Español",
            Language::It => "Italiano",
            Language::Fr => "Français",
        }
    }

    /// `tag` is a locale of the system, such as `pt-BR` or `fr_FR.UTF-8`.
    pub fn from_tag(tag: &str) -> Self {
        let primary = tag.split(['-', '_', '.']).next().unwrap_or_default();
        Language::ALL
            .into_iter()
            .find(|language| primary.eq_ignore_ascii_case(language.code()))
            .unwrap_or(Language::En)
    }

    fn table(self) -> &'static Table {
        static TABLES: OnceLock<[Table; 5]> = OnceLock::new();
        let tables = TABLES.get_or_init(|| {
            [
                include_str!("../../src/i18n/pt.json"),
                include_str!("../../src/i18n/en.json"),
                include_str!("../../src/i18n/es.json"),
                include_str!("../../src/i18n/it.json"),
                include_str!("../../src/i18n/fr.json"),
            ]
            // A test reads every file, so a broken one never ships.
            .map(|text| serde_json::from_str(text).unwrap_or_default())
        });
        &tables[self as usize]
    }

    /// The text of the app under `key`, or the key itself when there is none.
    pub fn text(self, key: &'static str) -> &'static str {
        self.table().get(key).map_or(key, String::as_str)
    }
}

/// A text of the app still without a language, such as the reason of an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    key: &'static str,
    args: Vec<String>,
    /// What the message is about, such as the folder that was refused.
    context: Option<String>,
}

impl Message {
    pub fn new(key: &'static str) -> Self {
        Message {
            key,
            args: Vec::new(),
            context: None,
        }
    }

    /// A file that could not be understood, with the reason of the library that read it.
    pub fn invalid_file(file: &str, reason: impl ToString) -> Self {
        Message::new("error.invalid_file").arg(file).arg(reason)
    }

    pub fn arg(mut self, value: impl ToString) -> Self {
        self.args.push(value.to_string());
        self
    }

    pub fn within(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    pub fn key(&self) -> &'static str {
        self.key
    }

    pub fn in_language(&self, language: Language) -> String {
        let text = fill(language.text(self.key), &self.args);
        match &self.context {
            Some(context) => format!("{context}: {text}"),
            None => text,
        }
    }
}

/// English, for the log.
impl fmt::Display for Message {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.in_language(Language::En))
    }
}

/// Puts each argument where its `{0}`, `{1}`… is. An argument is never read as a template.
fn fill(template: &str, args: &[String]) -> String {
    let mut pieces = template.split('{');
    let mut filled = pieces.next().unwrap_or_default().to_string();
    for piece in pieces {
        let replaced = piece.split_once('}').and_then(|(index, rest)| {
            let arg = args.get(index.parse::<usize>().ok()?)?;
            Some((arg, rest))
        });
        match replaced {
            Some((arg, rest)) => {
                filled.push_str(arg);
                filled.push_str(rest);
            }
            None => {
                filled.push('{');
                filled.push_str(piece);
            }
        }
    }
    filled
}

/// A text of an item, a breed or a mod: one for every language, or one by language code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LocalText {
    Plain(String),
    ByLanguage(BTreeMap<String, String>),
}

impl LocalText {
    /// English stands in for a missing language, then any language there is.
    pub fn get(&self, language: Language) -> &str {
        let texts = match self {
            LocalText::Plain(text) => return text,
            LocalText::ByLanguage(texts) => texts,
        };
        texts
            .get(language.code())
            .or_else(|| texts.get(Language::En.code()))
            .or_else(|| texts.values().next())
            .map_or("", String::as_str)
    }

    pub fn map(self, change: impl Fn(&str) -> String) -> Self {
        match self {
            LocalText::Plain(text) => LocalText::Plain(change(&text)),
            LocalText::ByLanguage(texts) => LocalText::ByLanguage(
                texts
                    .into_iter()
                    .map(|(language, text)| (language, change(&text)))
                    .collect(),
            ),
        }
    }
}

impl Default for LocalText {
    fn default() -> Self {
        LocalText::Plain(String::new())
    }
}

impl From<&str> for LocalText {
    fn from(text: &str) -> Self {
        LocalText::Plain(text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text
            .split('{')
            .skip(1)
            .filter_map(|piece| piece.split_once('}').map(|(index, _)| index))
            .collect();
        found.sort_unstable();
        found
    }

    #[test]
    fn every_language_has_every_text_with_the_same_arguments() {
        let reference = Language::Pt.table();
        assert!(!reference.is_empty());
        for language in Language::ALL {
            let table = language.table();
            let keys: Vec<_> = table.keys().collect();
            assert_eq!(keys, reference.keys().collect::<Vec<_>>(), "{language:?}");
            for (key, text) in table {
                assert!(!text.is_empty(), "{language:?} {key}");
                assert_eq!(
                    placeholders(text),
                    placeholders(&reference[key]),
                    "{language:?} {key}"
                );
            }
        }
    }

    #[test]
    fn follows_the_system_and_falls_back_to_english() {
        assert_eq!(Language::from_tag("pt-BR"), Language::Pt);
        assert_eq!(Language::from_tag("fr_FR.UTF-8"), Language::Fr);
        assert_eq!(Language::from_tag("IT"), Language::It);
        assert_eq!(Language::from_tag("de-DE"), Language::En);
        assert_eq!(Language::from_tag(""), Language::En);
    }

    #[test]
    fn a_message_takes_the_language_at_the_end() {
        let message = Message::new("error.invalid_file")
            .arg("mod.json")
            .arg("{0}")
            .within("party");
        assert_eq!(
            message.in_language(Language::Pt),
            "party: mod.json inválido: {0}"
        );
        assert_eq!(message.to_string(), "party: invalid mod.json: {0}");
    }

    #[test]
    fn a_local_text_falls_back_to_english_then_to_what_there_is() {
        let text: LocalText = serde_json::from_str(r#"{"en":"Hat","pt":"Gorro"}"#).unwrap();
        assert_eq!(text.get(Language::Pt), "Gorro");
        assert_eq!(text.get(Language::Fr), "Hat");
        let only: LocalText = serde_json::from_str(r#"{"it":"Cappello"}"#).unwrap();
        assert_eq!(only.get(Language::Fr), "Cappello");
        assert_eq!(LocalText::from("Gorro").get(Language::Es), "Gorro");
    }
}
