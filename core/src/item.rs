//! Clothes and accessories. An item is a folder: `item.json`, `awake.svg` and,
//! optionally, `sleeping.svg`. Built-in items and mods use the same format.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::drawing;
use crate::look::Color;

/// Where an item is worn. One item per slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Head,
    Face,
    Neck,
    Body,
    /// Keyboard and mouse replace the drawing of the cat's own.
    Keyboard,
    Mouse,
}

/// A part of an item that the person can dye. The art reads it as `var(--dye-key)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dye {
    pub key: String,
    pub label: String,
    pub default: Color,
}

#[derive(Deserialize)]
struct Manifest {
    name: String,
    slot: Slot,
    #[serde(default)]
    colors: Vec<Dye>,
}

/// The contents of the files of an item folder.
#[derive(Debug, Clone, Copy)]
pub struct ItemFiles<'a> {
    pub manifest: &'a str,
    pub awake: &'a str,
    pub sleeping: Option<&'a str>,
}

/// An item that passed every check. Its drawings are safe to put inside a page.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub colors: Vec<Dye>,
    #[serde(skip)]
    pub awake: String,
    #[serde(skip)]
    pub sleeping: Option<String>,
}

/// Why an item was refused, written for the person who made it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemError(pub String);

impl std::fmt::Display for ItemError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ItemError {}

