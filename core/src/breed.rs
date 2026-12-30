//! Dog breeds, which mods bring. A breed is a folder: `breed.json` with its usual coats, and the
//! drawings of what differs from the mutt. The app keeps the skeleton, so clothes always fit.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::drawing;
use crate::item::{ItemError, is_plain_name};
use crate::look::{Color, Fur, Look, Pattern};

/// The drawings of a breed: each is `<part>.svg`, and goes where the art of the pet has that part.
pub const BREED_PARTS: [&str; 7] = [
    "behind",
    "markings",
    "front",
    "tail",
    "sleeping-behind",
    "sleeping-markings",
    "sleeping-front",
];
/// Without these the dog would have no face.
const REQUIRED: [&str; 2] = ["front", "sleeping-front"];
const MAX_COATS: usize = 8;

#[derive(Deserialize)]
struct Manifest {
    name: String,
    coats: Vec<CoatFile>,
}

#[derive(Deserialize)]
struct CoatFile {
    name: String,
    ears: Color,
    body: Color,
    tail_tip: Color,
    paws: Color,
    chest: Color,
    eyes: Color,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Coat {
    pub name: String,
    pub look: Look,
}

/// A breed that passed every check. Its drawings are safe to put inside a page.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Breed {
    pub id: String,
    pub name: String,
    /// The first is the one the dog gets when the breed is chosen.
    pub coats: Vec<Coat>,
    /// By part name. A part without a drawing is empty.
    #[serde(skip)]
    pub art: BTreeMap<&'static str, String>,
}

impl CoatFile {
    fn coat(self) -> Coat {
        let fur = |color| Fur {
            color,
            pattern: Pattern::Solid,
        };
        Coat {
            name: self.name,
            look: Look {
                ears: fur(self.ears),
                body: fur(self.body),
                tail_tip: fur(self.tail_tip),
                paws: fur(self.paws),
                chest: self.chest,
                eyes: self.eyes,
            },
        }
    }
}

impl Breed {
    /// `drawings` holds the SVG of each part that the folder has, by part name.
    pub fn parse(
        id: &str,
        manifest: &str,
        drawings: &BTreeMap<String, String>,
    ) -> Result<Self, ItemError> {
        let refuse = |reason: String| Err(ItemError(reason));
        if !is_plain_name(id) {
            return refuse("o nome da pasta deve ter só letras minúsculas, números e hífen".into());
        }
        let manifest: Manifest = serde_json::from_str(manifest)
            .map_err(|error| ItemError(format!("breed.json inválido: {error}")))?;
        if manifest.coats.is_empty() || manifest.coats.len() > MAX_COATS {
            return refuse(format!("a raça precisa de 1 a {MAX_COATS} pelagens"));
        }
        if let Some(missing) = REQUIRED.iter().find(|part| !drawings.contains_key(**part)) {
            return refuse(format!("falta o arquivo {missing}.svg"));
        }
        let mut art = BTreeMap::new();
        for part in BREED_PARTS {
            if let Some(source) = drawings.get(part) {
                art.insert(part, drawing::sanitize(source)?);
            }
        }
        Ok(Breed {
            id: id.to_string(),
            name: manifest.name,
            coats: manifest.coats.into_iter().map(CoatFile::coat).collect(),
            art,
        })
    }

    /// The breed as part of a mod, so that two mods can use the same folder name.
    pub fn owned_by(self, owner: &str) -> Self {
        Breed {
            id: format!("{owner}/{}", self.id),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COAT: &str = r##"{"name":"Ruivo","ears":"#111111","body":"#222222",
        "tail_tip":"#333333","paws":"#444444","chest":"#555555","eyes":"#666666"}"##;
    const DRAWING: &str = r#"<svg><path class="muzzle" d="M0 0"/></svg>"#;

    fn manifest(coats: &str) -> String {
        format!(r#"{{"name":"Shiba","coats":[{coats}]}}"#)
    }

    fn drawings(parts: &[&str]) -> BTreeMap<String, String> {
        parts
            .iter()
            .map(|part| (part.to_string(), DRAWING.to_string()))
            .collect()
    }

    #[test]
    fn reads_the_coats_and_the_safe_drawings() {
        let breed = Breed::parse("shiba", &manifest(COAT), &drawings(&REQUIRED)).unwrap();
        assert_eq!(breed.name, "Shiba");
        assert_eq!(breed.coats[0].name, "Ruivo");
        assert_eq!(
            breed.coats[0].look.chest,
            Color::try_from("#555555".to_string()).unwrap()
        );
        assert_eq!(breed.art["front"], r#"<path class="muzzle" d="M0 0"/>"#);
        assert!(!breed.art.contains_key("tail"));
        assert_eq!(breed.owned_by("racas").id, "racas/shiba");
    }

    #[test]
    fn refuses_what_would_leave_the_dog_without_a_face_or_a_color() {
        let complete = drawings(&REQUIRED);
        for missing in REQUIRED {
            let mut partial = complete.clone();
            partial.remove(missing);
            assert!(
                Breed::parse("shiba", &manifest(COAT), &partial).is_err(),
                "{missing}"
            );
        }
        assert!(Breed::parse("shiba", &manifest(""), &complete).is_err());
        assert!(Breed::parse("Bad Name", &manifest(COAT), &complete).is_err());
        let mut unsafe_one = complete.clone();
        unsafe_one.insert("tail".into(), "<svg><script/></svg>".into());
        assert!(Breed::parse("shiba", &manifest(COAT), &unsafe_one).is_err());
    }
}
