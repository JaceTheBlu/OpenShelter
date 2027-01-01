//! Writing the journal of an exploration (GAME_RULES § 11.6).

use crate::data::Registry;
use crate::data::defs::JournalKind;
use crate::ids::ResidentId;
use crate::model::{EntryKind, Fallen, JournalEntry, JournalParams, Loot};
use crate::state::GameState;
use crate::systems::{HOUR, TickContext};
use crate::units::Milli;

/// The values every entry of `resident` has, at this moment of its exploration.
pub(crate) fn params(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> JournalParams {
    let person = state
        .resident(resident)
        .or_else(|| state.fallen_resident(resident).map(Fallen::resident));
    let out = state.expedition(resident).map_or(0, |expedition| {
        let round = registry
            .exploration()
            .map_or(0, |def| def.round.as_millis());
        u64::from(expedition.rounds()).saturating_mul(round)
    });
    JournalParams {
        resident: person.map_or_else(String::new, |p| p.first_name().to_owned()),
        hours: u32::try_from(out / HOUR.as_millis()).unwrap_or(u32::MAX),
        ..JournalParams::default()
    }
}

/// Writes one entry in the journal of the exploration of `resident`, drawing its variant.
pub(crate) fn write(
    ctx: &mut TickContext<'_>,
    resident: ResidentId,
    kind: EntryKind,
    params: JournalParams,
) {
    let registry = ctx.registry;
    let Some(rules) = &registry.rules().outside else {
        return;
    };
    let Some(expedition) = ctx.state.expeditions.get_mut(&resident) else {
        return;
    };
    let round = expedition.rounds;
    if let Some(entry) = JournalEntry::draw(registry, ctx.rng, round, kind, params) {
        expedition.journal.push(entry, rules.journal_max_entries);
    }
}

/// Writes an entry without any value of its own.
pub(crate) fn note(ctx: &mut TickContext<'_>, resident: ResidentId, kind: JournalKind) {
    let params = params(ctx.state, ctx.registry, resident);
    write(ctx, resident, EntryKind::Model(kind), params);
}

/// Writes an entry about the enemy whose name key is `enemy`.
pub(crate) fn about_enemy(
    ctx: &mut TickContext<'_>,
    resident: ResidentId,
    kind: JournalKind,
    enemy: &str,
) {
    let mut params = params(ctx.state, ctx.registry, resident);
    params.enemy = Some(enemy.to_owned());
    write(ctx, resident, EntryKind::Model(kind), params);
}

/// Writes an entry about `amount` of health or radiation.
pub(crate) fn about_amount(
    ctx: &mut TickContext<'_>,
    resident: ResidentId,
    kind: JournalKind,
    amount: Milli,
) {
    let mut params = params(ctx.state, ctx.registry, resident);
    params.amount = Some(amount);
    write(ctx, resident, EntryKind::Model(kind), params);
}

/// Writes the entry of one find.
pub(crate) fn found(ctx: &mut TickContext<'_>, resident: ResidentId, loot: &Loot) {
    let registry = ctx.registry;
    let mut params = params(ctx.state, registry, resident);
    let item_name = |id| registry.item(id).map(|def| def.name_key.clone());
    let kind = match loot {
        Loot::Resource { resource, amount } => {
            params.resource = registry.resource(resource).map(|def| def.name_key.clone());
            params.amount = Some(*amount);
            JournalKind::FoundResource
        }
        Loot::Item { item } => {
            params.item = item_name(item);
            JournalKind::FoundItem
        }
        Loot::Plan { recipe } => {
            params.item = registry.recipe(recipe).and_then(|recipe| {
                let theme = || registry.theme(&recipe.result).map(|t| t.name_key.clone());
                item_name(&recipe.result).or_else(theme)
            });
            JournalKind::FoundPlan
        }
        // The journal has no line for the finds of phase 5.
        Loot::Resident { .. } | Loot::Legend { .. } | Loot::Robot { .. } | Loot::Crate { .. } => {
            return;
        }
    };
    write(ctx, resident, EntryKind::Model(kind), params);
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;
    use crate::Command;
    use crate::model::Journal;
    use crate::queries::expedition_journal;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::Ms;

    const EXPLORER: ResidentId = ResidentId(3);

    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.without_wanderers();
        sim.apply(Command::StartExploration {
            resident: EXPLORER,
            medkits: 0,
            antirads: 0,
        })
        .unwrap();
        sim
    }

    fn entries(sim: &Simulation) -> &VecDeque<JournalEntry> {
        expedition_journal(sim.state(), EXPLORER).unwrap().entries()
    }

    #[test]
    fn a_departure_is_the_first_entry() {
        let sim = sim();
        let written = entries(&sim);
        assert_eq!(written.len(), 1, "{written:?}");
        let entry = &written[0];
        assert_eq!(entry.kind, EntryKind::Model(JournalKind::Departed));
        assert_eq!((entry.round, entry.params.hours), (0, 0));
        let person = sim.state().resident(EXPLORER).unwrap();
        assert_eq!(entry.params.resident, person.first_name());
        assert!(entry.text_key(sim.registry()).is_some());
        assert_eq!(expedition_journal(sim.state(), ResidentId(4)), None);
    }

    #[test]
    fn each_kind_writes_its_values() {
        let mut sim = sim();
        let finds = [
            Loot::Resource {
                resource: id("test:cells"),
                amount: units(3),
            },
            Loot::Item {
                item: id("test:wire"),
            },
            Loot::Plan {
                recipe: id("test:blade"),
            },
        ];
        sim.run_system(|ctx| {
            for kind in JournalKind::ALL {
                note(ctx, EXPLORER, kind);
            }
            about_enemy(ctx, EXPLORER, JournalKind::CombatWon, "enemy.dog.name");
            about_amount(ctx, EXPLORER, JournalKind::Healed, units(4));
        });
        for find in &finds {
            sim.run_system(match find {
                Loot::Resident { .. }
                | Loot::Legend { .. }
                | Loot::Robot { .. }
                | Loot::Crate { .. } => {
                    unreachable!()
                }
                Loot::Resource { .. } => |ctx: &mut TickContext<'_>| {
                    let resource = id("test:cells");
                    let amount = units(3);
                    found(ctx, EXPLORER, &Loot::Resource { resource, amount });
                },
                Loot::Item { .. } => |ctx: &mut TickContext<'_>| {
                    found(
                        ctx,
                        EXPLORER,
                        &Loot::Item {
                            item: id("test:wire"),
                        },
                    );
                },
                Loot::Plan { .. } => |ctx: &mut TickContext<'_>| {
                    found(
                        ctx,
                        EXPLORER,
                        &Loot::Plan {
                            recipe: id("test:blade"),
                        },
                    );
                },
            });
        }
        let written = entries(&sim);
        assert_eq!(written.len(), 1 + 11 + 2 + 3);
        for entry in written {
            let key = entry.text_key(sim.registry()).unwrap();
            assert_ne!(key, "");
        }
        let params: Vec<&JournalParams> = written.iter().rev().map(|e| &e.params).collect();
        // Newest first: plan, item, resource, healed, combat.
        assert_eq!(params[0].item.as_deref(), Some("item.blade.name"));
        assert_eq!(params[1].item.as_deref(), Some("item.wire.name"));
        assert_eq!(params[2].resource.as_deref(), Some("resource.cells.name"));
        assert_eq!(params[2].amount, Some(units(3)));
        assert_eq!(params[3].amount, Some(units(4)));
        assert_eq!(params[4].enemy.as_deref(), Some("enemy.dog.name"));
    }

    #[test]
    fn events_and_hours_are_told() {
        let mut sim = sim();
        sim.advance(Ms::from_seconds(2 * 3_600));
        let journal = expedition_journal(sim.state(), EXPLORER).unwrap();
        let events: Vec<&JournalEntry> = journal
            .entries()
            .iter()
            .filter(|e| matches!(e.kind, EntryKind::Event(_)))
            .collect();
        assert_ne!(events.len(), 0);
        for entry in events {
            assert!(entry.text_key(sim.registry()).is_some());
            assert_eq!(entry.params.hours, entry.round / 60);
        }
    }

    #[test]
    fn the_oldest_entries_are_dropped() {
        let mut sim = sim();
        sim.rules_mut()
            .outside
            .as_mut()
            .unwrap()
            .journal_max_entries = 3;
        sim.run_system(|ctx| {
            for kind in JournalKind::ALL {
                note(ctx, EXPLORER, kind);
            }
        });
        let journal: &Journal = expedition_journal(sim.state(), EXPLORER).unwrap();
        // 1 departure + 11 entries, 3 kept.
        assert_eq!(journal.entries().len(), 3);
        assert_eq!(journal.dropped(), 9);
        assert_eq!(
            journal.entries()[2].kind,
            EntryKind::Model(JournalKind::Returned)
        );
    }

    #[test]
    fn a_fall_is_told_once() {
        let mut sim = sim();
        let person = sim.state_mut().residents.get_mut(&EXPLORER).unwrap();
        person.radiation = units(100);
        sim.advance(Ms::from_seconds(60));
        let fell = EntryKind::Model(JournalKind::Fell);
        assert_eq!(entries(&sim).iter().filter(|e| e.kind == fell).count(), 1);
    }

    #[test]
    fn a_saved_entry_reads_back() {
        for kind in [
            EntryKind::Model(JournalKind::CombatWon),
            EntryKind::Event(id("test:storm")),
        ] {
            let text = serde_json::to_string(&kind).unwrap();
            assert_eq!(serde_json::from_str::<EntryKind>(&text).unwrap(), kind);
        }
        let text = serde_json::to_string(&EntryKind::Model(JournalKind::CombatWon)).unwrap();
        assert_eq!(text, "\"combat_won\"");
    }
}