/// Ids and colour keys end up in file paths and CSS names: keep them plain.
pub(crate) fn is_plain_name(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 40
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

impl Item {
    /// The item as part of a mod, so that two mods can use the same folder name.
    pub fn owned_by(self, owner: &str) -> Self {
        Item {
            id: format!("{owner}/{}", self.id),
            ..self
        }
    }

    pub fn parse(id: &str, files: ItemFiles<'_>) -> Result<Self, ItemError> {
        let refuse = |reason: &str| Err(ItemError(reason.to_string()));
        if !is_plain_name(id) {
            return refuse("o nome da pasta deve ter só letras minúsculas, números e hífen");
        }
        let manifest: Manifest = serde_json::from_str(files.manifest)
            .map_err(|error| ItemError(format!("item.json inválido: {error}")))?;
        if !manifest.colors.iter().all(|dye| is_plain_name(&dye.key)) {
            return refuse("a chave de cor deve ter só letras minúsculas, números e hífen");
        }
        Ok(Item {
            id: id.to_string(),
            name: manifest.name,
            slot: manifest.slot,
            colors: manifest.colors,
            awake: drawing::sanitize(files.awake)?,
            sleeping: files.sleeping.map(drawing::sanitize).transpose()?,
        })
    }
}

/// Every item the cat can wear.
#[derive(Debug, Default, Clone)]
pub struct Wardrobe(BTreeMap<String, Item>);

impl Wardrobe {
    /// Keeps the first item of each id, so that a folder cannot replace a built-in item.
    pub fn add(&mut self, item: Item) -> Result<(), ItemError> {
        if self.0.contains_key(&item.id) {
            return Err(ItemError("já existe um item com este nome".into()));
        }
        self.0.insert(item.id.clone(), item);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&Item> {
        self.0.get(id)
    }

    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.0.values()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const HAT: &str = r##"{"name":"Gorro","slot":"head",
        "colors":[{"key":"main","label":"Cor","default":"#d94f4f"}]}"##;

    fn files<'a>(manifest: &'a str, awake: &'a str) -> ItemFiles<'a> {
        ItemFiles {
            manifest,
            awake,
            sleeping: None,
        }
    }

    fn svg(body: &str) -> String {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{body}</svg>"#)
    }

    pub(crate) fn hat(id: &str) -> Item {
        let awake = svg(r#"<circle cx="1" cy="2" r="3" style="fill: var(--main)"/>"#);
        Item::parse(id, files(HAT, &awake)).unwrap()
    }

    fn drawing_of(body: &str) -> Result<String, ItemError> {
        let awake = svg(body);
        let files = files(HAT, &awake);
        Item::parse("hat", files).map(|item| item.awake)
    }

    #[test]
    fn reads_the_manifest_and_the_drawings() {
        let awake = svg(r#"<path d="M0 0 L1 1"/>"#);
        let sleeping = svg(r#"<rect x="1" y="1" width="2" height="2"/>"#);
        let files = ItemFiles {
            manifest: HAT,
            awake: &awake,
            sleeping: Some(&sleeping),
        };
        let item = Item::parse("gorro-1", files).unwrap();
        assert_eq!((item.id.as_str(), item.name.as_str()), ("gorro-1", "Gorro"));
        assert_eq!(item.slot, Slot::Head);
        assert_eq!(item.colors[0].key, "main");
        assert_eq!(item.awake, r#"<path d="M0 0 L1 1"/>"#);
        assert!(item.sleeping.unwrap().starts_with("<rect"));
    }

    #[test]
    fn keeps_groups_colors_and_the_cat_outline() {
        let body = r##"<g transform="rotate(5 1 1)"><path class="outline" d="M0 0" fill="#fff" style="fill: var(--main); stroke-width: 2"/></g>"##;
        assert_eq!(drawing_of(body).unwrap(), body);
    }

    #[test]
    fn keeps_the_lights_of_a_keyboard_or_mouse() {
        let body =
            r#"<path class="light-left mark" d="M0 0"/><path class="light-right" d="M1 1"/>"#;
        assert_eq!(
            drawing_of(body).unwrap(),
            r#"<path class="light-left" d="M0 0"/><path class="light-right" d="M1 1"/>"#
        );
    }

    #[test]
    fn drops_what_drawing_programs_leave_behind() {
        let awake = r#"<?xml version="1.0"?>
            <!-- made in an editor -->
            <svg xmlns="http://www.w3.org/2000/svg" xmlns:ink="urn:editor">
              <title>hat</title><metadata><ink:data/></metadata><ink:view/><defs/>
              <path id="paw-left" class="mark" ink:label="x" onclick="alert(1)" d="M0 0"/>
            </svg>"#;
        let files = files(HAT, awake);
        assert_eq!(
            Item::parse("hat", files).unwrap().awake,
            r#"<path d="M0 0"/>"#
        );
    }

    #[test]
    fn keeps_only_paint_properties_of_a_style() {
        let body = r#"<path style="display: none; fill: red;--line: blue; Stroke-Width:2;animation: x 1s"/>"#;
        assert_eq!(
            drawing_of(body).unwrap(),
            r#"<path style="fill: red; stroke-width: 2"/>"#
        );
    }

    #[test]
    fn refuses_what_could_run_code_or_fetch_things() {
        for body in [
            "<script>alert(1)</script>",
            "<style>* { display: none }</style>",
            r#"<image href="https://example.com/a.png"/>"#,
            r#"<use href="other.svg"/>"#,
            "<foreignObject/>",
            r#"<g><animate attributeName="x"/></g>"#,
            r#"<path fill="url(https://example.com/a)"/>"#,
            r#"<path style="fill: URL(a)"/>"#,
            r#"<path style="fill: u\72l(a)"/>"#,
            r#"<path style="fill: red/**/"/>"#,
            r#"<path d="&quot;&gt;&lt;script&gt;"/>"#,
            "<defs><path/></defs>",
            "<text>hi</text>",
        ] {
            assert!(drawing_of(body).is_err(), "{body}");
        }
    }

    #[test]
    fn refuses_broken_or_oversized_files() {
        let too_deep = "<g>".repeat(40) + &"</g>".repeat(40);
        let too_big = format!(r#"<path d="{}"/>"#, "0".repeat(70_000));
        for body in ["<path", too_deep.as_str(), too_big.as_str()] {
            assert!(drawing_of(body).is_err());
        }
        for awake in [
            "<html/>",
            "",
            r#"<!DOCTYPE svg [<!ENTITY a "b">]><svg xmlns="http://www.w3.org/2000/svg"/>"#,
        ] {
            let files = files(HAT, awake);
            assert!(Item::parse("hat", files).is_err(), "{awake}");
        }
    }

    #[test]
    fn refuses_a_bad_manifest_or_id() {
        let awake = svg("");
        let bad_key = HAT.replace("\"main\"", "\"ma in\"");
        let bad_color = HAT.replace("#d94f4f", "red");
        for (id, manifest) in [
            ("hat", "{}"),
            ("hat", bad_key.as_str()),
            ("hat", bad_color.as_str()),
            ("../hat", HAT),
            ("", HAT),
        ] {
            let files = files(manifest, &awake);
            assert!(Item::parse(id, files).is_err(), "{id} {manifest}");
        }
    }

    #[test]
    fn a_wardrobe_keeps_the_first_item_of_an_id() {
        let mut wardrobe = Wardrobe::default();
        wardrobe.add(hat("hat")).unwrap();
        assert!(wardrobe.add(hat("hat")).is_err());
        assert_eq!(wardrobe.items().count(), 1);
    }
}
