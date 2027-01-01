//! Migrations of the saves from an older `save_version` (docs/ARCHITECTURE.md § 5).
//!
//! One function per version: `MIGRATIONS[i]` turns a save of version `i + 1` into a save of
//! version `i + 2`, on its `serde_json::Value`. Each one has a test with a save of the old
//! version kept in `crates/core/tests/fixtures/saves/`.

use crate::ids::ResidentId;
use crate::model::{Look, Sex};
use serde_json::{Map, Value, json};

use crate::error::SaveError;
use crate::save::SAVE_VERSION;

/// A migration from one version to the next.
type Migration = fn(Value) -> Result<Value, SaveError>;

/// Migrations, from version 1 up.
const MIGRATIONS: &[Migration] = &[
    migrate_v1_to_v2,
    migrate_v2_to_v3,
    migrate_v3_to_v4,
    migrate_v4_to_v5,
    migrate_v5_to_v6,
    migrate_v6_to_v7,
    migrate_v7_to_v8,
];

/// Version 2 (phase 2, GAME_RULES § 9.13): the life of the residents. Adds each new field
/// with its default value. A field already there is kept: saves written while phase 2 was
/// being built hold the fields that did not have their default. A save of another shape is
/// left as it is and refused by the strict reading that follows.
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v1_to_v2(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    insert_absent(state, "courtships", json!({}));
    insert_absent(state, "fallen", json!({}));
    for resident in objects(state, "residents") {
        for (field, default) in [
            ("health_gained", json!(0)),
            ("rarity", Value::Null),
            ("training_elapsed", json!(0)),
            ("stage", json!("adult")),
            ("parents", Value::Null),
            ("bond", Value::Null),
            ("pregnancy", Value::Null),
        ] {
            insert_absent(resident, field, default);
        }
    }
    Ok(value)
}

/// Version 3 (phase 3, GAME_RULES § 10.10): the equipment. Same principle: each new field
/// gets its default value, and one already there is kept.
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v2_to_v3(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    insert_absent(state, "items", json!({}));
    insert_absent(state, "crafts", json!({}));
    insert_absent(state, "known_plans", json!([]));
    insert_absent(state, "themes_owned", json!([]));
    for room in objects(state, "rooms") {
        insert_absent(room, "theme", Value::Null);
    }
    for resident in objects(state, "residents") {
        add_equipment_slots(resident);
    }
    for fallen in objects(state, "fallen") {
        if let Some(resident) = fallen.get_mut("resident").and_then(Value::as_object_mut) {
            add_equipment_slots(resident);
        }
    }
    Ok(value)
}

/// Version 4 (phase 4, GAME_RULES § 11.11): the outside. Every resident is inside, without
/// expedition, quest team or quest done.
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v3_to_v4(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    insert_absent(state, "expeditions", json!({}));
    insert_absent(state, "quest_teams", json!({}));
    insert_absent(state, "quests_done", json!({}));
    for resident in objects(state, "residents") {
        insert_absent(resident, "away", Value::Null);
    }
    for fallen in objects(state, "fallen") {
        if let Some(resident) = fallen.get_mut("resident").and_then(Value::as_object_mut) {
            insert_absent(resident, "away", Value::Null);
        }
    }
    Ok(value)
}

/// Version 5 (phase 5, GAME_RULES § 12.12): pets, robots, crates, objectives, modes and
/// seasons. The game is in the default mode and its counters start at 0.
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v4_to_v5(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    for field in ["mode", "visitor", "calendar"] {
        insert_absent(state, field, Value::Null);
    }
    for field in ["robots", "crates", "stats"] {
        insert_absent(state, field, json!({}));
    }
    for field in [
        "objectives",
        "achievements",
        "season_gifts",
        "active_seasons",
    ] {
        insert_absent(state, field, json!([]));
    }
    insert_absent(state, "objective_reroll_ready_at", json!(0));
    for item in objects(state, "items") {
        insert_absent(item, "bonus", Value::Null);
    }
    for resident in objects(state, "residents") {
        add_pet_fields(resident);
    }
    for fallen in objects(state, "fallen") {
        if let Some(resident) = fallen.get_mut("resident").and_then(Value::as_object_mut) {
            add_pet_fields(resident);
        }
    }
    Ok(value)
}

/// Gives a resident of version 4 its empty pet slot, and its pregnancy no pet bonus.
fn add_pet_fields(resident: &mut Map<String, Value>) {
    insert_absent(resident, "pet", Value::Null);
    if let Some(pregnancy) = resident.get_mut("pregnancy").and_then(Value::as_object_mut) {
        insert_absent(pregnancy, "father_pet_bonus", json!(0));
    }
}

/// Gives a resident of version 2 its two empty slots.
fn add_equipment_slots(resident: &mut Map<String, Value>) {
    insert_absent(resident, "weapon", Value::Null);
    insert_absent(resident, "outfit", Value::Null);
}

