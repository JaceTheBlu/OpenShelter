//! Legendary residents (GAME_RULES § 13.4): unique, never met twice. No `tick`.

use std::collections::BTreeSet;

use crate::data::Registry;
use crate::data::defs::{LegendDef, RarityDef};
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::model::{ArrivalSource, Loot};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::systems::resident_factory;

/// The rarity of the legendary residents: the highest rank; `None` without rarities.
pub(crate) fn highest_rarity(registry: &Registry) -> Option<&RarityDef> {
    registry.rarities().max_by_key(|rarity| rarity.rank)
}

/// Draws a legendary resident not met and not in `taken`; `None`, without a draw, when
/// there is none left.
fn pick<'r>(
    state: &GameState,
    registry: &'r Registry,
    rng: &mut SimRng,
    taken: &BTreeSet<ContentId>,
) -> Option<&'r LegendDef> {
    let left: Vec<&LegendDef> = registry
        .legends()
        .filter(|legend| !state.legends_met.contains(&legend.id) && !taken.contains(&legend.id))
        .collect();
    rng.pick(&left).copied()
}

/// Names the legendary residents of the cards of a crate, each a different one, so that the
/// opening shows who was found.
pub(crate) fn name_cards(
    state: &GameState,
    registry: &Registry,
    rng: &mut SimRng,
    cards: &mut [Vec<Loot>],
) {
    let mut taken = BTreeSet::new();
    for found in cards.iter_mut().flatten() {
        if let Loot::Legend { legend } = found {
            *legend = pick(state, registry, rng, &taken).map(|def| def.id.clone());
            taken.extend(legend.clone());
        }
    }
}

/// Brings the legendary resident `legend`, or one drawn among those not met, into the
/// shelter. With none left, a resident of the highest rarity comes instead. Returns false
/// when nobody comes: no free place (the resident can be found again) or already met.
pub(crate) fn deliver(
    state: &mut GameState,
    registry: &Registry,
    rng: &mut SimRng,
    events: &mut Vec<SimEvent>,
    legend: Option<&ContentId>,
) -> bool {
    if state.population() >= state.population_capacity() {
        return false;
    }
    let def = match legend {
        Some(id) if state.legends_met.contains(id) => return false,
        Some(id) => registry.legend(id),
        None => pick(state, registry, rng, &BTreeSet::new()),
    };
    let source = ArrivalSource::Crate;
    let Some(def) = def else {
        let rarity = highest_rarity(registry).map(|rarity| rarity.id.clone());
        return resident_factory::arrive(state, registry, rng, events, source, rarity, None)
            .is_some();
    };
    let resident = resident_factory::create_legend(state, registry, def);
    state.legends_met.insert(def.id.clone());
    events.push(SimEvent::ResidentArrived { resident, source });
    true
}

#[cfg(test)]
#[path = "legends_tests.rs"]
mod tests;
