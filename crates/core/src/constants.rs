//! Technical constants of the simulation. No gameplay value lives here (CLAUDE.md § 7).

use crate::units::Ms;

/// Duration of one simulation step (docs/ARCHITECTURE.md § 3.2, ADR-009).
pub const TICK: Ms = Ms::from_millis(100);

/// Shortest production cycle (GAME_RULES § 0: cycle durations are rounded up, minimum
/// 1 000 ms).
pub const MIN_CYCLE: Ms = Ms::from_millis(1_000);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_is_one_hundred_milliseconds() {
        assert_eq!(TICK, Ms::from_millis(100));
        assert_eq!(TICK.as_millis(), 100);
    }
}