/// The objects of the collection `field` of `state`.
fn objects<'a>(
    state: &'a mut Map<String, Value>,
    field: &str,
) -> impl Iterator<Item = &'a mut Map<String, Value>> {
    let collection = state.get_mut(field).and_then(Value::as_object_mut);
    collection
        .into_iter()
        .flat_map(Map::values_mut)
        .filter_map(Value::as_object_mut)
}

/// Adds `field` to `object` unless it is already there.
fn insert_absent(object: &mut Map<String, Value>, field: &str, default: Value) {
    object.entry(field).or_insert(default);
}

/// Version 6 (parity, GAME_RULES § 13.6): the date of the successes of the quests and the
/// legendary residents.
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v5_to_v6(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    insert_absent(state, "legends_met", Value::Array(Vec::new()));
    for record in objects(state, "quests_done") {
        insert_absent(record, "day", Value::Null);
    }
    for resident in objects(state, "residents") {
        insert_absent(resident, "unique", Value::Null);
    }
    for fallen in objects(state, "fallen") {
        if let Some(resident) = fallen.get_mut("resident").and_then(Value::as_object_mut) {
            insert_absent(resident, "unique", Value::Null);
        }
    }
    Ok(value)
}

/// Gives `resident` the appearance it had: the one drawn from its identifier and its sex. A
/// resident without them is left alone: reading the state will refuse it.
fn insert_initial_look(resident: &mut Map<String, Value>) {
    let id = resident
        .get("id")
        .and_then(Value::as_u64)
        .and_then(|id| u32::try_from(id).ok());
    let sex = resident
        .get("sex")
        .and_then(|sex| serde_json::from_value::<Sex>(sex.clone()).ok());
    if let (Some(id), Some(sex)) = (id, sex) {
        insert_absent(resident, "look", json!(Look::initial(ResidentId(id), sex)));
    }
}

/// Version 7 (GAME_RULES § 14.4): the name of the shelter (a shelter of before has none) and
/// the appearance of the residents (the one they had).
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v6_to_v7(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    insert_absent(state, "shelter_name", json!(""));
    for resident in objects(state, "residents") {
        insert_initial_look(resident);
    }
    for fallen in objects(state, "fallen") {
        if let Some(resident) = fallen.get_mut("resident").and_then(Value::as_object_mut) {
            insert_initial_look(resident);
        }
    }
    Ok(value)
}

/// Version 8 (GAME_RULES § 14.5): whether the welcome tutorial already brought its resident.
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v7_to_v8(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    insert_absent(state, "tutorial_over", json!(false));
    Ok(value)
}

