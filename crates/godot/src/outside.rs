//! JSON form of the outside (GAME_RULES § 11): expeditions, quest teams, journals and loot
//! (docs/ARCHITECTURE.md § 6).
//!
//! Plain Rust (no Godot type), tested by `cargo test`. Every value comes from an accessor or a
//! query of the core: this module contains no game rule.

use openshelter_core::data::Registry;
use openshelter_core::model::{
    Expedition, ExpeditionPhase, Journal, JournalEntry, LootBag, QuestCombat, QuestOutcome,
    QuestPhase, QuestTeam,
};
use openshelter_core::offline::OfflineReport;
use serde_json::{Map, Value};

use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::{amounts_to_json, optional};

/// A loot bag: `{"resources": {id: float}, "items": [id], "plans": [id], "legends": [id |
/// null]}`.
#[must_use]
pub fn loot_to_json(loot: &LootBag) -> Value {
    let ids = |list: &[openshelter_core::ids::ContentId]| -> Value {
        list.iter().map(|id| Value::from(id.as_str())).collect()
    };
    let mut entry = Map::new();
    entry.insert("resources".to_owned(), amounts_to_json(loot.resources()));
    entry.insert("items".to_owned(), ids(loot.items()));
    entry.insert("plans".to_owned(), ids(loot.plans()));
    let legends = loot.legends().iter();
    let legends =
        legends.map(|id| optional(id.as_ref().map(openshelter_core::ids::ContentId::as_str)));
    entry.insert("legends".to_owned(), legends.collect());
    Value::Object(entry)
}

/// An exploration: `{"resident", "phase" ("outbound" | "returning" | "returned" | "fallen"),
/// "started_ms", "arrives_ms", "rounds", "medkits", "antirads", "loot", "journal_count",
/// "journal_dropped"}`. The entries of the journal are given by the query
/// `expedition_journal`.
#[must_use]
pub fn expedition_to_json(expedition: &Expedition) -> Value {
    let (phase, arrives) = match expedition.phase() {
        ExpeditionPhase::Outbound => ("outbound", None),
        ExpeditionPhase::Returning { arrives_at } => ("returning", Some(ms_to_godot(arrives_at))),
        ExpeditionPhase::Returned => ("returned", None),
        ExpeditionPhase::Fallen { .. } => ("fallen", None),
    };
    let mut entry = Map::new();
    entry.insert("resident".to_owned(), Value::from(expedition.resident().0));
    entry.insert("phase".to_owned(), Value::from(phase));
    entry.insert(
        "started_ms".to_owned(),
        Value::from(ms_to_godot(expedition.started())),
    );
    entry.insert("arrives_ms".to_owned(), optional(arrives));
    entry.insert("rounds".to_owned(), Value::from(expedition.rounds()));
    entry.insert("medkits".to_owned(), Value::from(expedition.medkits()));
    entry.insert("antirads".to_owned(), Value::from(expedition.antirads()));
    entry.insert("loot".to_owned(), loot_to_json(expedition.loot()));
    entry.insert(
        "journal_count".to_owned(),
        Value::from(expedition.journal().entries().len()),
    );
    entry.insert(
        "journal_dropped".to_owned(),
        Value::from(expedition.journal().dropped()),
    );
    Value::Object(entry)
}

/// A quest team: `{"id", "quest", "members", "medkits", "loot", "phase" ("outbound" |
/// "dialogue" | "combat" | "walking" | "returning"), "room", "deadline_ms", "outcome",
/// "combat"}`. `room` is the index of the quest room of a dialogue, a fight or a walk;
/// `combat` is `null` or `{"since_ms", "target", "foes": [{"enemy", "health", "next_ms"}],
/// "fighters": [{"resident", "next_ms", "gauge", "ready_ms", "armed"}]}`.
#[must_use]
pub fn team_to_json(team: &QuestTeam) -> Value {
    let (phase, room, deadline, outcome, combat) = match team.phase() {
        QuestPhase::Outbound { arrives_at } => ("outbound", None, Some(*arrives_at), None, None),
        QuestPhase::Dialogue { room, until } => ("dialogue", Some(*room), Some(*until), None, None),
        QuestPhase::Combat(fight) => ("combat", Some(fight.room()), None, None, Some(fight)),
        QuestPhase::Walking { room, until } => ("walking", Some(*room), Some(*until), None, None),
        QuestPhase::Returning {
            arrives_at,
            outcome,
        } => {
            let outcome = match outcome {
                QuestOutcome::Completed => "completed",
                QuestOutcome::Abandoned => "abandoned",
            };
            ("returning", None, Some(*arrives_at), Some(outcome), None)
        }
    };
    let members: Vec<Value> = team.members().iter().map(|id| Value::from(id.0)).collect();
    let mut entry = Map::new();
    entry.insert("id".to_owned(), Value::from(team.id().0));
    entry.insert("quest".to_owned(), Value::from(team.quest().as_str()));
    entry.insert("members".to_owned(), Value::Array(members));
    entry.insert("medkits".to_owned(), Value::from(team.medkits()));
    entry.insert("loot".to_owned(), loot_to_json(team.loot()));
    entry.insert("phase".to_owned(), Value::from(phase));
    entry.insert("room".to_owned(), optional(room));
    entry.insert(
        "deadline_ms".to_owned(),
        optional(deadline.map(ms_to_godot)),
    );
    entry.insert("outcome".to_owned(), optional(outcome));
    entry.insert(
        "combat".to_owned(),
        combat.map_or(Value::Null, combat_to_json),
    );
    Value::Object(entry)
}

