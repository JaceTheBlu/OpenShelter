//! Definitions of the life of the residents (phase 2): rarities, the rules of `rules.*` and
//! the training and recruitment of the rooms. A mechanic the packs do not have is `null`.

use openshelter_core::constants::MAX_NAME_CHARS;
use openshelter_core::data::Registry;
use openshelter_core::data::defs::{RoomDef, RulesDef};
use openshelter_core::ids::ContentId;
use serde_json::{Map, Value};

use super::{ms_by_level, object, units_by_level};
use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::optional;

/// `[{"id", "pack", "name_key", "rank", "color", "aptitude_min", "aptitude_max"}]`.
pub(super) fn rarities(registry: &Registry) -> Value {
    registry
        .rarities()
        .map(|rarity| {
            object([
                ("id", Value::from(rarity.id.as_str())),
                ("pack", Value::from(rarity.id.pack())),
                ("name_key", Value::from(rarity.name_key.clone())),
                ("rank", Value::from(rarity.rank)),
                ("color", Value::from(rarity.color.clone())),
                ("aptitude_min", Value::from(rarity.aptitude_min)),
                ("aptitude_max", Value::from(rarity.aptitude_max)),
            ])
        })
        .collect()
}

/// Adds `max_name_chars` and the sub-objects `progression`, `family`, `recruitment`,
/// `healing` and `revive` to the rules.
pub(super) fn extend_rules(rules: &RulesDef, out: &mut Map<String, Value>) {
    out.insert("max_name_chars".to_owned(), Value::from(MAX_NAME_CHARS));
    let progression = rules.progression.as_ref().map(|progression| {
        object([
            ("max_level", Value::from(progression.max_level)),
            (
                "health_aptitude",
                Value::from(progression.health_aptitude.as_str()),
            ),
        ])
    });
    let family = rules.family.as_ref().map(|family| {
        object([
            (
                "courtship_aptitude",
                Value::from(family.courtship_aptitude.as_str()),
            ),
            ("pregnancy_ms", Value::from(ms_to_godot(family.pregnancy))),
            ("childhood_ms", Value::from(ms_to_godot(family.childhood))),
        ])
    });
    let recruitment = rules.recruitment.as_ref().map(|recruitment| {
        object([(
            "radio_morale_cap",
            Value::from(recruitment.radio_morale_cap),
        )])
    });
    let healing = rules.healing.as_ref().map(|healing| {
        object([
            (
                "medkit_resource",
                Value::from(healing.medkit_resource.as_str()),
            ),
            (
                "antirad_resource",
                Value::from(healing.antirad_resource.as_str()),
            ),
            ("medkit_heal_bp", Value::from(healing.medkit_heal.as_bp())),
            (
                "antirad_remove_bp",
                Value::from(healing.antirad_remove.as_bp()),
            ),
        ])
    });
    let revive = rules.revive.as_ref().map(|revive| {
        object([
            ("cost_base", units_to_json(revive.cost_base)),
            ("cost_per_level", units_to_json(revive.cost_per_level)),
        ])
    });
    for (key, value) in [
        ("progression", progression),
        ("family", family),
        ("recruitment", recruitment),
        ("healing", healing),
        ("revive", revive),
    ] {
        out.insert(key.to_owned(), optional(value));
    }
}

/// `{"seconds_per_point_ms": [3]}` for a training room.
pub(super) fn training(room: &RoomDef) -> Value {
    room.training.as_ref().map_or(Value::Null, |training| {
        object([("time_per_point_ms", ms_by_level(&training.time_per_point))])
    })
}

/// `{"base_cycle_ms", "aptitude_weight", "morale_bonus"}` for a radio.
pub(super) fn recruitment(room: &RoomDef) -> Value {
    room.recruitment
        .as_ref()
        .map_or(Value::Null, |recruitment| {
            object([
                ("base_cycle_ms", ms_by_level(&recruitment.base_cycle)),
                ("aptitude_weight", Value::from(recruitment.aptitude_weight)),
                (
                    "morale_bonus",
                    recruitment
                        .morale_bonus
                        .iter()
                        .map(|bonus| Value::from(*bonus))
                        .collect(),
                ),
            ])
        })
}

/// `{"<resource>": [3]}`: the resources with amounts of their own.
pub(super) fn extra_amounts(room: &RoomDef) -> Value {
    let amounts = room.storage_bonus.iter().flat_map(|bonus| {
        bonus
            .extra_amounts
            .iter()
            .map(|(id, amounts)| (ContentId::as_str(id).to_owned(), units_by_level(amounts)))
    });
    Value::Object(amounts.collect())
}

/// `[{"id", "pack", "first_name", "last_name", "sex", "description_key"}]`: the legendary
/// residents.
pub(super) fn legends(registry: &Registry) -> Value {
    registry
        .legends()
        .map(|legend| {
            let mut entry = Map::new();
            entry.insert("id".to_owned(), Value::from(legend.id.as_str()));
            entry.insert("pack".to_owned(), Value::from(legend.id.pack()));
            entry.insert(
                "first_name".to_owned(),
                Value::from(legend.first_name.clone()),
            );
            entry.insert(
                "last_name".to_owned(),
                Value::from(legend.last_name.clone()),
            );
            let sex = serde_json::to_value(legend.sex).unwrap_or(Value::Null);
            entry.insert("sex".to_owned(), sex);
            let description = Value::from(legend.description_key.clone());
            entry.insert("description_key".to_owned(), description);
            Value::Object(entry)
        })
        .collect()
}
