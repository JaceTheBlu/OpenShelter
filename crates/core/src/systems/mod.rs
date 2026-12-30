//! The rule systems, run in a fixed order at each step (docs/ARCHITECTURE.md § 3.3).
//!
//! A system is a module with a free `tick` function. It keeps no state of its own:
//! everything lives in `GameState`.

use crate::data::Registry;
use crate::events::SimEvent;
use crate::rng::SimRng;
use crate::state::GameState;

mod time;

/// What a system or a command can read and change during one step.
// `registry` and `rng` are read by the systems of phase 1 (T1.x); only `time` exists yet.
#[allow(dead_code)]
pub(crate) struct TickContext<'a> {
    /// State of the game.
    pub state: &'a mut GameState,
    /// Loaded content.
    pub registry: &'a Registry,
    /// The only random generator.
    pub rng: &'a mut SimRng,
    /// Events produced during the step.
    pub events: &'a mut Vec<SimEvent>,
}

/// Runs one step: every system, in the order of docs/ARCHITECTURE.md § 3.3.
///
/// Only the systems that exist are called; the next ones take their place in the order.
pub(crate) fn run_step(ctx: &mut TickContext<'_>) {
    time::tick(ctx);
}