fn combat_to_json(combat: &QuestCombat) -> Value {
    let foes: Vec<Value> = combat
        .foes()
        .iter()
        .map(|foe| {
            let mut entry = Map::new();
            entry.insert("enemy".to_owned(), Value::from(foe.enemy().as_str()));
            entry.insert("health".to_owned(), units_to_json(foe.health()));
            entry.insert(
                "next_ms".to_owned(),
                Value::from(ms_to_godot(foe.next_attack())),
            );
            Value::Object(entry)
        })
        .collect();
    let fighters: Vec<Value> = combat
        .fighters()
        .iter()
        .map(|fighter| {
            let mut entry = Map::new();
            entry.insert("resident".to_owned(), Value::from(fighter.resident().0));
            entry.insert(
                "next_ms".to_owned(),
                Value::from(ms_to_godot(fighter.next_attack())),
            );
            entry.insert("gauge".to_owned(), Value::from(fighter.gauge().as_bp()));
            entry.insert(
                "ready_ms".to_owned(),
                optional(fighter.ready_at().map(ms_to_godot)),
            );
            entry.insert(
                "armed".to_owned(),
                optional(fighter.armed().map(openshelter_core::units::Bp::as_bp)),
            );
            Value::Object(entry)
        })
        .collect();
    let mut entry = Map::new();
    entry.insert(
        "since_ms".to_owned(),
        Value::from(ms_to_godot(combat.since())),
    );
    entry.insert("target".to_owned(), optional(combat.target()));
    entry.insert("foes".to_owned(), Value::Array(foes));
    entry.insert("fighters".to_owned(), Value::Array(fighters));
    Value::Object(entry)
}

/// A journal: `{"dropped", "entries": [{"round", "key", "resident", "hours", "enemy",
/// "item", "resource", "amount"}]}`, oldest first. `key` is the localization key of the
/// sentence (`null` if the packs no longer have it); `enemy`, `item` and `resource` are name
/// keys, `amount` is in units; the values a sentence does not have are absent.
#[must_use]
pub fn journal_to_json(registry: &Registry, journal: &Journal) -> Value {
    let entries: Vec<Value> = journal
        .entries()
        .iter()
        .map(|entry| entry_to_json(registry, entry))
        .collect();
    let mut out = Map::new();
    out.insert("dropped".to_owned(), Value::from(journal.dropped()));
    out.insert("entries".to_owned(), Value::Array(entries));
    Value::Object(out)
}

fn entry_to_json(registry: &Registry, line: &JournalEntry) -> Value {
    let mut entry = Map::new();
    entry.insert("round".to_owned(), Value::from(line.round));
    entry.insert("key".to_owned(), optional(line.text_key(registry)));
    let params = &line.params;
    entry.insert("resident".to_owned(), Value::from(params.resident.clone()));
    entry.insert("hours".to_owned(), Value::from(params.hours));
    for (name, value) in [
        ("enemy", &params.enemy),
        ("item", &params.item),
        ("resource", &params.resource),
    ] {
        if let Some(value) = value {
            entry.insert(name.to_owned(), Value::from(value.clone()));
        }
    }
    if let Some(amount) = params.amount {
        entry.insert("amount".to_owned(), units_to_json(amount));
    }
    Value::Object(entry)
}

/// The outside part of the offline report: `explorers_returned` (`[{"resident", "cells",
/// "items"}]`), `explorers_fallen` (`[int]`) and `quests` (`[{"quest", "result"}]`).
pub fn report_outside(report: &OfflineReport, entry: &mut Map<String, Value>) {
    let returned: Vec<Value> = report
        .explorers_returned
        .iter()
        .map(|explorer| {
            let items: Vec<Value> = explorer
                .items
                .iter()
                .map(|id| Value::from(id.as_str()))
                .collect();
            let mut out = Map::new();
            out.insert("resident".to_owned(), Value::from(explorer.resident.0));
            out.insert("cells".to_owned(), units_to_json(explorer.cells));
            out.insert("items".to_owned(), Value::Array(items));
            Value::Object(out)
        })
        .collect();
    entry.insert("explorers_returned".to_owned(), Value::Array(returned));
    let fallen = report.explorers_fallen.iter().map(|id| Value::from(id.0));
    entry.insert("explorers_fallen".to_owned(), fallen.collect());
    let quests: Vec<Value> = report
        .quests
        .iter()
        .map(|quest| {
            let mut out = Map::new();
            out.insert("quest".to_owned(), Value::from(quest.quest.as_str()));
            out.insert(
                "result".to_owned(),
                serde_json::to_value(quest.result).unwrap_or(Value::Null),
            );
            Value::Object(out)
        })
        .collect();
    entry.insert("quests".to_owned(), Value::Array(quests));
}

#[cfg(test)]
#[path = "outside_tests.rs"]
mod tests;
