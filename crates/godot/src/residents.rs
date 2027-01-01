//! JSON form of the residents, living and fallen (docs/ARCHITECTURE.md § 6).
//!
//! Plain Rust (no Godot type), tested by `cargo test`. Every computed value comes from a query
//! of the core or from an accessor: this module contains no game rule.

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::model::{Away, EquipSlot, Fallen, FallenPlace, Resident, Stage};
use openshelter_core::queries;
use serde_json::{Map, Value};

use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::{optional, optional_units};

/// A resident: `{"id", "first_name", "last_name", "sex", "level", "legend", "xp", "xp_current",
/// "xp_next", "rarity", "morale", "health", "radiation", "max_health", "full_health", "room",
/// "stage", "grows_at_ms", "pregnancy", "bond", "parents", "away", "team", "training",
/// "aptitudes", "base_aptitudes", "weapon", "outfit", "pet"}`; `aptitudes` holds the effective values
/// (`queries::effective_aptitude`), `base_aptitudes` the base values. `max_health` is the
/// effective maximum (without the radiation), `full_health` the maximum before it.
#[must_use]
pub fn resident_to_json(state: &GameState, registry: &Registry, resident: &Resident) -> Value {
    let mut entry = identity_to_json(registry, resident);
    aptitudes_to_json(state, registry, resident, &mut entry);
    life_to_json(resident, &mut entry);
    let (away, team) = match resident.away() {
        None => (None, None),
        Some(Away::Exploring) => (Some("exploring"), None),
        Some(Away::Quest { team }) => (Some("quest"), Some(team.0)),
    };
    entry.insert("away".to_owned(), optional(away));
    entry.insert("team".to_owned(), optional(team));
    let progress = queries::xp_progress(state, registry, resident.id());
    entry.insert(
        "xp_current".to_owned(),
        optional(progress.map(|p| p.current)),
    );
    entry.insert(
        "xp_next".to_owned(),
        optional(progress.and_then(|p| p.next)),
    );
    entry.insert("xp".to_owned(), Value::from(resident.xp()));
    entry.insert("morale".to_owned(), Value::from(resident.morale()));
    entry.insert("health".to_owned(), units_to_json(resident.health()));
    entry.insert("radiation".to_owned(), units_to_json(resident.radiation()));
    entry.insert(
        "max_health".to_owned(),
        optional_units(queries::resident_max_health(state, registry, resident.id())),
    );
    entry.insert(
        "full_health".to_owned(),
        units_to_json(resident.max_health(registry.rules().base_max_health)),
    );
    entry.insert(
        "room".to_owned(),
        optional(resident.room().map(|room| room.0)),
    );
    for (key, slot) in [
        ("weapon", EquipSlot::Weapon),
        ("outfit", EquipSlot::Outfit),
        ("pet", EquipSlot::Pet),
    ] {
        let item = resident.equipped(slot).map(|item| item.0);
        entry.insert(key.to_owned(), optional(item));
    }
    // Only the aptitude and the value: the advance changes at every step and is given by the
    // detail of the room (`trainees`).
    let training = queries::training_status(state, registry, resident.id());
    entry.insert(
        "training".to_owned(),
        training.map_or(Value::Null, |status| {
            let mut training = Map::new();
            training.insert("aptitude".to_owned(), Value::from(status.aptitude.as_str()));
            training.insert("value".to_owned(), Value::from(status.value));
            Value::Object(training)
        }),
    );
    Value::Object(entry)
}

/// A fallen resident: `{"id", "first_name", "last_name", "sex", "level", "legend", "rarity", "place",
/// "away", "team", "fell_at_ms", "revive_cost"}`; `place` is the room it fell in (`null`: the
/// entrance, or outside when `away` is `"outside"` or `"quest"`).
#[must_use]
pub fn fallen_to_json(state: &GameState, registry: &Registry, fallen: &Fallen) -> Value {
    let resident = fallen.resident();
    let mut entry = identity_to_json(registry, resident);
    entry.insert(
        "place".to_owned(),
        optional(
            fallen
                .place()
                .and_then(FallenPlace::room)
                .map(|room| room.0),
        ),
    );
    let (away, team) = match fallen.place() {
        None | Some(FallenPlace::Room(_)) => (None, None),
        Some(FallenPlace::Outside) => (Some("outside"), None),
        Some(FallenPlace::Quest { team }) => (Some("quest"), Some(team.0)),
    };
    entry.insert("away".to_owned(), optional(away));
    entry.insert("team".to_owned(), optional(team));
    entry.insert(
        "fell_at_ms".to_owned(),
        Value::from(ms_to_godot(fallen.fell_at())),
    );
    entry.insert(
        "revive_cost".to_owned(),
        optional_units(queries::revive_cost(state, registry, resident.id())),
    );
    Value::Object(entry)
}

