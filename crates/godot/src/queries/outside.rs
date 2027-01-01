//! The queries of the outside (phase 4): quests, journals, the critical indicator, the
//! accelerator and the departures.

use openshelter_core::data::Registry;
use openshelter_core::error::CommandError;
use openshelter_core::ids::{ResidentId, TeamId};
use openshelter_core::queries;
use openshelter_core::{AcceleratorTarget, GameState};
use serde_json::{Map, Value};

use super::{expect, id_arg, int_arg, invalid};
use crate::convert::ms_to_godot;
use crate::outside::journal_to_json;
use crate::session::BridgeError;
use crate::snapshot::optional;

/// Answers one of the queries of the outside; `name` is one of them.
pub(super) fn run(
    name: &str,
    args: &Map<String, Value>,
    registry: &Registry,
    state: &GameState,
) -> Result<Value, BridgeError> {
    match name {
        "available_quests" => {
            expect(args, &[])?;
            Ok(queries::available_quests(state, registry)
                .into_iter()
                .map(|id| Value::from(id.as_str()))
                .collect())
        }
        "quest_slots" => {
            expect(args, &[])?;
            Ok(Value::from(queries::quest_slots(state, registry)))
        }
        "is_quest_available" => {
            expect(args, &["quest"])?;
            let quest = id_arg(args, "quest")?;
            Ok(Value::from(queries::is_quest_available(
                state, registry, &quest,
            )))
        }
        "quest_record" => {
            expect(args, &["quest"])?;
            let quest = id_arg(args, "quest")?;
            Ok(
                queries::quest_record(state, &quest).map_or(Value::Null, |record| {
                    let mut entry = Map::new();
                    entry.insert("successes".to_owned(), Value::from(record.successes));
                    entry.insert(
                        "last_success_ms".to_owned(),
                        Value::from(ms_to_godot(record.last_success)),
                    );
                    Value::Object(entry)
                }),
            )
        }
        "expedition_journal" => {
            expect(args, &["resident"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            Ok(queries::expedition_journal(state, resident)
                .map_or(Value::Null, |journal| journal_to_json(registry, journal)))
        }
        "critical_window" => {
            expect(args, &["team", "resident"])?;
            let team = TeamId(int_arg(args, "team")?);
            let resident = ResidentId(int_arg(args, "resident")?);
            let window = queries::critical_window(state, registry, team, resident);
            Ok(window.map_or(Value::Null, |window| {
                let mut entry = Map::new();
                entry.insert(
                    "ready_ms".to_owned(),
                    Value::from(ms_to_godot(window.ready_at)),
                );
                entry.insert(
                    "cycle_ms".to_owned(),
                    Value::from(ms_to_godot(window.cycle)),
                );
                entry.insert(
                    "perfect_ms".to_owned(),
                    Value::from(ms_to_godot(window.perfect)),
                );
                Value::Object(entry)
            }))
        }
        "accelerator_cost" => {
            expect(args, &["target"])?;
            let target = args.get("target").cloned().unwrap_or(Value::Null);
            let target: AcceleratorTarget = serde_json::from_value(target)
                .map_err(|_| invalid("`target` is not an accelerator target"))?;
            Ok(optional(queries::accelerator_cost(state, registry, target)))
        }
        "departure_check" => {
            expect(args, &["resident"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            let check = queries::departure_check(state, registry, resident);
            let mut entry = Map::new();
            entry.insert(
                "explore".to_owned(),
                optional(check.explore.as_ref().map(CommandError::code)),
            );
            entry.insert(
                "quest".to_owned(),
                optional(check.quest.as_ref().map(CommandError::code)),
            );
            Ok(Value::Object(entry))
        }
        "recall_duration" => {
            expect(args, &["resident"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            let duration = queries::recall_duration(state, registry, resident);
            Ok(optional(duration.map(ms_to_godot)))
        }
        _ => Err(BridgeError::UnknownQuery {
            name: name.to_owned(),
        }),
    }
}
