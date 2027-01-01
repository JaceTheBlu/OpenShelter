//! Conversions between the core types, their JSON form and the Godot values.
//!
//! Commands and events go through their `serde` form (docs/ARCHITECTURE.md § 6): a
//! `Dictionary` becomes a [`serde_json::Value`] tree (no JSON text), then a `Command`.
//! Quantities shown to the player are converted for the display: `Milli` becomes a float
//! in units, `Ms` an integer of milliseconds. Contains no game rule.

use godot::builtin::{
    AnyArray, GString, StringName, VarArray, VarDictionary, Variant, VariantType,
};
use godot::meta::ToGodot;
use openshelter_core::error::DataError;
use openshelter_core::units::{Milli, Ms};
use openshelter_core::{Command, SimEvent};
use serde_json::{Map, Number, Value};

use crate::session::BridgeError;

/// Milli-units in one unit (docs/ARCHITECTURE.md § 3.7).
const MILLIS_PER_UNIT: f64 = 1_000.0;

// --- Core <-> JSON (plain Rust, tested by `cargo test`) ---

/// Reads a core `Command` from its JSON form (`{"type": "build_room", …}`).
///
/// # Errors
/// [`BridgeError::MalformedCommand`] if `value` is not a valid command.
pub fn command_from_json(value: Value) -> Result<Command, BridgeError> {
    serde_json::from_value(value).map_err(|error| BridgeError::MalformedCommand {
        message: error.to_string(),
    })
}

/// JSON form of an event (`{"type": "room_built", "room": 12}`).
///
/// # Errors
/// [`BridgeError::Internal`] if the event cannot be serialized (never expected: events only
/// hold integers, strings and identifiers).
pub fn event_to_json(event: &SimEvent) -> Result<Value, BridgeError> {
    serde_json::to_value(event).map_err(|error| BridgeError::Internal {
        message: error.to_string(),
    })
}

/// A pack loading error for the display: `{"file", "field", "message"}`.
#[must_use]
pub fn data_error_to_json(error: &DataError) -> Value {
    let mut entry = Map::new();
    entry.insert("file".to_owned(), Value::from(error.file.clone()));
    entry.insert("field".to_owned(), Value::from(error.field.clone()));
    entry.insert("message".to_owned(), Value::from(error.kind.to_string()));
    Value::Object(entry)
}

/// A quantity in units, for the display (`Milli(2500)` gives `2.5`).
#[must_use]
pub fn milli_to_units(quantity: Milli) -> f64 {
    // Display only: an `i64` of milli-units is exact in an `f64` up to 2^53 (9 billion
    // units), far above any stock.
    #[allow(clippy::cast_precision_loss)]
    let millis = quantity.as_millis() as f64;
    millis / MILLIS_PER_UNIT
}

/// A duration for Godot, in milliseconds; saturates at `i64::MAX` (292 million years).
#[must_use]
pub fn ms_to_godot(duration: Ms) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

/// A duration received from Godot, in milliseconds.
///
/// # Errors
/// [`BridgeError::InvalidArgument`] if `millis` is negative.
pub fn ms_from_godot(millis: i64) -> Result<Ms, BridgeError> {
    u64::try_from(millis)
        .map(Ms::from_millis)
        .map_err(|_| BridgeError::InvalidArgument {
            message: format!("duration {millis} ms is negative"),
        })
}

/// A seed received from Godot: the 64 bits of the integer, so every `int` is a valid seed.
#[must_use]
pub const fn seed_from_godot(seed: i64) -> u64 {
    seed.cast_unsigned()
}

/// A quantity in units as a JSON number (`Milli(2500)` gives `2.5`).
#[must_use]
pub fn units_to_json(quantity: Milli) -> Value {
    Number::from_f64(milli_to_units(quantity)).map_or(Value::Null, Value::Number)
}

// --- JSON <-> Godot values (need the engine: tested by GUT) ---

/// Converts a Godot value (`null`, `bool`, `int`, `float`, `String`, `StringName`, `Array`,
/// `Dictionary` with text keys) into JSON.
///
/// # Errors
/// [`BridgeError::MalformedCommand`] for any other type, a non-text key or a non-finite float.
pub fn variant_to_json(value: &Variant) -> Result<Value, BridgeError> {
    match value.get_type() {
        VariantType::NIL => Ok(Value::Null),
        VariantType::BOOL => Ok(Value::Bool(value.to::<bool>())),
        VariantType::INT => Ok(Value::from(value.to::<i64>())),
        VariantType::FLOAT => Number::from_f64(value.to::<f64>())
            .map(Value::Number)
            .ok_or_else(|| malformed("a float is not finite")),
        VariantType::STRING => Ok(Value::String(value.to::<GString>().to_string())),
        VariantType::STRING_NAME => Ok(Value::String(value.to::<StringName>().to_string())),
        // A typed array (`Array[int]`) is accepted like an untyped one.
        VariantType::ARRAY => value
            .to::<AnyArray>()
            .iter_shared()
            .map(|item| variant_to_json(&item))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        VariantType::DICTIONARY => dictionary_to_json(&value.to::<VarDictionary>()),
        other => Err(malformed(&format!("type {other:?} is not accepted"))),
    }
}

/// Converts a Godot `Dictionary` with text keys into a JSON object.
///
/// # Errors
/// [`BridgeError::MalformedCommand`] if a key is not text or a value cannot be converted.
pub fn dictionary_to_json(dictionary: &VarDictionary) -> Result<Value, BridgeError> {
    let mut object = Map::new();
    for (key, item) in dictionary.iter_shared() {
        let key = match key.get_type() {
            VariantType::STRING => key.to::<GString>().to_string(),
            VariantType::STRING_NAME => key.to::<StringName>().to_string(),
            _ => return Err(malformed("a dictionary key is not text")),
        };
        object.insert(key, variant_to_json(&item)?);
    }
    Ok(Value::Object(object))
}

/// Converts JSON into a Godot value: integers that fit an `i64` become `int`, other numbers
/// `float`, objects `Dictionary`, arrays `Array`.
#[must_use]
pub fn json_to_variant(value: &Value) -> Variant {
    match value {
        Value::Null => Variant::nil(),
        Value::Bool(flag) => flag.to_variant(),
        Value::Number(number) => number.as_i64().map_or_else(
            || number.as_f64().unwrap_or(f64::NAN).to_variant(),
            |integer| integer.to_variant(),
        ),
        Value::String(text) => GString::from(text.as_str()).to_variant(),
        Value::Array(items) => items
            .iter()
            .map(json_to_variant)
            .collect::<VarArray>()
            .to_variant(),
        Value::Object(object) => json_to_dictionary(object).to_variant(),
    }
}

/// Converts a JSON object into a Godot `Dictionary` with `String` keys.
#[must_use]
pub fn json_to_dictionary(object: &Map<String, Value>) -> VarDictionary {
    let mut dictionary = VarDictionary::new();
    for (key, item) in object {
        dictionary.set(
            &GString::from(key.as_str()).to_variant(),
            &json_to_variant(item),
        );
    }
    dictionary
}

