//! The items that come with the app. They pass the same checks as any other.

use crate::item::ItemFiles;

/// Read from `items/` when the app is compiled.
macro_rules! built_in {
    ($id:literal) => {
        (
            $id,
            ItemFiles {
                manifest: include_str!(concat!("../../items/", $id, "/item.json")),
                awake: include_str!(concat!("../../items/", $id, "/awake.svg")),
                sleeping: Some(include_str!(concat!("../../items/", $id, "/sleeping.svg"))),
            },
        )
    };
}

/// Each id with the files of its folder.
pub const BUILT_IN_ITEMS: [(&str, ItemFiles<'static>); 4] = [
    built_in!("beanie"),
    built_in!("bow-tie"),
    built_in!("glasses"),
    built_in!("sweater"),
];

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;
    use crate::item::{Item, Slot};

    fn project(path: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)
    }

    #[test]
    fn every_folder_of_items_is_built_in_and_accepted() {
        let mut folders: Vec<String> = fs::read_dir(project("items"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        folders.sort();
        assert_eq!(folders, BUILT_IN_ITEMS.map(|(id, _)| id));
        for (id, files) in BUILT_IN_ITEMS {
            Item::parse(id, files).unwrap_or_else(|error| panic!("{id}: {error}"));
        }
    }

    #[test]
    fn the_cat_has_a_place_for_every_slot_and_pose() {
        let art = fs::read_to_string(project("src/art/cat.svg")).unwrap();
        for slot in [Slot::Head, Slot::Face, Slot::Neck, Slot::Body] {
            let name = serde_json::to_value(slot).unwrap();
            let name = name.as_str().unwrap();
            for pose in ["awake", "sleeping"] {
                let anchor = format!(r#"data-slot="{name}" data-pose="{pose}""#);
                assert!(art.contains(&anchor), "{anchor}");
            }
        }
    }
}
