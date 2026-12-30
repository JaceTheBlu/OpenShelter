//! Game clock: advances the game time by one step.

use crate::constants::TICK;
use crate::systems::TickContext;

/// Advances the game time by one step ([`TICK`]).
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    ctx.state.time += TICK;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::fixture_sim;
    use crate::units::Ms;

    #[test]
    fn one_tick_adds_one_hundred_milliseconds() {
        let mut sim = fixture_sim("valid_single");
        sim.run_system(tick);
        sim.run_system(tick);
        assert_eq!(sim.state().time(), Ms::from_millis(200));
    }
}
