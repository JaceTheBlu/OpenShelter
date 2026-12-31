//! Every complete example of `docs/DATA_FORMAT.md` deserializes into its `Raw*` structure.
//!
//! The examples are read from the document itself, so the document and the code stay in sync.

use std::fs;
use std::path::Path;

use openshelter_core::data::raw::{
    RawAccelerator, RawAptitudesFile, RawEnemy, RawExploration, RawIncident, RawJournal,
    RawLocalization, RawLocation, RawLootTable, RawNames, RawOutside, RawPack, RawQuest, RawQuests,
    RawRarities, RawResourcesFile, RawRoom, RawRules,
};
use serde::de::DeserializeOwned;

/// The second JSON code block that follows the heading starting with `heading`.
fn parse_second<T: DeserializeOwned>(heading: &str) -> T {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/DATA_FORMAT.md");
    let doc = fs::read_to_string(path).unwrap();
    let rest = &doc[doc.find(heading).unwrap()..];
    let text = rest.split("```json\n").nth(2).unwrap();
    let text = &text[..text.find("```").unwrap()];
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{heading}: {e}\n{text}"))
}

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

#[test]
fn rarities_example_deserializes() {
    let file: RawRarities = parse("### 12.1 `rarities.json`");
    assert_eq!(file.default, "common");
    assert_eq!(file.rarities[2].aptitude_range, [5, 9]);
}

#[test]
fn phase_two_rules_example_completes_the_rules_of_the_manifest() {
    let pack: serde_json::Value =
        serde_json::from_str(&example_after("## 2. `pack.json`")).unwrap();
    let mut rules = pack["rules"].as_object().unwrap().clone();
    let fragment = example_after("### 12.3 Nouveaux objets de `rules`");
    let addition: serde_json::Value = serde_json::from_str(&format!("{{{fragment}}}")).unwrap();
    rules.extend(addition["rules"].as_object().unwrap().clone());
    let rules: RawRules = serde_json::from_str(&serde_json::to_string(&rules).unwrap()).unwrap();
    assert_eq!(rules.progression.unwrap().max_level, 50);
    assert_eq!(rules.family.unwrap().childhood_seconds, 7_200);
    assert_eq!(rules.recruitment.unwrap().radio_morale_cap, 10);
    assert_eq!(rules.healing.unwrap().medkit_heal.as_text(), "0.40");
    assert_eq!(rules.revive.unwrap().revive_cost_base, 150);
}

#[test]
fn outside_examples_deserialize() {
    let enemy: RawEnemy = parse("### 14.1 `enemies/<id>.json`");
    assert_eq!(enemy.damage, [4, 8]);
    let table: RawLootTable = parse("### 14.2 `loot_tables/<id>.json`");
    assert_eq!((table.id.as_str(), table.entries.len()), ("explore_mid", 8));
    let exploration: RawExploration = parse("### 14.3 `exploration.json`");
    assert_eq!(exploration.round_seconds, 60);
    assert_eq!(exploration.events.len(), 1);
    let journal: RawJournal = parse("### 14.4 `journal.json`");
    assert_eq!(journal.entries.returned.len(), 3);
}

#[test]
fn quest_examples_deserialize() {
    let location: RawLocation = parse("### 14.5 `locations/<id>.json` et `quests/<id>.json`");
    assert_eq!(location.map, [45, 30]);
    let section = "### 14.5 `locations/<id>.json` et `quests/<id>.json`";
    let quest: RawQuest = parse_second(section);
    assert_eq!(quest.rooms.len(), 3);
    assert_eq!(quest.rewards.plans, ["revolver"]);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/DATA_FORMAT.md");
    let doc = fs::read_to_string(path).unwrap();
    let rest = &doc[doc.find("### 14.6").unwrap()..];
    let fragment = rest.split("```json\n").nth(2).unwrap();
    let fragment = &fragment[..fragment.find("```").unwrap()];
    let value: serde_json::Value = serde_json::from_str(&format!("{{{fragment}}}")).unwrap();
    let outside: RawOutside = serde_json::from_value(value["outside"].clone()).unwrap();
    assert_eq!(outside.max_explorers, 20);
    let quests: RawQuests = serde_json::from_value(value["quests"].clone()).unwrap();
    assert_eq!(quests.unarmed_damage, [1, 2]);
    let accelerator: RawAccelerator = serde_json::from_value(value["accelerator"].clone()).unwrap();
    assert_eq!(accelerator.seconds_per_unit, 1_800);
}
