//! The modifiers of the mode of the game (GAME_RULES § 12.5).

use crate::data::Registry;
use crate::data::defs::Modifiers;
use crate::state::GameState;
use crate::units::Bp;

/// The modifiers of the mode of `state`; neutral without modes.
pub(crate) fn of(state: &GameState, registry: &Registry) -> Modifiers {
    registry.modifiers(state.mode.as_ref())
}

/// True if a resident at 0 health joins the fallen: `rules.revive` and a mode that allows
/// it.
pub(crate) fn revivable(state: &GameState, registry: &Registry) -> bool {
    registry.rules().revive.is_some() && of(state, registry).revive_allowed
}

/// `base × multiplier`, at most certain.
pub(crate) fn chance(base: Bp, multiplier: Bp) -> Bp {
    let one = u64::from(Bp::ONE.as_bp());
    let product = u64::from(base.as_bp()) * u64::from(multiplier.as_bp()) / one;
    Bp::from_bp(u32::try_from(product.min(one)).unwrap_or(Bp::ONE.as_bp()))
}

#[cfg(test)]
#[path = "modes_tests.rs"]
mod tests;
