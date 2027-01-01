//! Effects of the pets (GAME_RULES § 12.1). No `tick`: each rule that a pet changes calls
//! these functions.
//!
//! With `v` the value of the pet in basis points, a multiplier is `(10 000 + v) / 10 000`
//! and a divisor `10 000 / (10 000 + v)`, rounded like the value they change.

use crate::data::Registry;
use crate::data::defs::{ItemData, PetBonus};
use crate::ids::{ContentId, ResidentId};
use crate::model::Resident;
use crate::rng::SimRng;
use crate::state::GameState;
use crate::units::{Bp, Milli, Ms};

/// `v` of the pet of `resident` for `bonus`, in basis points; 0 without such a pet.
pub(crate) fn value(resident: &Resident, bonus: PetBonus) -> u32 {
    match resident.gear.pet {
        Some((kind, value)) if kind == bonus => value.as_bp(),
        _ => 0,
    }
}

/// [`value`] of the resident `resident`, 0 if unknown.
pub(crate) fn value_of(state: &GameState, resident: ResidentId, bonus: PetBonus) -> u32 {
    state
        .resident(resident)
        .map_or(0, |person| value(person, bonus))
}

/// The value of a new instance of the item type `def`, drawn once (`range(min, max + 1)`);
/// `None`, without a draw, if it is not a pet.
pub(crate) fn draw(registry: &Registry, rng: &mut SimRng, def: &ContentId) -> Option<Bp> {
    let ItemData::Pet { min, max, .. } = registry.item(def)?.data else {
        return None;
    };
    let (min, max) = (min.as_bp(), max.as_bp());
    let drawn = rng.range(i64::from(min), i64::from(max).saturating_add(1));
    Some(Bp::from_bp(u32::try_from(drawn).unwrap_or(max)))
}

fn factor(value: u32) -> u64 {
    u64::from(Bp::ONE.as_bp()).saturating_add(u64::from(value))
}

/// `amount` multiplied by the pet, rounded down.
pub(crate) fn multiplied(amount: Milli, value: u32) -> Milli {
    if value == 0 {
        return amount;
    }
    amount.scale_bp(Bp::from_bp(
        u32::try_from(factor(value)).unwrap_or(u32::MAX),
    ))
}

/// `amount` multiplied by the pet, rounded down.
pub(crate) fn multiplied_count(amount: u32, value: u32) -> u32 {
    let scaled = u64::from(amount).saturating_mul(factor(value)) / u64::from(Bp::ONE.as_bp());
    u32::try_from(scaled).unwrap_or(u32::MAX)
}

/// `amount` divided by the pet, rounded down.
pub(crate) fn divided(amount: Milli, value: u32) -> Milli {
    if value == 0 {
        return amount;
    }
    let scaled = i128::from(amount.as_millis()) * i128::from(Bp::ONE.as_bp());
    let divided = scaled.div_euclid(i128::from(factor(value)));
    Milli::from_millis(i64::try_from(divided).unwrap_or(amount.as_millis()))
}

/// A duration divided by the pet, rounded up like every duration.
pub(crate) fn shortened(time: Ms, value: u32) -> Ms {
    if value == 0 {
        return time;
    }
    // 64 bits when the product fits: same result, far cheaper (docs/PERFORMANCE.md § 9).
    if let Some(scaled) = time.as_millis().checked_mul(u64::from(Bp::ONE.as_bp())) {
        return Ms::from_millis(scaled.div_ceil(factor(value)));
    }
    let scaled = u128::from(time.as_millis()) * u128::from(Bp::ONE.as_bp());
    let shortened = scaled.div_ceil(u128::from(factor(value)));
    Ms::from_millis(u64::try_from(shortened).unwrap_or(u64::MAX))
}

/// `v_moyen`: the sum of the `bonus` values of the residents `present` over their number,
/// rounded down.
pub(crate) fn mean(sum: u64, present: u64) -> u32 {
    let mean = sum.checked_div(present).unwrap_or(0);
    u32::try_from(mean).unwrap_or(u32::MAX)
}
