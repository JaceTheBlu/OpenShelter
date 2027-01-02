//! The rule systems, run in a fixed order at each step (docs/ARCHITECTURE.md § 3.3).
//!
//! A system is a module with a free `tick` function. It keeps no state of its own:
//! everything lives in `GameState`.

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::units::{Milli, Ms};

/// One hour of game time: the period of the hourly rates of GAME_RULES § 2.3 and § 3.5.
pub(crate) const HOUR: Ms = Ms::from_seconds(3_600);
/// [`HOUR`] for [`share_of_hour`].
const HOUR_MILLIS: i64 = 3_600_000;

mod combat;
pub(crate) mod consumption;
pub(crate) mod crafting;
#[cfg(test)]
mod crafting_tests;
pub(crate) mod crates;
#[cfg(test)]
mod equipment_tests;
pub(crate) mod exploration;
pub(crate) mod family;
pub(crate) mod health;
pub(crate) mod incidents;
pub(crate) mod infestation;
pub(crate) mod inventory;
pub(crate) mod journal;
pub(crate) mod legends;
pub(crate) mod loot;
pub(crate) mod modes;
pub(crate) mod morale;
pub(crate) mod objectives;
pub(crate) mod pets;
#[cfg(test)]
pub(crate) mod pets_tests;
pub(crate) mod production;
pub(crate) mod progression;
pub(crate) mod quest_combat;
pub(crate) mod quests;
pub(crate) mod raids;
mod recruitment;
pub(crate) mod resident_factory;
pub(crate) mod robots;
pub(crate) mod seasons;
pub(crate) mod stats;
pub(crate) mod steady;
mod storage;
mod time;
pub(crate) mod training;
pub(crate) mod unlocks;
pub(crate) mod visitor;

/// What a system or a command can read and change during one step.
pub(crate) struct TickContext<'a> {
    /// State of the game.
    pub state: &'a mut GameState,
    /// Loaded content.
    pub registry: &'a Registry,
    /// The only random generator.
    pub rng: &'a mut SimRng,
    /// Events produced during the step.
    pub events: &'a mut Vec<SimEvent>,
    /// Duration of the step: [`crate::constants::TICK`], or a coarse step of the offline
    /// progression ([`crate::constants::OFFLINE_STEP`]).
    pub step: Ms,
    /// True during the offline progression (GAME_RULES § 8): automatic collections, no
    /// incident, no raid, no fight.
    pub offline: bool,
    /// Offline: experience of the collections not yet given, by room; the offline
    /// progression gives it at its end (`Simulation::catch_up`): nobody changes room
    /// meanwhile and nothing reads the experience (docs/PERFORMANCE.md § 4.2, measured by
    /// `bench_offline`). `None`: given at each collection.
    pub offline_xp: Option<&'a mut BTreeMap<RoomId, u32>>,
    /// Offline: what entered the stocks from outside (loot, care brought back), for the
    /// report. `None` in game.
    pub offline_gains: Option<&'a mut BTreeMap<ContentId, Milli>>,
    /// Offline: values kept from one step to the next. `None`: read at each step.
    pub steady: Option<&'a mut steady::Steady>,
}

/// Runs one step: every system, in the order of docs/ARCHITECTURE.md § 3.3.
///
/// Only the systems that exist are called; the next ones take their place in the order.
/// During the offline progression the incidents (raids included) and the fights are not
/// run: the incidents in progress are frozen (GAME_RULES § 8).
pub(crate) fn run_step(ctx: &mut TickContext<'_>) {
    // The events of this step, for the counters.
    let first = ctx.events.len();
    time::tick(ctx);
    production::tick(ctx);
    crafting::tick(ctx);
    if !ctx.offline {
        robots::collect(ctx);
    }
    consumption::tick(ctx);
    storage::tick(ctx);
    morale::tick(ctx);
    health::tick(ctx);
    family::tick(ctx);
    recruitment::tick(ctx);
    training::tick(ctx);
    if !ctx.offline {
        incidents::tick(ctx);
        combat::tick(ctx);
    }
    exploration::tick(ctx);
    robots::explore(ctx);
    quests::tick(ctx);
    unlocks::tick(ctx);
    stats::count(
        ctx.state,
        ctx.registry,
        ctx.events.get(first..).unwrap_or_default(),
    );
    objectives::tick(ctx);
    // Offline, once at the end of the catch-up (`Simulation::catch_up`): the counters only
    // grow and nothing reads the achievements meanwhile (docs/PERFORMANCE.md).
    if !ctx.offline {
        objectives::achievements(ctx);
    }
    visitor::tick(ctx);
}