/// The appearance of `resident`: the indexes of the state, with the shape and the colours
/// they name in the packs (`null` without `appearance.json`). An index past the end of its
/// list, after a change of packs, wraps around.
fn look_to_json(registry: &Registry, resident: &Resident) -> Value {
    let look = resident.look();
    let mut entry = serde_json::to_value(look).unwrap_or(Value::Null);
    let (Some(fields), Some(appearance)) = (entry.as_object_mut(), registry.appearance()) else {
        return entry;
    };
    let styles = appearance.hair_styles(resident.sex());
    let pick = |len: usize, index: u8| usize::from(index).checked_rem(len);
    let style = pick(styles.len(), look.hair_style).map(|i| styles[i].id.clone());
    let color = |list: &[String], index| pick(list.len(), index).map(|i| list[i].clone());
    fields.insert("style".to_owned(), Value::from(style));
    let hair = color(&appearance.hair_colors, look.hair_color);
    fields.insert("hair".to_owned(), Value::from(hair));
    let outfit = color(&appearance.outfit_colors, look.outfit_color);
    fields.insert("outfit".to_owned(), Value::from(outfit));
    entry
}

/// The fields shared by the living and the fallen: identifier, name, sex, level, rarity.
fn identity_to_json(registry: &Registry, resident: &Resident) -> Map<String, Value> {
    let mut entry = Map::new();
    entry.insert("id".to_owned(), Value::from(resident.id().0));
    entry.insert("first_name".to_owned(), Value::from(resident.first_name()));
    entry.insert("last_name".to_owned(), Value::from(resident.last_name()));
    entry.insert(
        "sex".to_owned(),
        serde_json::to_value(resident.sex()).unwrap_or(Value::Null),
    );
    entry.insert("level".to_owned(), Value::from(resident.level()));
    entry.insert("look".to_owned(), look_to_json(registry, resident));
    entry.insert(
        "legend".to_owned(),
        optional(
            resident
                .legend()
                .map(openshelter_core::ids::ContentId::as_str),
        ),
    );
    // Without a rarity of its own, a resident has the default one (GAME_RULES § 9.2).
    let rarity = resident
        .rarity()
        .or_else(|| registry.default_rarity().map(|rarity| &rarity.id));
    entry.insert(
        "rarity".to_owned(),
        optional(rarity.map(openshelter_core::ids::ContentId::as_str)),
    );
    entry
}

fn aptitudes_to_json(
    state: &GameState,
    registry: &Registry,
    resident: &Resident,
    entry: &mut Map<String, Value>,
) {
    let mut effective = Map::new();
    let mut base = Map::new();
    for aptitude in registry.aptitudes() {
        let key = aptitude.id.as_str().to_owned();
        let value = queries::effective_aptitude(state, registry, resident.id(), &aptitude.id);
        effective.insert(key.clone(), optional(value));
        base.insert(key, Value::from(resident.base_aptitude(&aptitude.id)));
    }
    entry.insert("aptitudes".to_owned(), Value::Object(effective));
    entry.insert("base_aptitudes".to_owned(), Value::Object(base));
}

