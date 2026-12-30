//! Every complete example of `docs/DATA_FORMAT.md` deserializes into its `Raw*` structure.
//!
//! The examples are read from the document itself, so the document and the code stay in sync.

use std::fs;
use std::path::Path;

use openshelter_core::data::raw::{
    RawAptitudesFile, RawIncident, RawLocalization, RawNames, RawPack, RawResourcesFile, RawRoom,
};
use serde::de::DeserializeOwned;

/// Returns the first JSON code block that follows the heading starting with `heading`.
fn example_after(heading: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/DATA_FORMAT.md");
    let doc = fs::read_to_string(path).unwrap();
    let start = doc
        .find(heading)
        .unwrap_or_else(|| panic!("heading `{heading}` not found"));
    let rest = &doc[start..];
    let open = rest.find("```json\n").unwrap() + "```json\n".len();
    let close = rest[open..].find("```").unwrap();
    rest[open..open + close].to_owned()
}

fn parse<T: DeserializeOwned>(heading: &str) -> T {
    let text = example_after(heading);
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{heading}: {e}\n{text}"))
}

#[test]
fn pack_manifest_example_deserializes() {
    let pack: RawPack = parse("## 2. `pack.json`");
    assert_eq!(pack.id, "base");
    let rules = pack.rules.unwrap();
    assert_eq!(rules.rush_base_fail.as_text(), "0.40");
    assert_eq!(rules.grid_columns, 27);
}

#[test]
fn resources_example_deserializes() {
    let file: RawResourcesFile = parse("## 3. `resources.json`");
    assert_eq!(file.resources.len(), 2);
    assert_eq!(file.resources[0].base_capacity, Some(100));
    assert_eq!(file.resources[1].base_capacity, None);
}

#[test]
fn aptitudes_example_deserializes() {
    let file: RawAptitudesFile = parse("## 4. `aptitudes.json`");
    assert_eq!(file.aptitudes[0].id, "vigor");
    assert_eq!(file.bonus_max, 5);
}

#[test]
fn room_example_deserializes() {
    let room: RawRoom = parse("## 5. `rooms/<id>.json`");
    assert_eq!(room.id, "generator");
    assert_eq!(room.production.unwrap().output, vec![10, 13, 16]);
    assert_eq!(room.sprites.len(), 3);
}

#[test]
fn incident_example_deserializes() {
    let incident: RawIncident = parse("## 6. `incidents/<id>.json`");
    assert_eq!(incident.id, "fire");
    assert_eq!(incident.damage_per_second.as_text(), "2");
    assert_eq!(incident.spread_after_seconds, Some(20));
}

#[test]
fn names_example_deserializes() {
    let names: RawNames = parse("## 7. `names.json`");
    assert_eq!(names.first_names.female, vec!["Alma", "Nora"]);
    assert_eq!(names.last_names.len(), 3);
}

#[test]
fn localization_example_deserializes() {
    let texts: RawLocalization = parse("## 8. `localization/<langue>.json`");
    assert_eq!(texts["room.generator.name"], "Générateur");
}