/// Migrates `value`, a save of version `from`, up to [`SAVE_VERSION`].
///
/// # Errors
/// [`SaveError::UnsupportedVersion`] if `from` is 0 or a migration is missing, or the error
/// of a migration.
pub(crate) fn migrate(mut value: Value, from: u32) -> Result<Value, SaveError> {
    if from == 0 {
        return Err(SaveError::UnsupportedVersion { found: from });
    }
    for version in from..SAVE_VERSION {
        let index = usize::try_from(version - 1).unwrap_or(usize::MAX);
        let Some(migration) = MIGRATIONS.get(index) else {
            return Err(SaveError::UnsupportedVersion { found: from });
        };
        value = migration(value)?;
        if let Some(object) = value.as_object_mut() {
            object.insert("save_version".to_owned(), Value::from(version + 1));
        }
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_version_is_unchanged() {
        let value = serde_json::json!({ "save_version": SAVE_VERSION, "x": 1 });
        assert_eq!(migrate(value.clone(), SAVE_VERSION).unwrap(), value);
    }

    #[test]
    fn version_1_gets_the_fields_of_phase_two() {
        let old = json!({
            "save_version": 1,
            "state": { "residents": { "3": { "xp": 7 }, "4": { "rarity": "test:rare" } } }
        });
        let resident = json!({
            "health_gained": 0, "rarity": null, "training_elapsed": 0, "stage": "adult",
            "parents": null, "bond": null, "pregnancy": null, "weapon": null, "outfit": null,
            "away": null, "pet": null, "unique": null
        });
        let mut first = resident.clone();
        first["xp"] = json!(7);
        let mut second = resident;
        second["rarity"] = json!("test:rare");
        assert_eq!(
            migrate(old, 1).unwrap(),
            json!({
                "save_version": 8,
                "state": {
                    "mode": null, "visitor": null, "calendar": null, "robots": {}, "crates": {},
                    "stats": {}, "objectives": [], "achievements": [], "season_gifts": [],
                    "active_seasons": [], "objective_reroll_ready_at": 0,
                    "courtships": {}, "fallen": {},
                    "items": {}, "crafts": {}, "known_plans": [], "themes_owned": [],
                    "expeditions": {}, "quest_teams": {}, "quests_done": {}, "legends_met": [], "shelter_name": "", "tutorial_over": false,
                    "residents": { "3": first, "4": second }
                }
            })
        );
    }

    #[test]
    fn version_2_gets_the_fields_of_phase_three() {
        let old = json!({
            "save_version": 2,
            "state": {
                "rooms": { "1": { "level": 2 } },
                "residents": { "3": { "xp": 7 } },
                "fallen": { "4": { "fell_at": 9, "resident": { "xp": 1 } } }
            }
        });
        assert_eq!(
            migrate(old, 2).unwrap(),
            json!({
                "save_version": 8,
                "state": {
                    "mode": null, "visitor": null, "calendar": null, "robots": {}, "crates": {},
                    "stats": {}, "objectives": [], "achievements": [], "season_gifts": [],
                    "active_seasons": [], "objective_reroll_ready_at": 0,
                    "items": {}, "crafts": {}, "known_plans": [], "themes_owned": [],
                    "expeditions": {}, "quest_teams": {}, "quests_done": {}, "legends_met": [], "shelter_name": "", "tutorial_over": false,
                    "rooms": { "1": { "level": 2, "theme": null } },
                    "residents": { "3": {
                        "xp": 7, "weapon": null, "outfit": null, "away": null, "pet": null,
                        "unique": null
                    } },
                    "fallen": { "4": {
                        "fell_at": 9,
                        "resident": {
                            "xp": 1, "weapon": null, "outfit": null, "away": null, "pet": null,
                            "unique": null
                        }
                    } }
                }
            })
        );
    }

    #[test]
    fn version_3_gets_the_fields_of_phase_four() {
        let old = json!({
            "save_version": 3,
            "state": {
                "residents": { "3": { "xp": 7 } },
                "fallen": { "4": { "place": 9, "resident": { "xp": 1 } } }
            }
        });
        assert_eq!(
            migrate(old, 3).unwrap(),
            json!({
                "save_version": 8,
                "state": {
                    "mode": null, "visitor": null, "calendar": null, "robots": {}, "crates": {},
                    "stats": {}, "objectives": [], "achievements": [], "season_gifts": [],
                    "active_seasons": [], "objective_reroll_ready_at": 0,
                    "expeditions": {}, "quest_teams": {}, "quests_done": {}, "legends_met": [], "shelter_name": "", "tutorial_over": false,
                    "residents": { "3": { "xp": 7, "away": null, "pet": null, "unique": null } },
                    "fallen": { "4": {
                        "place": 9, "resident": { "xp": 1, "away": null, "pet": null, "unique": null }
                    } }
                }
            })
        );
    }

    #[test]
    fn version_4_gets_the_fields_of_phase_five() {
        let old = json!({
            "save_version": 4,
            "state": {
                "items": { "7": { "id": 7 } },
                "residents": { "3": { "pregnancy": { "due": 9 } }, "4": { "pregnancy": null } },
                "fallen": { "5": { "resident": { "pregnancy": null } } }
            }
        });
        assert_eq!(
            migrate(old, 4).unwrap(),
            json!({
                "save_version": 8,
                "state": {
                    "mode": null, "visitor": null, "calendar": null, "robots": {},
                    "crates": {}, "stats": {}, "objectives": [], "achievements": [],
                    "season_gifts": [], "active_seasons": [], "objective_reroll_ready_at": 0,
                    "legends_met": [], "shelter_name": "", "tutorial_over": false, "items": { "7": { "id": 7, "bonus": null } },
                    "residents": {
                        "3": {
                            "pregnancy": { "due": 9, "father_pet_bonus": 0 }, "pet": null,
                            "unique": null
                        },
                        "4": { "pregnancy": null, "pet": null, "unique": null }
                    },
                    "fallen": { "5": { "resident": {
                        "pregnancy": null, "pet": null, "unique": null
                    } } }
                }
            })
        );
    }

    #[test]
    fn version_5_gets_the_date_of_the_successes_of_the_quests() {
        let old = json!({
            "save_version": 5,
            "state": { "quests_done": { "test:first": { "successes": 2 } } }
        });
        assert_eq!(
            migrate(old, 5).unwrap(),
            json!({
                "save_version": 8,
                "state": {
                    "legends_met": [], "shelter_name": "", "tutorial_over": false,
                    "quests_done": { "test:first": { "successes": 2, "day": null } }
                }
            })
        );
    }

    #[test]
    fn version_zero_is_unsupported() {
        let value = serde_json::json!({ "save_version": 0 });
        assert_eq!(
            migrate(value, 0),
            Err(SaveError::UnsupportedVersion { found: 0 })
        );
    }
}