fn malformed(message: &str) -> BridgeError {
    BridgeError::MalformedCommand {
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use openshelter_core::AcceleratorTarget;
    use openshelter_core::error::CommandError;
    use openshelter_core::ids::{
        ContentId, ElevatorId, ItemId, ResidentId, RobotId, RoomId, TeamId,
    };
    use openshelter_core::model::CalendarDate;
    use openshelter_core::model::{ArrivalSource, EquipSlot, ItemSource, Look, ScrapReason};
    use openshelter_core::model::{CrateSource, Loot};
    use openshelter_core::units::Bp;
    use serde_json::json;

    use super::*;

    fn id(text: &str) -> ContentId {
        ContentId::parse(text).unwrap()
    }

    /// `type` of every command; a new variant does not compile until it is added here and
    /// to [`every_command_is_read_from_its_json_form`].
    const fn command_type(command: &Command) -> &'static str {
        match *command {
            Command::BuildRoom { .. } => "build_room",
            Command::BuildElevator { .. } => "build_elevator",
            Command::UpgradeRoom { .. } => "upgrade_room",
            Command::DestroyRoom { .. } => "destroy_room",
            Command::AssignResident { .. } => "assign_resident",
            Command::Collect { .. } => "collect",
            Command::Rush { .. } => "rush",
            Command::UseMedkit { .. } => "use_medkit",
            Command::UseAntirad { .. } => "use_antirad",
            Command::ReviveResident { .. } => "revive_resident",
            Command::DismissFallen { .. } => "dismiss_fallen",
            Command::EvictResident { .. } => "evict_resident",
            Command::RenameResident { .. } => "rename_resident",
            Command::RenameShelter { .. } => "rename_shelter",
            Command::TutorialArrival => "tutorial_arrival",
            Command::EndTutorial => "end_tutorial",
            Command::SetAppearance { .. } => "set_appearance",
            Command::SwapResident { .. } => "swap_resident",
            Command::TestGiveItem { .. } => "test_give_item",
            Command::PlaceRobot { .. } => "place_robot",
            Command::RepairRobot { .. } => "repair_robot",
            Command::ClaimObjective { .. } => "claim_objective",
            Command::CatchVisitor { .. } => "catch_visitor",
            Command::SetCalendarDate { .. } => "set_calendar_date",
            Command::RerollObjective { .. } => "reroll_objective",
            Command::OpenCrate { .. } => "open_crate",
            Command::TestGiveCrate { .. } => "test_give_crate",
            Command::SendRobot { .. } => "send_robot",
            Command::RecallRobot { .. } => "recall_robot",
            Command::TestGiveRobot { .. } => "test_give_robot",
            Command::EquipItem { .. } => "equip_item",
            Command::UnequipItem { .. } => "unequip_item",
            Command::ScrapItem { .. } => "scrap_item",
            Command::SellItem { .. } => "sell_item",
            Command::StartCraft { .. } => "start_craft",
            Command::CancelCraft { .. } => "cancel_craft",
            Command::TestGrantPlan { .. } => "test_grant_plan",
            Command::TestRollLoot { .. } => "test_roll_loot",
            Command::StartExploration { .. } => "start_exploration",
            Command::RecallExplorer { .. } => "recall_explorer",
            Command::StartQuest { .. } => "start_quest",
            Command::QuestChoose { .. } => "quest_choose",
            Command::AbandonQuest { .. } => "abandon_quest",
            Command::QuestUseMedkit { .. } => "quest_use_medkit",
            Command::QuestTarget { .. } => "quest_target",
            Command::UseAccelerator { .. } => "use_accelerator",
            Command::QuestCritical { .. } => "quest_critical",
            Command::ClearExpeditionReport { .. } => "clear_expedition_report",
            Command::SetRoomTheme { .. } => "set_room_theme",
            Command::TestAdjustStock { .. } => "test_adjust_stock",
            Command::TestStartIncident { .. } => "test_start_incident",
        }
    }

    /// Commands of the life of the residents (phase 2) with their JSON form.
    fn life_command_cases() -> Vec<(Value, Command)> {
        vec![
            (
                json!({"type": "tutorial_arrival"}),
                Command::TutorialArrival,
            ),
            (json!({"type": "end_tutorial"}), Command::EndTutorial),
            (
                json!({"type": "evict_resident", "resident": 3}),
                Command::EvictResident {
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "set_appearance", "resident": 3, "look":
                       {"hair_style": 1, "hair_color": 2, "outfit_color": 4, "beard": false}}),
                Command::SetAppearance {
                    resident: ResidentId(3),
                    look: Look {
                        hair_style: 1,
                        hair_color: 2,
                        outfit_color: 4,
                        beard: false,
                    },
                },
            ),
            (
                json!({"type": "rename_shelter", "name": "Cairn"}),
                Command::RenameShelter {
                    name: "Cairn".to_owned(),
                },
            ),
            (
                json!({"type": "rename_resident", "resident": 3, "first_name": "Ada",
                       "last_name": "Roy"}),
                Command::RenameResident {
                    resident: ResidentId(3),
                    first_name: "Ada".to_owned(),
                    last_name: "Roy".to_owned(),
                },
            ),
            (
                json!({"type": "use_medkit", "resident": 3}),
                Command::UseMedkit {
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "use_antirad", "resident": 3}),
                Command::UseAntirad {
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "revive_resident", "resident": 3}),
                Command::ReviveResident {
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "dismiss_fallen", "resident": 3}),
                Command::DismissFallen {
                    resident: ResidentId(3),
                },
            ),
        ]
    }

    /// The commands of the outside (phase 4) with their JSON form.
    fn outside_command_cases() -> Vec<(Value, Command)> {
        vec![
            (
                json!({"type": "start_quest", "quest": "test:errand", "team": [3, 4],
                       "medkits": 1}),
                Command::StartQuest {
                    quest: id("test:errand"),
                    team: vec![ResidentId(3), ResidentId(4)],
                    medkits: 1,
                },
            ),
            (
                json!({"type": "quest_choose", "team": 9, "option": 1}),
                Command::QuestChoose {
                    team: TeamId(9),
                    option: 1,
                },
            ),
            (
                json!({"type": "abandon_quest", "team": 9}),
                Command::AbandonQuest { team: TeamId(9) },
            ),
            (
                json!({"type": "use_accelerator", "target": {"team": 9}}),
                Command::UseAccelerator {
                    target: AcceleratorTarget::Team(TeamId(9)),
                },
            ),
            (
                json!({"type": "quest_target", "team": 9, "enemy": 1}),
                Command::QuestTarget {
                    team: TeamId(9),
                    enemy: 1,
                },
            ),
            (
                json!({"type": "quest_critical", "team": 9, "resident": 3}),
                Command::QuestCritical {
                    team: TeamId(9),
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "quest_use_medkit", "team": 9, "resident": 3}),
                Command::QuestUseMedkit {
                    team: TeamId(9),
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "recall_explorer", "resident": 3}),
                Command::RecallExplorer {
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "clear_expedition_report", "resident": 3}),
                Command::ClearExpeditionReport {
                    resident: ResidentId(3),
                },
            ),
            (
                json!({"type": "start_exploration", "resident": 3, "medkits": 2, "antirads": 1}),
                Command::StartExploration {
                    resident: ResidentId(3),
                    medkits: 2,
                    antirads: 1,
                },
            ),
        ]
    }

    /// Commands of the equipment (phase 3) with their JSON form.
    fn phase_five_command_cases() -> Vec<(Value, Command)> {
        vec![
            (
                json!({"type": "place_robot", "robot": 7, "floor": 2}),
                Command::PlaceRobot {
                    robot: RobotId(7),
                    floor: Some(2),
                },
            ),
            (
                json!({"type": "set_calendar_date", "year": 2027, "month": 1, "day": 3}),
                Command::SetCalendarDate {
                    date: CalendarDate {
                        year: 2027,
                        month: 1,
                        day: 3,
                    },
                },
            ),
            (
                json!({"type": "catch_visitor", "room": 9}),
                Command::CatchVisitor { room: RoomId(9) },
            ),
            (
                json!({"type": "claim_objective", "slot": 1}),
                Command::ClaimObjective { slot: 1 },
            ),
            (
                json!({"type": "reroll_objective", "slot": 1}),
                Command::RerollObjective { slot: 1 },
            ),
            (
                json!({"type": "open_crate", "crate": "test:box"}),
                Command::OpenCrate {
                    supply: id("test:box"),
                },
            ),
            (
                json!({"type": "test_give_crate", "crate": "test:box"}),
                Command::TestGiveCrate {
                    supply: id("test:box"),
                },
            ),
            (
                json!({"type": "send_robot", "robot": 7}),
                Command::SendRobot { robot: RobotId(7) },
            ),
            (
                json!({"type": "recall_robot", "robot": 7}),
                Command::RecallRobot { robot: RobotId(7) },
            ),
            (
                json!({"type": "repair_robot", "robot": 7}),
                Command::RepairRobot { robot: RobotId(7) },
            ),
            (
                json!({"type": "test_give_robot", "def": "test:bot"}),
                Command::TestGiveRobot {
                    def: id("test:bot"),
                },
            ),
        ]
    }

    fn equipment_command_cases() -> Vec<(Value, Command)> {
        vec![
            (
                json!({"type": "set_room_theme", "room": 9, "theme": null}),
                Command::SetRoomTheme {
                    room: RoomId(9),
                    theme: None,
                },
            ),
            (
                json!({"type": "test_grant_plan", "recipe": "test:blade"}),
                Command::TestGrantPlan {
                    recipe: id("test:blade"),
                },
            ),
            (
                json!({"type": "test_roll_loot", "table": "test:junk"}),
                Command::TestRollLoot {
                    table: id("test:junk"),
                },
            ),
            (
                json!({"type": "cancel_craft", "room": 9}),
                Command::CancelCraft { room: RoomId(9) },
            ),
            (
                json!({"type": "start_craft", "room": 9, "recipe": "test:blade"}),
                Command::StartCraft {
                    room: RoomId(9),
                    recipe: id("test:blade"),
                },
            ),
            (
                json!({"type": "scrap_item", "item": 7}),
                Command::ScrapItem { item: ItemId(7) },
            ),
            (
                json!({"type": "sell_item", "item": 7}),
                Command::SellItem { item: ItemId(7) },
            ),
            (
                json!({"type": "unequip_item", "resident": 3, "slot": "outfit"}),
                Command::UnequipItem {
                    resident: ResidentId(3),
                    slot: EquipSlot::Outfit,
                },
            ),
            (
                json!({"type": "equip_item", "resident": 3, "item": 7}),
                Command::EquipItem {
                    resident: ResidentId(3),
                    item: ItemId(7),
                },
            ),
            (
                json!({"type": "test_give_item", "def": "test:blade"}),
                Command::TestGiveItem {
                    def: id("test:blade"),
                },
            ),
        ]
    }

    #[test]
    fn every_command_is_read_from_its_json_form() {
        let cases = [
            (
                json!({"type": "build_room", "def": "test:generator", "floor": 2, "column": 4}),
                Command::BuildRoom {
                    def: id("test:generator"),
                    floor: 2,
                    column: 4,
                },
            ),
            (
                json!({"type": "build_elevator", "floor": 1, "column": 3}),
                Command::BuildElevator {
                    floor: 1,
                    column: 3,
                },
            ),
            (
                json!({"type": "upgrade_room", "room": 9}),
                Command::UpgradeRoom { room: RoomId(9) },
            ),
            (
                json!({"type": "destroy_room", "room": 9}),
                Command::DestroyRoom { room: RoomId(9) },
            ),
            (
                json!({"type": "assign_resident", "resident": 3, "room": 9}),
                Command::AssignResident {
                    resident: ResidentId(3),
                    room: Some(RoomId(9)),
                },
            ),
            (
                json!({"type": "assign_resident", "resident": 3, "room": null}),
                Command::AssignResident {
                    resident: ResidentId(3),
                    room: None,
                },
            ),
            // An absent `room` is read as `null` (back to the entrance).
            (
                json!({"type": "assign_resident", "resident": 3}),
                Command::AssignResident {
                    resident: ResidentId(3),
                    room: None,
                },
            ),
            (
                json!({"type": "swap_resident", "resident": 3, "room": 9}),
                Command::SwapResident {
                    resident: ResidentId(3),
                    room: RoomId(9),
                },
            ),
            (
                json!({"type": "collect", "room": 9}),
                Command::Collect { room: RoomId(9) },
            ),
            (
                json!({"type": "rush", "room": 9}),
                Command::Rush { room: RoomId(9) },
            ),
            (
                json!({"type": "test_adjust_stock", "resource": "test:food", "amount": -2000}),
                Command::TestAdjustStock {
                    resource: id("test:food"),
                    amount: Milli::from_millis(-2_000),
                },
            ),
            (
                json!({"type": "test_start_incident", "room": 9, "incident": "test:fire"}),
                Command::TestStartIncident {
                    room: RoomId(9),
                    incident: id("test:fire"),
                },
            ),
        ];
        for (value, expected) in cases
            .into_iter()
            .chain(life_command_cases())
            .chain(equipment_command_cases())
            .chain(outside_command_cases())
            .chain(phase_five_command_cases())
        {
            assert_eq!(value["type"], json!(command_type(&expected)));
            assert_eq!(
                command_from_json(value.clone()).unwrap(),
                expected,
                "{value}"
            );
        }
    }

    #[test]
    fn commands_with_a_wrong_field_are_malformed() {
        for value in [
            json!({"type": "build_room", "def": "generator", "floor": 2, "column": 4}),
            json!({"type": "build_room", "def": "test:generator", "floor": 256, "column": 4}),
            json!({"type": "build_elevator", "floor": -1, "column": 3}),
            json!({"type": "upgrade_room", "room": "9"}),
            json!({"type": "destroy_room"}),
            json!({"type": "assign_resident", "resident": -3, "room": 9}),
            json!({"type": "collect", "room": 9.5}),
            json!({"type": "rush", "room": 9, "now": true}),
        ] {
            assert_eq!(
                command_from_json(value.clone()).unwrap_err().code(),
                "malformed_command",
                "{value}"
            );
        }
    }

    /// Room, resident and production events with their expected JSON form.
    fn room_event_cases() -> Vec<(SimEvent, Value)> {
        vec![
            (
                SimEvent::RoomBuilt { room: RoomId(9) },
                json!({"type": "room_built", "room": 9}),
            ),
            (
                SimEvent::RoomMerged {
                    room: RoomId(9),
                    absorbed: RoomId(10),
                },
                json!({"type": "room_merged", "room": 9, "absorbed": 10}),
            ),
            (
                SimEvent::RoomUpgraded {
                    room: RoomId(9),
                    level: 2,
                },
                json!({"type": "room_upgraded", "room": 9, "level": 2}),
            ),
            (
                SimEvent::RoomDestroyed {
                    room: RoomId(9),
                    refund: Milli::from_units(50),
                },
                json!({"type": "room_destroyed", "room": 9, "refund": 50_000}),
            ),
            (
                SimEvent::ResidentAssigned {
                    resident: ResidentId(3),
                    room: Some(RoomId(9)),
                },
                json!({"type": "resident_assigned", "resident": 3, "room": 9}),
            ),
            (
                SimEvent::ResidentAssigned {
                    resident: ResidentId(3),
                    room: None,
                },
                json!({"type": "resident_assigned", "resident": 3, "room": null}),
            ),
            (
                SimEvent::ResidentsSwapped {
                    resident: ResidentId(5),
                    room: RoomId(9),
                    evicted: ResidentId(4),
                    evicted_to: None,
                },
                json!({"type": "residents_swapped", "resident": 5, "room": 9, "evicted": 4,
                       "evicted_to": null}),
            ),
            (
                SimEvent::ElevatorBuilt {
                    elevator: ElevatorId(10),
                },
                json!({"type": "elevator_built", "elevator": 10}),
            ),
            (
                SimEvent::RoomReady { room: RoomId(9) },
                json!({"type": "room_ready", "room": 9}),
            ),
            (
                SimEvent::ProductionCollected {
                    room: RoomId(9),
                    resource: id("test:power"),
                    amount: Milli::from_units(10),
                    bonus: Milli::from_units(5),
                },
                json!({"type": "production_collected", "room": 9, "resource": "test:power",
                       "amount": 10_000, "bonus": 5_000}),
            ),
            (
                SimEvent::StorageFull {
                    resource: id("test:food"),
                },
                json!({"type": "storage_full", "resource": "test:food"}),
            ),
            (
                SimEvent::RushSucceeded {
                    room: RoomId(9),
                    cells: Milli::from_units(20),
                },
                json!({"type": "rush_succeeded", "room": 9, "cells": 20_000}),
            ),
        ]
    }

    /// Events of the life of the residents (phase 2) with their expected JSON form.
    fn life_event_cases() -> Vec<(SimEvent, Value)> {
        vec![
            (
                SimEvent::CoupleFormed {
                    room: RoomId(9),
                    female: ResidentId(3),
                    male: ResidentId(4),
                },
                json!({"type": "couple_formed", "room": 9, "female": 3, "male": 4}),
            ),
            (
                SimEvent::PregnancyStarted {
                    resident: ResidentId(3),
                    father: ResidentId(4),
                },
                json!({"type": "pregnancy_started", "resident": 3, "father": 4}),
            ),
            (
                SimEvent::ResidentGrewUp {
                    resident: ResidentId(3),
                },
                json!({"type": "resident_grew_up", "resident": 3}),
            ),
            (
                SimEvent::ResidentArrived {
                    resident: ResidentId(3),
                    source: ArrivalSource::Birth,
                },
                json!({"type": "resident_arrived", "resident": 3, "source": "birth"}),
            ),
            (
                SimEvent::AptitudeTrained {
                    resident: ResidentId(3),
                    aptitude: id("test:vigor"),
                    value: 4,
                },
                json!({"type": "aptitude_trained", "resident": 3, "aptitude": "test:vigor",
                       "value": 4}),
            ),
            (
                SimEvent::ResidentLeveledUp {
                    resident: ResidentId(3),
                    level: 2,
                },
                json!({"type": "resident_leveled_up", "resident": 3, "level": 2}),
            ),
            (
                SimEvent::MedkitUsed {
                    resident: ResidentId(3),
                    healed: Milli::from_units(40),
                },
                json!({"type": "medkit_used", "resident": 3, "healed": 40_000}),
            ),
            (
                SimEvent::AntiradUsed {
                    resident: ResidentId(3),
                    removed: Milli::from_units(35),
                },
                json!({"type": "antirad_used", "resident": 3, "removed": 35_000}),
            ),
            (
                SimEvent::ResidentRevived {
                    resident: ResidentId(3),
                    cost: Milli::from_units(150),
                },
                json!({"type": "resident_revived", "resident": 3, "cost": 150_000}),
            ),
            (
                SimEvent::FallenDismissed {
                    resident: ResidentId(3),
                },
                json!({"type": "fallen_dismissed", "resident": 3}),
            ),
            (
                SimEvent::ResidentEvicted {
                    resident: ResidentId(3),
                },
                json!({"type": "resident_evicted", "resident": 3}),
            ),
            (
                SimEvent::ResidentRenamed {
                    resident: ResidentId(3),
                },
                json!({"type": "resident_renamed", "resident": 3}),
            ),
            (SimEvent::ShelterRenamed, json!({"type": "shelter_renamed"})),
            (
                SimEvent::AppearanceChanged {
                    resident: ResidentId(3),
                    cells: Milli::from_units(40),
                },
                json!({"type": "appearance_changed", "resident": 3, "cells": 40000}),
            ),
        ]
    }

    /// Incident, raid and other events with their expected JSON form.
    fn other_event_cases() -> Vec<(SimEvent, Value)> {
        let fire = id("test:fire");
        vec![
            (
                SimEvent::RushFailed {
                    room: RoomId(9),
                    incident: fire.clone(),
                },
                json!({"type": "rush_failed", "room": 9, "incident": "test:fire"}),
            ),
            (
                SimEvent::IncidentStarted {
                    room: RoomId(9),
                    incident: fire.clone(),
                },
                json!({"type": "incident_started", "room": 9, "incident": "test:fire"}),
            ),
            (
                SimEvent::IncidentSpread {
                    room: RoomId(10),
                    from: RoomId(9),
                    incident: fire.clone(),
                },
                json!({"type": "incident_spread", "room": 10, "from": 9, "incident": "test:fire"}),
            ),
            (
                SimEvent::IncidentResolved {
                    room: RoomId(9),
                    incident: fire,
                },
                json!({"type": "incident_resolved", "room": 9, "incident": "test:fire"}),
            ),
            (
                SimEvent::DoorDestroyed { room: RoomId(1) },
                json!({"type": "door_destroyed", "room": 1}),
            ),
            (
                SimEvent::RaidersMoved {
                    room: RoomId(9),
                    from: RoomId(1),
                    incident: id("test:raiders"),
                },
                json!({"type": "raiders_moved", "room": 9, "from": 1, "incident": "test:raiders"}),
            ),
            (
                SimEvent::CurrencyStolen {
                    room: RoomId(9),
                    amount: Milli::from_units(2),
                },
                json!({"type": "currency_stolen", "room": 9, "amount": 2_000}),
            ),
            (
                SimEvent::ResourceStolen {
                    room: RoomId(9),
                    resource: id("test:food"),
                    amount: Milli::from_units(1),
                },
                json!({"type": "resource_stolen", "room": 9, "resource": "test:food", "amount": 1_000}),
            ),
            (
                SimEvent::RoomUnlocked {
                    def: id("test:storage"),
                },
                json!({"type": "room_unlocked", "def": "test:storage"}),
            ),
            (
                SimEvent::ResidentDied {
                    resident: ResidentId(3),
                },
                json!({"type": "resident_died", "resident": 3}),
            ),
            (
                SimEvent::RoomDisabled { room: RoomId(9) },
                json!({"type": "room_disabled", "room": 9}),
            ),
            (
                SimEvent::RoomEnabled { room: RoomId(9) },
                json!({"type": "room_enabled", "room": 9}),
            ),
            (
                SimEvent::TestStockAdjusted {
                    resource: id("test:food"),
                    amount: Milli::from_units(5),
                },
                json!({"type": "test_stock_adjusted", "resource": "test:food", "amount": 5_000}),
            ),
        ]
    }

    /// Events of the equipment (phase 3) with their JSON form.
    fn equipment_event_cases() -> Vec<(SimEvent, Value)> {
        vec![
            (
                SimEvent::RoomThemeChanged {
                    room: RoomId(9),
                    theme: Some(id("test:calm")),
                },
                json!({"type": "room_theme_changed", "room": 9, "theme": "test:calm"}),
            ),
            (
                SimEvent::PlanDuplicated {
                    recipe: id("test:blade"),
                    scrap: Milli::from_units(15),
                },
                json!({"type": "plan_duplicated", "recipe": "test:blade", "scrap": 15_000}),
            ),
            (
                SimEvent::PlanLearned {
                    recipe: id("test:blade"),
                },
                json!({"type": "plan_learned", "recipe": "test:blade"}),
            ),
            (
                SimEvent::CraftCancelled {
                    room: RoomId(9),
                    recipe: id("test:blade"),
                },
                json!({"type": "craft_cancelled", "room": 9, "recipe": "test:blade"}),
            ),
            (
                SimEvent::CraftCollected {
                    room: RoomId(9),
                    recipe: id("test:calm"),
                    item: None,
                },
                json!({"type": "craft_collected", "room": 9, "recipe": "test:calm", "item": null}),
            ),
            (
                SimEvent::CraftReady { room: RoomId(9) },
                json!({"type": "craft_ready", "room": 9}),
            ),
            (
                SimEvent::CraftStarted {
                    room: RoomId(9),
                    recipe: id("test:blade"),
                },
                json!({"type": "craft_started", "room": 9, "recipe": "test:blade"}),
            ),
            (
                SimEvent::ItemUnequipped {
                    resident: ResidentId(3),
                    item: ItemId(7),
                },
                json!({"type": "item_unequipped", "resident": 3, "item": 7}),
            ),
            (
                SimEvent::ItemEquipped {
                    resident: ResidentId(3),
                    item: ItemId(7),
                    replaced: None,
                },
                json!({"type": "item_equipped", "resident": 3, "item": 7, "replaced": null}),
            ),
            (
                SimEvent::ItemScrapped {
                    def: id("test:blade"),
                    scrap: Milli::from_units(14),
                    reason: ScrapReason::InventoryFull,
                },
                json!({"type": "item_scrapped", "def": "test:blade", "scrap": 14_000,
                       "reason": "inventory_full"}),
            ),
            (
                SimEvent::ItemSold {
                    def: id("test:blade"),
                    cells: Milli::from_units(30),
                },
                json!({"type": "item_sold", "def": "test:blade", "cells": 30_000}),
            ),
            (
                SimEvent::ItemReceived {
                    item: ItemId(7),
                    def: id("test:blade"),
                    source: ItemSource::Craft,
                },
                json!({"type": "item_received", "item": 7, "def": "test:blade", "source": "craft"}),
            ),
        ]
    }

    /// The events of the objectives, the visitor and the seasons (phase 5).
    fn daily_life_event_cases() -> Vec<(SimEvent, Value)> {
        vec![
            (
                SimEvent::AchievementUnlocked {
                    achievement: id("test:builder"),
                },
                json!({"type": "achievement_unlocked", "achievement": "test:builder"}),
            ),
            (
                SimEvent::VisitorAppeared { room: RoomId(9) },
                json!({"type": "visitor_appeared", "room": 9}),
            ),
            (
                SimEvent::VisitorCaught {
                    cells: Milli::from_millis(60_000),
                    supply: Some(id("test:box")),
                },
                json!({"type": "visitor_caught", "cells": 60_000, "crate": "test:box"}),
            ),
            (SimEvent::VisitorLeft, json!({"type": "visitor_left"})),
            (
                SimEvent::SeasonStarted {
                    season: id("test:winter"),
                },
                json!({"type": "season_started", "season": "test:winter"}),
            ),
            (
                SimEvent::SeasonEnded {
                    season: id("test:winter"),
                },
                json!({"type": "season_ended", "season": "test:winter"}),
            ),
            (
                SimEvent::ObjectiveCompleted { slot: 1 },
                json!({"type": "objective_completed", "slot": 1}),
            ),
            (
                SimEvent::ObjectiveClaimed {
                    slot: 1,
                    objective: id("test:gather"),
                },
                json!({"type": "objective_claimed", "slot": 1,
                    "objective": "test:gather"}),
            ),
            (
                SimEvent::ExplorationRoundPlayed {
                    resident: ResidentId(3),
                    victory: true,
                },
                json!({"type": "exploration_round_played", "resident": 3, "victory": true}),
            ),
        ]
    }

    fn phase_five_event_cases() -> Vec<(SimEvent, Value)> {
        vec![
            (
                SimEvent::RobotPlaced {
                    robot: RobotId(7),
                    floor: None,
                },
                json!({"type": "robot_placed", "robot": 7, "floor": null}),
            ),
            (
                SimEvent::RobotRepaired { robot: RobotId(7) },
                json!({"type": "robot_repaired", "robot": 7}),
            ),
            (
                SimEvent::CrateReceived {
                    supply: id("test:box"),
                    count: 2,
                    source: CrateSource::Quest,
                },
                json!({"type": "crate_received", "crate": "test:box", "count": 2,
                    "source": "quest"}),
            ),
            (
                SimEvent::CrateOpened {
                    supply: id("test:box"),
                    cards: vec![vec![Loot::Item {
                        item: id("test:wire"),
                    }]],
                },
                json!({"type": "crate_opened", "crate": "test:box",
                    "cards": [[{"type": "item", "item": "test:wire"}]]}),
            ),
            (
                SimEvent::RobotSent { robot: RobotId(7) },
                json!({"type": "robot_sent", "robot": 7}),
            ),
            (
                SimEvent::RobotRecalled {
                    robot: RobotId(7),
                    arrives_at: Ms::from_millis(100),
                },
                json!({"type": "robot_recalled", "robot": 7, "arrives_at": 100}),
            ),
            (
                SimEvent::RobotReturned {
                    robot: RobotId(7),
                    cells: Milli::from_millis(5_000),
                },
                json!({"type": "robot_returned", "robot": 7, "cells": 5000}),
            ),
            (
                SimEvent::RobotBroken { robot: RobotId(7) },
                json!({"type": "robot_broken", "robot": 7}),
            ),
        ]
    }

    /// The events of the outside (phase 4).
    fn outside_event_cases() -> Vec<(SimEvent, Value)> {
        vec![
            (
                SimEvent::ExplorationStarted {
                    resident: ResidentId(3),
                },
                json!({"type": "exploration_started", "resident": 3}),
            ),
            (
                SimEvent::CombatEnded {
                    team: TeamId(9),
                    victory: true,
                    enemies: 2,
                },
                json!({"type": "combat_ended", "team": 9, "victory": true, "enemies": 2}),
            ),
            (
                SimEvent::CriticalReady {
                    team: TeamId(9),
                    resident: ResidentId(3),
                },
                json!({"type": "critical_ready", "team": 9, "resident": 3}),
            ),
            (
                SimEvent::CriticalArmed {
                    team: TeamId(9),
                    resident: ResidentId(3),
                    multiplier: Bp::from_bp(22_500),
                    perfect: false,
                },
                json!({"type": "critical_armed", "team": 9, "resident": 3,
                       "multiplier": 22500, "perfect": false}),
            ),
            (
                SimEvent::AcceleratorUsed { cost: 2 },
                json!({"type": "accelerator_used", "cost": 2}),
            ),
            (
                SimEvent::QuestStarted {
                    team: TeamId(9),
                    quest: id("test:errand"),
                },
                json!({"type": "quest_started", "team": 9, "quest": "test:errand"}),
            ),
            (
                SimEvent::QuestRoomReached {
                    team: TeamId(9),
                    room: 1,
                },
                json!({"type": "quest_room_reached", "team": 9, "room": 1}),
            ),
            (
                SimEvent::QuestDialogueResolved {
                    team: TeamId(9),
                    option: 1,
                    success: true,
                },
                json!({"type": "quest_dialogue_resolved", "team": 9, "option": 1,
                       "success": true}),
            ),
            (
                SimEvent::QuestCompleted {
                    team: TeamId(9),
                    quest: id("test:errand"),
                },
                json!({"type": "quest_completed", "team": 9, "quest": "test:errand"}),
            ),
            (
                SimEvent::QuestAbandoned {
                    team: TeamId(9),
                    quest: id("test:errand"),
                },
                json!({"type": "quest_abandoned", "team": 9, "quest": "test:errand"}),
            ),
            (
                SimEvent::QuestFailed {
                    team: TeamId(9),
                    quest: id("test:errand"),
                },
                json!({"type": "quest_failed", "team": 9, "quest": "test:errand"}),
            ),
            (
                SimEvent::ExplorerRecalled {
                    resident: ResidentId(3),
                    arrives_at: Ms::from_millis(1_500),
                },
                json!({"type": "explorer_recalled", "resident": 3, "arrives_at": 1500}),
            ),
            (
                SimEvent::ExplorerReturned {
                    resident: ResidentId(3),
                },
                json!({"type": "explorer_returned", "resident": 3}),
            ),
            (
                SimEvent::ExplorerFell {
                    resident: ResidentId(3),
                },
                json!({"type": "explorer_fell", "resident": 3}),
            ),
        ]
    }

    /// Every event with its expected JSON form; a new variant does not compile until it is
    /// added to [`event_type`], and the test fails until it has a case.
    #[test]
    fn every_event_keeps_its_serde_form() {
        let mut cases = room_event_cases();
        cases.extend(other_event_cases());
        cases.extend(life_event_cases());
        cases.extend(equipment_event_cases());
        cases.extend(outside_event_cases());
        cases.extend(phase_five_event_cases());
        cases.extend(daily_life_event_cases());
        let mut seen = std::collections::BTreeSet::new();
        for (event, expected) in &cases {
            seen.insert(event_type(event));
            assert_eq!(&event_to_json(event).unwrap(), expected);
            assert_eq!(expected["type"], json!(event_type(event)));
        }
        assert_eq!(seen.len(), EVENT_TYPES, "an event variant has no case");
    }

    /// Number of variants of `SimEvent` (with `test-support`).
    const EVENT_TYPES: usize = 81;

    const fn event_type(event: &SimEvent) -> &'static str {
        match *event {
            SimEvent::RoomBuilt { .. } => "room_built",
            SimEvent::RoomMerged { .. } => "room_merged",
            SimEvent::RoomUpgraded { .. } => "room_upgraded",
            SimEvent::RoomDestroyed { .. } => "room_destroyed",
            SimEvent::ResidentAssigned { .. } => "resident_assigned",
            SimEvent::ElevatorBuilt { .. } => "elevator_built",
            SimEvent::ResidentsSwapped { .. } => "residents_swapped",
            SimEvent::RoomReady { .. } => "room_ready",
            SimEvent::ProductionCollected { .. } => "production_collected",
            SimEvent::StorageFull { .. } => "storage_full",
            SimEvent::RushSucceeded { .. } => "rush_succeeded",
            SimEvent::RushFailed { .. } => "rush_failed",
            SimEvent::IncidentStarted { .. } => "incident_started",
            SimEvent::IncidentSpread { .. } => "incident_spread",
            SimEvent::IncidentResolved { .. } => "incident_resolved",
            SimEvent::DoorDestroyed { .. } => "door_destroyed",
            SimEvent::RaidersMoved { .. } => "raiders_moved",
            SimEvent::CurrencyStolen { .. } => "currency_stolen",
            SimEvent::ResourceStolen { .. } => "resource_stolen",
            SimEvent::RoomUnlocked { .. } => "room_unlocked",
            SimEvent::ResidentArrived { .. } => "resident_arrived",
            SimEvent::AptitudeTrained { .. } => "aptitude_trained",
            SimEvent::CoupleFormed { .. } => "couple_formed",
            SimEvent::PregnancyStarted { .. } => "pregnancy_started",
            SimEvent::ResidentGrewUp { .. } => "resident_grew_up",
            SimEvent::ResidentLeveledUp { .. } => "resident_leveled_up",
            SimEvent::MedkitUsed { .. } => "medkit_used",
            SimEvent::AntiradUsed { .. } => "antirad_used",
            SimEvent::ResidentRevived { .. } => "resident_revived",
            SimEvent::RobotPlaced { .. } => "robot_placed",
            SimEvent::RobotRepaired { .. } => "robot_repaired",
            SimEvent::RobotBroken { .. } => "robot_broken",
            SimEvent::CrateReceived { .. } => "crate_received",
            SimEvent::CrateOpened { .. } => "crate_opened",
            SimEvent::ObjectiveCompleted { .. } => "objective_completed",
            SimEvent::VisitorAppeared { .. } => "visitor_appeared",
            SimEvent::VisitorCaught { .. } => "visitor_caught",
            SimEvent::VisitorLeft => "visitor_left",
            SimEvent::SeasonStarted { .. } => "season_started",
            SimEvent::SeasonEnded { .. } => "season_ended",
            SimEvent::ObjectiveClaimed { .. } => "objective_claimed",
            SimEvent::AchievementUnlocked { .. } => "achievement_unlocked",
            SimEvent::ExplorationRoundPlayed { .. } => "exploration_round_played",
            SimEvent::RobotSent { .. } => "robot_sent",
            SimEvent::RobotRecalled { .. } => "robot_recalled",
            SimEvent::RobotReturned { .. } => "robot_returned",
            SimEvent::ExplorationStarted { .. } => "exploration_started",
            SimEvent::ExplorerFell { .. } => "explorer_fell",
            SimEvent::ExplorerRecalled { .. } => "explorer_recalled",
            SimEvent::ExplorerReturned { .. } => "explorer_returned",
            SimEvent::QuestStarted { .. } => "quest_started",
            SimEvent::AcceleratorUsed { .. } => "accelerator_used",
            SimEvent::CombatEnded { .. } => "combat_ended",
            SimEvent::CriticalReady { .. } => "critical_ready",
            SimEvent::CriticalArmed { .. } => "critical_armed",
            SimEvent::QuestRoomReached { .. } => "quest_room_reached",
            SimEvent::QuestDialogueResolved { .. } => "quest_dialogue_resolved",
            SimEvent::QuestCompleted { .. } => "quest_completed",
            SimEvent::QuestAbandoned { .. } => "quest_abandoned",
            SimEvent::QuestFailed { .. } => "quest_failed",
            SimEvent::FallenDismissed { .. } => "fallen_dismissed",
            SimEvent::ResidentEvicted { .. } => "resident_evicted",
            SimEvent::ResidentRenamed { .. } => "resident_renamed",
            SimEvent::ShelterRenamed => "shelter_renamed",
            SimEvent::AppearanceChanged { .. } => "appearance_changed",
            SimEvent::ResidentDied { .. } => "resident_died",
            SimEvent::RoomDisabled { .. } => "room_disabled",
            SimEvent::RoomEnabled { .. } => "room_enabled",
            SimEvent::ItemReceived { .. } => "item_received",
            SimEvent::ItemScrapped { .. } => "item_scrapped",
            SimEvent::ItemSold { .. } => "item_sold",
            SimEvent::ItemEquipped { .. } => "item_equipped",
            SimEvent::ItemUnequipped { .. } => "item_unequipped",
            SimEvent::CraftStarted { .. } => "craft_started",
            SimEvent::CraftReady { .. } => "craft_ready",
            SimEvent::CraftCollected { .. } => "craft_collected",
            SimEvent::CraftCancelled { .. } => "craft_cancelled",
            SimEvent::PlanLearned { .. } => "plan_learned",
            SimEvent::PlanDuplicated { .. } => "plan_duplicated",
            SimEvent::RoomThemeChanged { .. } => "room_theme_changed",
            SimEvent::TestStockAdjusted { .. } => "test_stock_adjusted",
        }
    }

    /// Code of every refusal of a command; a new variant does not compile until it is added
    /// here and to [`every_command_error`].
    #[expect(clippy::too_many_lines, reason = "one arm per variant")]
    const fn error_code(error: &CommandError) -> &'static str {
        match *error {
            CommandError::TutorialOver => "tutorial_over",
            CommandError::ShelterFull => "shelter_full",
            CommandError::UnknownRoomType { .. } => "unknown_room_type",
            CommandError::NotBuildable { .. } => "not_buildable",
            CommandError::RoomLocked { .. } => "room_locked",
            CommandError::RoomLimitReached { .. } => "room_limit_reached",
            CommandError::OutOfGrid { .. } => "out_of_grid",
            CommandError::CellOccupied { .. } => "cell_occupied",
            CommandError::NotAdjacent { .. } => "not_adjacent",
            CommandError::NotEnoughCurrency { .. } => "not_enough_currency",
            CommandError::UnknownRoom { .. } => "unknown_room",
            CommandError::UnknownResident { .. } => "unknown_resident",
            CommandError::ResidentIsChild { .. } => "resident_is_child",
            CommandError::RoomFull { .. } => "room_full",
            CommandError::SameRoom { .. } => "same_room",
            CommandError::RoomNotFull { .. } => "room_not_full",
            CommandError::NotUpgradable { .. } => "not_upgradable",
            CommandError::MaxLevel { .. } => "max_level",
            CommandError::NotDestructible { .. } => "not_destructible",
            CommandError::RoomNotEmpty { .. } => "room_not_empty",
            CommandError::WouldDisconnect { .. } => "would_disconnect",
            CommandError::NotReady { .. } => "not_ready",
            CommandError::NotCollectable { .. } => "not_collectable",
            CommandError::NotInjured { .. } => "not_injured",
            CommandError::NotIrradiated { .. } => "not_irradiated",
            CommandError::NotEnoughResource { .. } => "not_enough_resource",
            CommandError::HealingUnavailable | CommandError::UnknownResource { .. } => {
                "unknown_resource"
            }
            CommandError::NotFallen { .. } => "not_fallen",
            CommandError::PopulationFull => "population_full",
            CommandError::PopulationLimit => "population_limit",
            CommandError::CannotEvict { .. } => "cannot_evict",
            CommandError::InvalidName => "invalid_name",
            CommandError::InvalidShelterName => "invalid_shelter_name",
            CommandError::NoSalon => "no_salon",
            CommandError::InvalidAppearance => "invalid_appearance",
            CommandError::AppearanceUnchanged => "appearance_unchanged",
            CommandError::NotRushable { .. } => "not_rushable",
            CommandError::NotProducing { .. } => "not_producing",
            CommandError::IncidentInProgress { .. } => "incident_in_progress",
            CommandError::NotEquippable { .. } => "not_equippable",
            CommandError::ItemInUse { .. } => "item_in_use",
            CommandError::ItemNotSellable { .. } => "item_not_sellable",
            CommandError::SlotEmpty { .. } => "slot_empty",
            CommandError::NotAWorkshop { .. } => "not_a_workshop",
            CommandError::UnknownRecipe { .. } => "unknown_recipe",
            CommandError::RecipeNotAllowed { .. } => "recipe_not_allowed",
            CommandError::RarityTooHigh { .. } => "rarity_too_high",
            CommandError::PlanUnknown { .. } => "plan_unknown",
            CommandError::CraftInProgress { .. } => "craft_in_progress",
            CommandError::MissingIngredients { .. } => "missing_ingredients",
            CommandError::NoCraft { .. } => "no_craft",
            CommandError::InventoryFull => "inventory_full",
            CommandError::UnknownTheme { .. } => "unknown_theme",
            CommandError::ThemeNotOwned { .. } => "theme_not_owned",
            CommandError::ThemeNotApplicable { .. } => "theme_not_applicable",
            CommandError::UnknownItem { .. } | CommandError::UnknownItemType { .. } => {
                "unknown_item"
            }
            CommandError::UnknownRobot { .. } | CommandError::UnknownRobotType { .. } => {
                "unknown_robot"
            }
            CommandError::RobotBroken { .. } => "robot_broken",
            CommandError::RobotAway { .. } => "robot_away",
            CommandError::FloorTaken { .. } => "floor_taken",
            CommandError::UnknownCrate { .. } => "unknown_crate",
            CommandError::NoCrate { .. } => "no_crate",
            CommandError::UnknownSlot { .. } => "unknown_slot",
            CommandError::NoVisitor => "no_visitor",
            CommandError::InvalidDate => "invalid_date",
            CommandError::WrongRoom { .. } => "wrong_room",
            CommandError::ReviveDisabled => "revive_disabled",
            CommandError::AcceleratorDisabled => "accelerator_disabled",
            CommandError::ObjectiveNotComplete { .. } => "objective_not_complete",
            CommandError::RerollNotReady { .. } => "reroll_not_ready",
            CommandError::NotBroken { .. } => "not_broken",
            CommandError::UnknownIncident { .. } => "unknown_incident",
            CommandError::UnknownLootTable { .. } => "unknown_loot_table",
            CommandError::ResidentPregnant { .. } => "resident_pregnant",
            CommandError::ResidentAway { .. } => "resident_away",
            CommandError::ExplorationDisabled => "exploration_disabled",
            CommandError::UnknownQuest { .. } => "unknown_quest",
            CommandError::NoQuestOffice => "no_quest_office",
            CommandError::QuestUnavailable { .. } => "quest_unavailable",
            CommandError::QuestSlotsFull { .. } => "quest_slots_full",
            CommandError::InvalidTeam { .. } => "invalid_team",
            CommandError::UnknownTeam { .. } => "unknown_team",
            CommandError::NoDialogue { .. } => "no_dialogue",
            CommandError::UnknownOption { .. } => "unknown_option",
            CommandError::QuestReturning { .. } => "quest_returning",
            CommandError::NotInTeam { .. } => "not_in_team",
            CommandError::NoMedkitLeft => "no_medkit_left",
            CommandError::UnknownTarget => "unknown_target",
            CommandError::NothingToAccelerate => "nothing_to_accelerate",
            CommandError::NotInCombat { .. } => "not_in_combat",
            CommandError::UnknownEnemy { .. } => "unknown_enemy",
            CommandError::CriticalNotReady { .. } => "critical_not_ready",
            CommandError::NotExploring { .. } | CommandError::RobotNotExploring { .. } => {
                "not_exploring"
            }
            CommandError::AlreadyReturning { .. } | CommandError::RobotAlreadyReturning { .. } => {
                "already_returning"
            }
            CommandError::NoReport { .. } => "no_report",
            CommandError::ExplorationLimit { .. } => "exploration_limit",
            CommandError::CarryLimit { .. } => "carry_limit",
        }
    }

    /// One value of every variant of `CommandError` (with `test-support`).
    fn every_command_error() -> Vec<CommandError> {
        let (def, room, resident) = (id("test:generator"), RoomId(9), ResidentId(3));
        let (column, floor, amount) = (1, 2, Milli::from_units(1));
        vec![
            CommandError::TutorialOver,
            CommandError::ShelterFull,
            CommandError::UnknownRoomType { def: def.clone() },
            CommandError::NotBuildable { def: def.clone() },
            CommandError::RoomLocked {
                def: def.clone(),
                unlock_population: 10,
            },
            CommandError::OutOfGrid { column, floor },
            CommandError::CellOccupied { column, floor },
            CommandError::NotAdjacent { column, floor },
            CommandError::UnknownRoom { room },
            CommandError::NotCollectable { room },
            CommandError::NotUpgradable { room },
            CommandError::MaxLevel { room },
            CommandError::NotDestructible { room },
            CommandError::RoomNotEmpty { room },
            CommandError::WouldDisconnect { room },
            CommandError::UnknownResident { resident },
            CommandError::ResidentIsChild { resident },
            CommandError::RoomFull { room },
            CommandError::SameRoom { room },
            CommandError::RoomNotFull { room },
            CommandError::NotReady { room },
            CommandError::NotRushable { room },
            CommandError::NotProducing { room },
            CommandError::IncidentInProgress { room },
            CommandError::NotEnoughCurrency {
                needed: amount,
                available: Milli::ZERO,
            },
            CommandError::NotInjured { resident },
            CommandError::NotIrradiated { resident },
            CommandError::NotEnoughResource {
                resource: def.clone(),
                needed: amount,
                available: Milli::ZERO,
            },
            CommandError::HealingUnavailable,
            CommandError::NotFallen { resident },
            CommandError::PopulationFull,
            CommandError::PopulationLimit,
            CommandError::CannotEvict { resident },
            CommandError::InvalidName,
            CommandError::InvalidShelterName,
            CommandError::NoSalon,
            CommandError::InvalidAppearance,
            CommandError::AppearanceUnchanged,
            CommandError::UnknownResource {
                resource: def.clone(),
            },
            CommandError::UnknownIncident {
                incident: def.clone(),
            },
            CommandError::UnknownLootTable { table: def },
            CommandError::ResidentPregnant { resident },
            CommandError::ResidentAway { resident },
            CommandError::ExplorationDisabled,
            CommandError::NotExploring { resident },
            CommandError::AlreadyReturning { resident },
            CommandError::NoReport { resident },
        ]
        .into_iter()
        .chain(quest_command_errors())
        .collect()
    }

    /// One value of every refusal of the quests (phase 4).
    fn quest_command_errors() -> Vec<CommandError> {
        let (quest, team, resident) = (id("test:errand"), TeamId(9), ResidentId(3));
        vec![
            CommandError::UnknownQuest {
                quest: quest.clone(),
            },
            CommandError::NoQuestOffice,
            CommandError::QuestUnavailable { quest },
            CommandError::QuestSlotsFull { max: 1 },
            CommandError::InvalidTeam { max: 3 },
            CommandError::UnknownTeam { team },
            CommandError::NoDialogue { team },
            CommandError::UnknownOption { option: 2 },
            CommandError::QuestReturning { team },
            CommandError::NotInTeam { resident },
            CommandError::NoMedkitLeft,
            CommandError::UnknownTarget,
            CommandError::AcceleratorDisabled,
            CommandError::NothingToAccelerate,
            CommandError::NotInCombat { team },
            CommandError::UnknownEnemy { enemy: 2 },
            CommandError::CriticalNotReady { resident },
            CommandError::RoomLimitReached {
                def: id("test:office"),
                max: 1,
            },
            CommandError::ExplorationLimit { max: 20 },
            CommandError::CarryLimit { max: 15 },
        ]
        .into_iter()
        .chain(equipment_command_errors())
        .collect()
    }

    /// One value of every refusal of the equipment (phase 3).
    fn equipment_command_errors() -> Vec<CommandError> {
        let (recipe, room, resident) = (id("test:blade"), RoomId(9), ResidentId(3));
        let (theme, item) = (id("test:calm"), ItemId(7));
        vec![
            CommandError::UnknownItem { item },
            CommandError::NotEquippable { item },
            CommandError::ItemInUse { item },
            CommandError::ItemNotSellable { item },
            CommandError::SlotEmpty {
                resident,
                slot: EquipSlot::Weapon,
            },
            CommandError::NotAWorkshop { room },
            CommandError::UnknownRecipe {
                recipe: recipe.clone(),
            },
            CommandError::RecipeNotAllowed {
                room,
                recipe: recipe.clone(),
            },
            CommandError::RarityTooHigh {
                room,
                recipe: recipe.clone(),
            },
            CommandError::PlanUnknown {
                recipe: recipe.clone(),
            },
            CommandError::CraftInProgress { room },
            CommandError::MissingIngredients {
                item: recipe.clone(),
                needed: 2,
                available: 0,
            },
            CommandError::NoCraft { room },
            CommandError::InventoryFull,
            CommandError::UnknownTheme {
                theme: theme.clone(),
            },
            CommandError::ThemeNotOwned {
                theme: theme.clone(),
            },
            CommandError::ThemeNotApplicable { room, theme },
            CommandError::UnknownItemType { item: recipe },
            CommandError::UnknownRobot { robot: RobotId(7) },
            CommandError::RobotBroken { robot: RobotId(7) },
            CommandError::RobotAway { robot: RobotId(7) },
            CommandError::FloorTaken { floor: 2 },
            CommandError::NotBroken { robot: RobotId(7) },
            CommandError::UnknownSlot { slot: 1 },
            CommandError::NoVisitor,
            CommandError::InvalidDate,
            CommandError::WrongRoom { room: RoomId(9) },
            CommandError::ReviveDisabled,
            CommandError::ObjectiveNotComplete { slot: 1 },
            CommandError::RerollNotReady {
                ready_at: Ms::from_millis(100),
            },
            CommandError::UnknownCrate {
                supply: id("test:box"),
            },
            CommandError::NoCrate {
                supply: id("test:box"),
            },
            CommandError::RobotNotExploring { robot: RobotId(7) },
            CommandError::RobotAlreadyReturning { robot: RobotId(7) },
            CommandError::UnknownRobotType {
                def: id("test:bot"),
            },
        ]
    }

    #[test]
    fn every_command_error_has_its_code_and_its_texts() {
        let table = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../godot/localization/ui.csv"),
        )
        .unwrap();
        for error in every_command_error() {
            let code = error_code(&error);
            assert_eq!(BridgeError::Command(error).code(), code);
            // These two only exist for the test commands.
            if code != "unknown_incident" && code != "unknown_loot_table" {
                let key = format!("error.{code},");
                assert!(table.lines().any(|line| line.starts_with(&key)), "{key}");
            }
        }
    }

    #[test]
    fn milli_is_shown_in_units() {
        assert!((milli_to_units(Milli::from_millis(2_500)) - 2.5).abs() < f64::EPSILON);
        assert!((milli_to_units(Milli::from_millis(-1)) + 0.001).abs() < f64::EPSILON);
        assert!(milli_to_units(Milli::ZERO).abs() < f64::EPSILON);
    }

    #[test]
    fn durations_are_whole_milliseconds() {
        assert_eq!(ms_to_godot(Ms::from_millis(1_500)), 1_500);
        assert_eq!(ms_to_godot(Ms::from_millis(u64::MAX)), i64::MAX);
        assert_eq!(ms_from_godot(250), Ok(Ms::from_millis(250)));
        assert_eq!(ms_from_godot(-1).unwrap_err().code(), "invalid_argument");
    }

    #[test]
    fn every_godot_int_is_a_seed() {
        assert_eq!(seed_from_godot(42), 42);
        assert_eq!(seed_from_godot(-1), u64::MAX);
    }

    #[test]
    fn malformed_command_gives_its_code() {
        for value in [
            json!({"type": "test_adjust_stock", "resource": "test:food"}),
            json!({"type": "test_adjust_stock", "resource": "test:food", "amount": 1.5}),
            json!({"type": "test_adjust_stock", "resource": "test:food", "amount": 1, "x": 0}),
            json!("test_adjust_stock"),
        ] {
            assert_eq!(
                command_from_json(value.clone()).unwrap_err().code(),
                "malformed_command",
                "{value}"
            );
        }
    }

    #[test]
    fn data_error_lists_file_field_and_message() {
        let error = DataError {
            file: "test/pack.json".to_owned(),
            field: "-".to_owned(),
            kind: openshelter_core::error::DataErrorKind::MissingManifest,
        };
        assert_eq!(
            data_error_to_json(&error),
            json!({"file": "test/pack.json", "field": "-", "message": "no pack.json manifest"})
        );
    }
}
