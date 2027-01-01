//! Definitions of phase 5: robots, crates, objectives, modes and seasons. A mechanic the packs
//! do not have is an empty list (`default_mode`: `null`).

use openshelter_core::data::Registry;
use openshelter_core::data::defs::{ObjectiveDef, ObjectiveKind, RewardDef, RobotDef};
use openshelter_core::ids::ContentId;
use serde_json::{Map, Value};

use super::object;
use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::{amounts_to_json, optional};

/// Adds `robots`, `crates`, `objectives`, `modes`, `default_mode` and `seasons`.
pub(super) fn extend(registry: &Registry, out: &mut Map<String, Value>) {
    out.insert("robots".to_owned(), registry.robots().map(robot).collect());
    let crates = registry.crates().map(|supply| {
        object([
            ("id", Value::from(supply.id.as_str())),
            ("pack", Value::from(supply.id.pack())),
            ("name_key", Value::from(supply.name_key.clone())),
            ("icon", Value::from(supply.icon.clone())),
            ("cards", Value::from(supply.cards)),
        ])
    });
    out.insert("crates".to_owned(), crates.collect());
    out.insert(
        "objectives".to_owned(),
        registry.objectives().map(objective).collect(),
    );
    let modes = registry.modes();
    let list = modes.map_or_else(Vec::new, |modes| {
        modes
            .modes
            .iter()
            .map(|mode| {
                object([
                    ("id", Value::from(mode.id.as_str())),
                    ("name_key", Value::from(mode.name_key.clone())),
                    ("description_key", Value::from(mode.description_key.clone())),
                ])
            })
            .collect()
    });
    out.insert("modes".to_owned(), Value::Array(list));
    out.insert(
        "default_mode".to_owned(),
        optional(modes.map(|modes| modes.default.as_str())),
    );
    let seasons = registry.seasons().map(|season| {
        object([
            ("id", Value::from(season.id.as_str())),
            ("name_key", Value::from(season.name_key.clone())),
            ("decor", optional(season.decor.clone())),
        ])
    });
    out.insert("seasons".to_owned(), seasons.collect());
}

fn robot(def: &RobotDef) -> Value {
    let explore = def.explore.map_or(Value::Null, |explore| {
        object([
            ("cells_min", Value::from(explore.cells_min)),
            ("cells_max", Value::from(explore.cells_max)),
            ("max_ms", Value::from(ms_to_godot(explore.max_time))),
        ])
    });
    object([
        ("id", Value::from(def.id.as_str())),
        ("pack", Value::from(def.id.pack())),
        ("name_key", Value::from(def.name_key.clone())),
        ("rarity", Value::from(def.rarity.as_str())),
        ("health", units_to_json(def.health)),
        (
            "collect_interval_ms",
            Value::from(ms_to_godot(def.collect_interval)),
        ),
        ("combat_dps", units_to_json(def.combat_dps)),
        ("repair_cost", units_to_json(def.repair_cost)),
        ("explore", explore),
        ("sprite", Value::from(def.sprite.clone())),
    ])
}

fn objective(def: &ObjectiveDef) -> Value {
    let (kind, season) = match &def.kind {
        ObjectiveKind::Daily { season, .. } => ("daily", season.as_ref().map(ContentId::as_str)),
        ObjectiveKind::Achievement { .. } => ("achievement", None),
    };
    object([
        ("id", Value::from(def.id.as_str())),
        ("pack", Value::from(def.id.pack())),
        ("kind", Value::from(kind)),
        ("text_key", Value::from(def.text_key.clone())),
        ("stat", Value::from(def.stat.as_str())),
        ("season", optional(season)),
        ("reward", reward(&def.reward)),
    ])
}

/// `{"resources": {id: float}, "crates": {id: int}, "loot": String | null}`.
fn reward(reward: &RewardDef) -> Value {
    let crates: Map<String, Value> = reward
        .crates
        .iter()
        .map(|(id, count)| (id.as_str().to_owned(), Value::from(*count)))
        .collect();
    object([
        ("resources", amounts_to_json(&reward.resources)),
        ("crates", Value::Object(crates)),
        (
            "loot",
            optional(reward.loot.as_ref().map(ContentId::as_str)),
        ),
    ])
}
