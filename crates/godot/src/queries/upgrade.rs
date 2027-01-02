//! JSON form of the preview of a room upgrade (docs/ARCHITECTURE.md § 6).

use openshelter_core::error::CommandError;
use openshelter_core::ids::ContentId;
use openshelter_core::queries::{
    StatChange, StatValue, UpgradePreview, UpgradeStat, UpgradeStatKind,
};
use serde_json::{Map, Value};

use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::optional;

/// `{"level", "next_level", "modules", "next_modules", "cost", "error", "stats"}`.
pub(super) fn to_json(preview: &UpgradePreview) -> Value {
    let mut entry = Map::new();
    entry.insert("level".to_owned(), Value::from(preview.level));
    entry.insert("next_level".to_owned(), Value::from(preview.next_level));
    entry.insert("modules".to_owned(), Value::from(preview.modules));
    entry.insert("next_modules".to_owned(), Value::from(preview.next_modules));
    entry.insert("cost".to_owned(), units_to_json(preview.cost));
    let error = preview.refusal.as_ref().map(CommandError::code);
    entry.insert("error".to_owned(), optional(error));
    entry.insert(
        "stats".to_owned(),
        preview.stats.iter().map(stat_to_json).collect(),
    );
    Value::Object(entry)
}

/// `{"stat", "resource", "now", "next", "change"}`.
fn stat_to_json(stat: &UpgradeStat) -> Value {
    let mut entry = Map::new();
    entry.insert("stat".to_owned(), Value::from(kind_name(stat.kind)));
    let resource = stat.resource.as_ref().map(ContentId::as_str);
    entry.insert("resource".to_owned(), optional(resource));
    entry.insert("now".to_owned(), value_to_json(&stat.now));
    entry.insert("next".to_owned(), value_to_json(&stat.next));
    let change = match stat.change() {
        StatChange::Better => "better",
        StatChange::Worse => "worse",
        StatChange::Same => "same",
    };
    entry.insert("change".to_owned(), Value::from(change));
    Value::Object(entry)
}

/// A count or a duration as an integer, a quantity in units, a rarity as its identifier.
fn value_to_json(value: &StatValue) -> Value {
    match value {
        StatValue::Count(count) => Value::from(*count),
        StatValue::Quantity(quantity) => units_to_json(*quantity),
        StatValue::Duration(duration) => Value::from(ms_to_godot(*duration)),
        StatValue::Rarity { id, .. } => Value::from(id.as_str()),
    }
}

fn kind_name(kind: UpgradeStatKind) -> &'static str {
    match kind {
        UpgradeStatKind::Width => "width",
        UpgradeStatKind::Places => "places",
        UpgradeStatKind::Output => "output",
        UpgradeStatKind::BonusCells => "bonus_cells",
        UpgradeStatKind::Cycle => "cycle",
        UpgradeStatKind::PopulationPlaces => "population_places",
        UpgradeStatKind::Storage => "storage",
        UpgradeStatKind::InventoryPlaces => "inventory_places",
        UpgradeStatKind::TrainingTime => "training_time",
        UpgradeStatKind::RadioMorale => "radio_morale",
        UpgradeStatKind::QuestTeams => "quest_teams",
        UpgradeStatKind::DoorHealth => "door_health",
        UpgradeStatKind::SalonPrice => "salon_price",
        UpgradeStatKind::CraftRarity => "craft_rarity",
        UpgradeStatKind::PowerNeed => "power_need",
    }
}