/// Stage of life, pregnancy, bond and parents.
fn life_to_json(resident: &Resident, entry: &mut Map<String, Value>) {
    let (stage, grows_at) = match resident.stage() {
        Stage::Adult => ("adult", None),
        Stage::Child { grows_at } => ("child", Some(ms_to_godot(grows_at))),
    };
    entry.insert("stage".to_owned(), Value::from(stage));
    entry.insert("grows_at_ms".to_owned(), optional(grows_at));
    let pregnancy = resident.pregnancy().map_or(Value::Null, |pregnancy| {
        let mut entry = Map::new();
        entry.insert("father".to_owned(), Value::from(pregnancy.father.0));
        entry.insert("due_ms".to_owned(), Value::from(ms_to_godot(pregnancy.due)));
        Value::Object(entry)
    });
    entry.insert("pregnancy".to_owned(), pregnancy);
    let bond = resident.bond().map_or(Value::Null, |bond| {
        let mut entry = Map::new();
        entry.insert("partner".to_owned(), Value::from(bond.partner.0));
        entry.insert("until_ms".to_owned(), Value::from(ms_to_godot(bond.until)));
        Value::Object(entry)
    });
    entry.insert("bond".to_owned(), bond);
    let parents = resident
        .parents()
        .map(|(mother, father)| Value::from(vec![mother.0, father.0]));
    entry.insert("parents".to_owned(), parents.unwrap_or(Value::Null));
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use openshelter_core::ids::ResidentId;
    use openshelter_core::test_support::{fixture_registry, fixture_sim, id};
    use openshelter_core::units::Ms;
    use openshelter_core::{Command, Simulation, save};
    use serde_json::json;

    use super::*;

    /// The phase 2 saved game of the core tests: a fallen resident (3, in the generator 9),
    /// a pregnancy (4, by 5), a child (7) and a courtship in the dormitory 11.
    pub(crate) fn phase_two_sim() -> Simulation {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../core/tests/fixtures/saves/v2_test_minimal.json");
        let text = std::fs::read_to_string(path).unwrap();
        let file = save::from_json(&text).unwrap();
        Simulation::from_save(Arc::clone(&fixture_registry("test_minimal")), file).unwrap()
    }

    #[test]
    fn resident_shows_its_aptitudes_and_its_room() {
        let sim = fixture_sim("test_minimal");
        let state = sim.state();
        let resident = state.resident(ResidentId(3)).unwrap();
        let entry = resident_to_json(state, sim.registry(), resident);
        assert_eq!(entry["id"], json!(3));
        assert_eq!(entry["first_name"], json!(resident.first_name()));
        assert_eq!(entry["last_name"], json!(resident.last_name()));
        assert!(matches!(entry["sex"].as_str(), Some("female" | "male")));
        // New resident: level 1, no experience, morale 50, health 100, no radiation.
        assert_eq!(entry["level"], json!(1));
        assert_eq!(entry["xp"], json!(0));
        assert_eq!(entry["morale"], json!(50));
        assert_eq!(entry["health"], json!(100.0));
        assert_eq!(entry["radiation"], json!(0.0));
        assert_eq!(entry["max_health"], json!(100.0));
        assert_eq!(entry["full_health"], json!(100.0));
        assert_eq!(entry["room"], json!(null));
        // test_minimal: default rarity common; seuil(1) = 0, seuil(2) = xp_level_base 100.
        assert_eq!(entry["rarity"], json!("test:common"));
        assert_eq!(entry["xp_current"], json!(0));
        assert_eq!(entry["xp_next"], json!(100));
        assert_eq!(entry["stage"], json!("adult"));
        for key in ["grows_at_ms", "pregnancy", "bond", "parents", "training"] {
            assert_eq!(entry[key], json!(null), "{key}");
        }
        let vigor = id("test:vigor");
        let base = resident.base_aptitude(&vigor);
        assert_eq!(entry["base_aptitudes"]["test:vigor"], json!(base));
        // Base values are drawn between 1 and 3, within the bounds 1..10, no bonus yet.
        assert_eq!(entry["aptitudes"]["test:vigor"], json!(base));
        assert_eq!(entry["aptitudes"].as_object().unwrap().len(), 7);
    }

    #[test]
    fn life_of_a_resident_and_the_fallen_are_described() {
        // v2 fixture of the core: a fallen resident, a pregnancy, a child and a courtship.
        let sim = phase_two_sim();
        let state = sim.state();
        let registry = sim.registry();
        let residents: Vec<Value> = state
            .residents()
            .map(|resident| resident_to_json(state, registry, resident))
            .collect();
        let child = residents
            .iter()
            .find(|entry| entry["stage"] == json!("child"))
            .unwrap();
        assert!(child["grows_at_ms"].as_u64().unwrap() > 0);
        assert!(child["parents"].is_array());
        let mother = residents
            .iter()
            .find(|entry| !entry["pregnancy"].is_null())
            .unwrap();
        assert!(mother["pregnancy"]["due_ms"].as_u64().unwrap() > 0);
        assert!(mother["pregnancy"]["father"].is_u64());
        let fallen = state.fallen().next().unwrap();
        let entry = fallen_to_json(state, registry, fallen);
        assert_eq!(entry["id"], json!(fallen.resident().id().0));
        assert_eq!(entry["fell_at_ms"], json!(ms_to_godot(fallen.fell_at())));
        assert_eq!(
            entry["place"],
            json!(
                fallen
                    .place()
                    .and_then(FallenPlace::room)
                    .map(|room| room.0)
            )
        );
        // Price at level n: 150 + 30 × (n − 1) cells (test_minimal, as base).
        let level = f64::from(fallen.resident().level());
        assert_eq!(entry["revive_cost"], json!(150.0 + 30.0 * (level - 1.0)));
    }

    #[test]
    fn a_trainee_shows_the_aptitude_of_its_room() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:gym"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(openshelter_core::ids::RoomId(9)),
        })
        .unwrap();
        sim.advance(Ms::from_millis(100));
        let state = sim.state();
        let resident = state.resident(ResidentId(3)).unwrap();
        let entry = resident_to_json(state, sim.registry(), resident);
        assert_eq!(
            entry["training"],
            json!({"aptitude": "test:vigor",
                   "value": resident.base_aptitude(&id("test:vigor"))})
        );
    }
}
