//! `StartExploration`: a resident leaves to explore with medkits and anti-rads taken from
//! the stock (GAME_RULES § 11.3 and § 11.10).

use crate::data::Registry;
use crate::data::defs::{JournalKind, OutsideRulesDef};
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId};
use crate::model::{Away, Expedition, ExpeditionPhase, Journal, LootBag};
use crate::state::GameState;
use crate::systems::{TickContext, journal};
use crate::units::Milli;

/// Checks, in the order of § 11.10.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    medkits: u32,
    antirads: u32,
) -> Result<(), CommandError> {
    let rules = rules(registry)?;
    check_can_leave(state, resident)?;
    check_limit(state, rules)?;
    check_care(state, registry, rules.max_carried, medkits, antirads)
}

/// Why nobody at all can leave to explore, whoever is chosen.
pub(crate) fn check_shelter(state: &GameState, registry: &Registry) -> Result<(), CommandError> {
    check_limit(state, rules(registry)?)
}

/// No more than `max_explorers` are outside.
fn check_limit(state: &GameState, rules: &OutsideRulesDef) -> Result<(), CommandError> {
    let explorers = state
        .expeditions()
        .filter(|e| e.phase() != ExpeditionPhase::Returned)
        .count();
    if u32::try_from(explorers).unwrap_or(u32::MAX) >= rules.max_explorers {
        return Err(CommandError::ExplorationLimit {
            max: rules.max_explorers,
        });
    }
    Ok(())
}

fn rules(registry: &Registry) -> Result<&OutsideRulesDef, CommandError> {
    match (registry.exploration(), &registry.rules().outside) {
        (Some(_), Some(rules)) => Ok(rules),
        _ => Err(CommandError::ExplorationDisabled),
    }
}

/// The resident exists, is an adult, is not pregnant and is inside (§ 11.0).
pub(crate) fn check_can_leave(state: &GameState, resident: ResidentId) -> Result<(), CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    if !person.is_adult() {
        return Err(CommandError::ResidentIsChild { resident });
    }
    if person.pregnancy().is_some() {
        return Err(CommandError::ResidentPregnant { resident });
    }
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    Ok(())
}

/// At most `max` of each, and the stock holds them.
pub(crate) fn check_care(
    state: &GameState,
    registry: &Registry,
    max: u32,
    medkits: u32,
    antirads: u32,
) -> Result<(), CommandError> {
    if medkits > max || antirads > max {
        return Err(CommandError::CarryLimit { max });
    }
    let Some(healing) = &registry.rules().healing else {
        if medkits == 0 && antirads == 0 {
            return Ok(());
        }
        return Err(CommandError::HealingUnavailable);
    };
    check_stock(state, &healing.medkit_resource, medkits)?;
    check_stock(state, &healing.antirad_resource, antirads)
}

fn check_stock(state: &GameState, resource: &ContentId, count: u32) -> Result<(), CommandError> {
    let needed = Milli::from_units(i64::from(count));
    let available = state.stock(resource);
    if available < needed {
        return Err(CommandError::NotEnoughResource {
            resource: resource.clone(),
            needed,
            available,
        });
    }
    Ok(())
}

/// Takes `medkits` and `antirads` from the stock.
pub(crate) fn take_care(state: &mut GameState, registry: &Registry, medkits: u32, antirads: u32) {
    if let Some(healing) = &registry.rules().healing {
        state.take(&healing.medkit_resource, Milli::from_units(medkits.into()));
        state.take(
            &healing.antirad_resource,
            Milli::from_units(antirads.into()),
        );
    }
}

/// The resident leaves its room and the shelter; its previous report is erased.
pub(crate) fn execute(
    ctx: &mut TickContext<'_>,
    resident: ResidentId,
    medkits: u32,
    antirads: u32,
) {
    take_care(ctx.state, ctx.registry, medkits, antirads);
    ctx.state.assign(resident, None);
    if let Some(person) = ctx.state.residents.get_mut(&resident) {
        person.away = Some(Away::Exploring);
    }
    let expedition = Expedition {
        resident,
        started: ctx.state.time,
        rounds: 0,
        medkits,
        antirads,
        phase: ExpeditionPhase::Outbound,
        loot: LootBag::default(),
        journal: Journal::default(),
    };
    ctx.state.expeditions.insert(resident, expedition);
    journal::note(ctx, resident, JournalKind::Departed);
    ctx.events.push(SimEvent::ExplorationStarted { resident });
}