/// Share of `rate_per_hour` that falls in the `period` ending at the game time `now`:
/// `rate × now / 1 h − rate × (now − period) / 1 h`, each rounded down. Applied period after
/// period, the shares add up to the exact hourly rate (the rounding never accumulates).
pub(crate) fn share_of_hour(rate_per_hour: Milli, now: Ms, period: Ms) -> Milli {
    let start = now.checked_sub(period).unwrap_or(Ms::ZERO);
    // 64 bits are enough for any real game and much cheaper than the 128-bit division
    // below, which only the products too large for them need (same result).
    let short = |time: Ms| {
        let time = i64::try_from(time.as_millis()).ok()?;
        let product = rate_per_hour.as_millis().checked_mul(time)?;
        Some(product.div_euclid(HOUR_MILLIS))
    };
    if let (Some(end), Some(start)) = (short(now), short(start)) {
        return Milli::from_millis(end - start);
    }
    let rate = i128::from(rate_per_hour.as_millis());
    let hour = i128::from(HOUR.as_millis());
    let end = i128::from(now.as_millis());
    let start = i128::from(start.as_millis());
    let share = (rate * end).div_euclid(hour) - (rate * start).div_euclid(hour);
    Milli::from_millis(i64::try_from(share).unwrap_or(i64::MAX))
}

/// Number of periodic checks due during the `step` ending at the game time `now`, the
/// checks being at the multiples of `period` (GAME_RULES § 9.0): `now / period −
/// (now − step) / period`. A coarse step of the offline progression can cover several of
/// them. 0 if `period` is 0.
pub(crate) fn periods_crossed(now: Ms, step: Ms, period: Ms) -> u64 {
    let start = now.checked_sub(step).unwrap_or(Ms::ZERO);
    let count = |time: Ms| {
        time.as_millis()
            .checked_div(period.as_millis())
            .unwrap_or(0)
    };
    count(now).saturating_sub(count(start))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::TICK;

    #[test]
    fn checks_are_as_many_with_coarse_steps() {
        let period = Ms::from_seconds(2_400);
        let count = |step: Ms| {
            let mut now = Ms::ZERO;
            let mut checks = 0;
            while now < HOUR * 2 {
                now += step;
                checks += periods_crossed(now, step, period);
            }
            checks
        };
        // 2 h = 7 200 s: checks at 2 400, 4 800 and 7 200 s.
        assert_eq!(count(TICK), 3);
        assert_eq!(count(Ms::from_seconds(60)), 3);
        // A step longer than the period covers several checks: 7 200 / 2 400 = 3.
        assert_eq!(periods_crossed(HOUR * 2, HOUR * 2, period), 3);
        assert_eq!(periods_crossed(period, TICK, period), 1);
        assert_eq!(periods_crossed(period + TICK, TICK, period), 0);
        assert_eq!(periods_crossed(HOUR, HOUR, Ms::ZERO), 0);
    }

    #[test]
    fn shares_too_large_for_64_bits_are_the_same() {
        // 10^12 × 3.6 × 10^7 overflows 64 bits: 10^12 per hour over the 10th hour.
        let rate = Milli::from_millis(1_000_000_000_000);
        let share = share_of_hour(rate, HOUR * 10_000_000, HOUR);
        assert_eq!(share, rate);
    }

    #[test]
    fn shares_of_an_hour_add_up_to_the_rate() {
        // 18 000 milli-units per hour over steps of 100 ms: 0.5 per step, so the shares
        // alternate 0 (0 − 0 at 100 ms) and 1 (1 − 0 at 200 ms).
        let rate = Milli::from_millis(18_000);
        assert_eq!(share_of_hour(rate, Ms::from_millis(100), TICK), Milli::ZERO);
        assert_eq!(
            share_of_hour(rate, Ms::from_millis(200), TICK),
            Milli::from_millis(1)
        );
        // Over one hour of steps: exactly 18 000.
        let mut total = Milli::ZERO;
        let mut now = Ms::ZERO;
        while now < HOUR {
            now += TICK;
            total += share_of_hour(rate, now, TICK);
        }
        assert_eq!(total, rate);
        // A rate of 0 gives nothing.
        assert_eq!(share_of_hour(Milli::ZERO, HOUR, HOUR), Milli::ZERO);
    }
}
