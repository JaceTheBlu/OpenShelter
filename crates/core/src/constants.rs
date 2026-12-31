//! Technical constants of the simulation. No gameplay value lives here (CLAUDE.md § 7).

use crate::units::Ms;

/// Duration of one simulation step (docs/ARCHITECTURE.md § 3.2, ADR-009).
pub const TICK: Ms = Ms::from_millis(100);

/// Period of the morale system: morale moves by 1 point per minute of game time
/// (GAME_RULES § 3.4), so the system runs once a minute (docs/PERFORMANCE.md § 4.4).
pub const MORALE_PERIOD: Ms = Ms::from_seconds(60);

/// Period of the health system (damage, radiation, regeneration): once per second of game
/// time (docs/PERFORMANCE.md § 4.4).
pub const HEALTH_PERIOD: Ms = Ms::from_seconds(1);

/// Period of the combat system (fights against the incidents, whose damages are per
/// second): once per second of game time (docs/PERFORMANCE.md § 4.4).
pub const COMBAT_PERIOD: Ms = Ms::from_seconds(1);

/// Shortest production cycle (GAME_RULES § 0: cycle durations are rounded up, minimum
/// 1 000 ms).
pub const MIN_CYCLE: Ms = Ms::from_millis(1_000);

/// Coarse step of the offline progression: 60 s (GAME_RULES § 8, docs/PERFORMANCE.md § 3).
pub const OFFLINE_STEP: Ms = Ms::from_seconds(60);

/// Longest first or last name a player may give a resident, in characters (GAME_RULES
/// § 9.9).
pub const MAX_NAME_CHARS: usize = 24;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_is_one_hundred_milliseconds() {
        assert_eq!(TICK, Ms::from_millis(100));
        assert_eq!(TICK.as_millis(), 100);
    }
}
