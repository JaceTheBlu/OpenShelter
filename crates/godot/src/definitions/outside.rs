//! Definitions of the outside (phase 4): enemies, locations, quests and the rules the
//! interface shows. A mechanic the packs do not have is `null` or an empty list.

use openshelter_core::data::Registry;
use openshelter_core::data::defs::{
    EnemyCount, QuestDef, QuestRoomDef, Rewards, RoomDef, RulesDef,
};
use openshelter_core::ids::ContentId;
use serde_json::{Map, Value};

use super::object;
use crate::convert::ms_to_godot;
use crate::snapshot::{amounts_to_json, optional};

/// `[{"id", "pack", "name_key", "health", "damage", "attack_interval_ms", "sprite"}]`.
pub(super) fn enemies(registry: &Registry) -> Value {
    registry
        .enemies()
        .map(|enemy| {
            object([
                ("id", Value::from(enemy.id.as_str())),
                ("pack", Value::from(enemy.id.pack())),
                ("name_key", Value::from(enemy.name_key.clone())),
                ("health", Value::from(enemy.health)),
                (
                    "damage",
                    Value::from(vec![enemy.damage_min, enemy.damage_max]),
                ),
                (
                    "attack_interval_ms",
                    Value::from(ms_to_godot(enemy.attack_interval)),
                ),
                ("sprite", Value::from(enemy.sprite.clone())),
            ])
        })
        .collect()
}

/// `[{"id", "pack", "name_key", "map", "travel_ms", "icon"}]`.
pub(super) fn locations(registry: &Registry) -> Value {
    registry
        .locations()
        .map(|location| {
            object([
                ("id", Value::from(location.id.as_str())),
                ("pack", Value::from(location.id.pack())),
                ("name_key", Value::from(location.name_key.clone())),
                ("map", Value::from(location.map.to_vec())),
                ("travel_ms", Value::from(ms_to_godot(location.travel))),
                ("icon", Value::from(location.icon.clone())),
            ])
        })
        .collect()
}

/// `[{"id", "pack", "name_key", "description_key", "location", "team_size",
/// "recommended_level", "requires", "repeat_after_ms", "rooms", "rewards"}]`.
pub(super) fn quests(registry: &Registry) -> Value {
    registry.quests().map(quest).collect()
}

fn quest(def: &QuestDef) -> Value {
    let requires = object([
        ("population", Value::from(def.requires.population)),
        ("office_level", Value::from(def.requires.office_level)),
        ("quests", ids(&def.requires.quests)),
    ]);
    object([
        ("id", Value::from(def.id.as_str())),
        ("pack", Value::from(def.id.pack())),
        ("name_key", Value::from(def.name_key.clone())),
        ("description_key", Value::from(def.description_key.clone())),
        ("location", Value::from(def.location.as_str())),
        ("team_size", Value::from(def.team_size)),
        ("recommended_level", Value::from(def.recommended_level)),
        ("requires", requires),
        (
            "repeat_after_ms",
            optional(def.repeat_after.map(ms_to_godot)),
        ),
        ("daily", Value::from(def.daily)),
        ("weekly", Value::from(def.weekly)),
        ("rooms", def.rooms.iter().map(quest_room).collect()),
        ("rewards", rewards(&def.rewards)),
    ])
}

fn quest_room(room: &QuestRoomDef) -> Value {
    let dialogue = room.dialogue.as_ref().map_or(Value::Null, |dialogue| {
        let options: Value = dialogue
            .options
            .iter()
            .map(|option| {
                let check = option.check.as_ref().map_or(Value::Null, |check| {
                    object([
                        ("aptitude", Value::from(check.aptitude.as_str())),
                        ("difficulty", Value::from(check.difficulty)),
                    ])
                });
                object([
                    ("text_key", Value::from(option.text_key.clone())),
                    ("default", Value::from(option.is_default)),
                    ("check", check),
                ])
            })
            .collect();
        object([
            ("text_key", Value::from(dialogue.text_key.clone())),
            ("options", options),
        ])
    });
    object([
        ("dialogue", dialogue),
        ("enemies", room.enemies.iter().map(enemy_count).collect()),
        ("loot", optional(room.loot.as_ref().map(ContentId::as_str))),
    ])
}

fn enemy_count(entry: &EnemyCount) -> Value {
    object([
        ("enemy", Value::from(entry.enemy.as_str())),
        ("count", Value::from(entry.count)),
    ])
}

fn rewards(rewards: &Rewards) -> Value {
    object([
        ("resources", amounts_to_json(&rewards.resources)),
        ("xp", Value::from(rewards.xp)),
        ("items", ids(&rewards.items)),
        ("plans", ids(&rewards.plans)),
        (
            "loot",
            optional(rewards.loot.as_ref().map(ContentId::as_str)),
        ),
        (
            "crates",
            Value::Object(
                rewards
                    .crates
                    .iter()
                    .map(|(supply, &count)| (supply.to_string(), Value::from(count)))
                    .collect(),
            ),
        ),
        ("legends", ids(&rewards.legends)),
    ])
}

fn ids(list: &[ContentId]) -> Value {
    list.iter().map(|id| Value::from(id.as_str())).collect()
}

/// `{"round_ms"} | null`: the time of a round, to date the entries of a journal.
pub(super) fn exploration(registry: &Registry) -> Value {
    registry.exploration().map_or(Value::Null, |exploration| {
        object([("round_ms", Value::from(ms_to_godot(exploration.round)))])
    })
}

/// `rules.outside`, `rules.quests` and `rules.accelerator`.
pub(super) fn extend_rules(rules: &RulesDef, entry: &mut Map<String, Value>) {
    let outside = rules.outside.as_ref().map_or(Value::Null, |outside| {
        object([
            ("max_explorers", Value::from(outside.max_explorers)),
            ("max_carried", Value::from(outside.max_carried)),
        ])
    });
    entry.insert("outside".to_owned(), outside);
    let quests = rules.quests.as_ref().map_or(Value::Null, |quests| {
        object([
            ("max_carried", Value::from(quests.max_carried)),
            (
                "dialogue_timeout_ms",
                Value::from(ms_to_godot(quests.dialogue_timeout)),
            ),
            ("crit_cycle_ms", Value::from(ms_to_godot(quests.crit_cycle))),
        ])
    });
    entry.insert("quests".to_owned(), quests);
    let accelerator = rules
        .accelerator
        .as_ref()
        .map_or(Value::Null, |accelerator| {
            object([
                ("resource", Value::from(accelerator.resource.as_str())),
                (
                    "per_unit_ms",
                    Value::from(ms_to_godot(accelerator.per_unit)),
                ),
            ])
        });
    entry.insert("accelerator".to_owned(), accelerator);
}

/// `{"slots": [3]} | null`.
pub(super) fn office(room: &RoomDef) -> Value {
    room.quest_office.as_ref().map_or(Value::Null, |office| {
        let slots: Value = office.slots.iter().map(|s| Value::from(*s)).collect();
        object([("slots", slots)])
    })
}
