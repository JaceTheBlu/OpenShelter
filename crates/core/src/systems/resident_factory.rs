//! Creation of new residents (GAME_RULES § 3.2, phase 1: common residents only).

use crate::data::Registry;
use crate::ids::ResidentId;
use crate::model::{AptitudeValues, Resident, Sex};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::units::Milli;

/// Lowest base value of an aptitude of a common resident (GAME_RULES § 3.2).
const COMMON_APTITUDE_MIN: u32 = 1;
/// Highest base value of an aptitude of a common resident (GAME_RULES § 3.2).
const COMMON_APTITUDE_MAX: u32 = 3;
/// Level of a new resident (GAME_RULES § 3.2).
const STARTING_LEVEL: u8 = 1;
/// Morale of a new resident (GAME_RULES § 3.2).
const STARTING_MORALE: u8 = 50;
/// Sexes, in the order of the 50/50 draw.
const SEXES: [Sex; 2] = [Sex::Female, Sex::Male];

/// Creates `rules.starting_population` residents, all waiting in the entrance.
pub(crate) fn populate(state: &mut GameState, registry: &Registry, rng: &mut SimRng) {
    for _ in 0..registry.rules().starting_population {
        create(state, registry, rng);
    }
}

/// Creates one common resident and adds it to the shelter.
///
/// Draws, in this order: the sex (50/50), the first name in the list of that sex, the last
/// name, then each aptitude in identifier order, uniformly between 1 and 3 (kept within
/// the bounds of `aptitudes.json`). An empty name list gives an empty name.
pub(crate) fn create(state: &mut GameState, registry: &Registry, rng: &mut SimRng) -> ResidentId {
    let sex = rng.pick(&SEXES).copied().unwrap_or(Sex::Female);
    let names = registry.names();
    let first_names = match sex {
        Sex::Female => &names.female,
        Sex::Male => &names.male,
    };
    let first_name = rng.pick(first_names).cloned().unwrap_or_default();
    let last_name = rng.pick(&names.last).cloned().unwrap_or_default();
    let (low, high) =
        registry
            .aptitude_bounds()
            .map_or((COMMON_APTITUDE_MIN, COMMON_APTITUDE_MAX), |bounds| {
                let low = COMMON_APTITUDE_MIN.max(bounds.base_min);
                (low, COMMON_APTITUDE_MAX.min(bounds.base_max).max(low))
            });
    let aptitudes: AptitudeValues = registry
        .aptitudes()
        .map(|aptitude| (aptitude.id.clone(), draw(rng, low, high)))
        .collect();
    let id = ResidentId(state.next_id());
    let resident = Resident {
        id,
        first_name,
        last_name,
        sex,
        level: STARTING_LEVEL,
        xp: 0,
        aptitudes,
        morale: STARTING_MORALE,
        health: registry.rules().base_max_health,
        radiation: Milli::ZERO,
        room: None,
        health_gained: Milli::ZERO,
    };
    state.add_resident(resident);
    id
}

/// Uniform value in `[low, high]`.
fn draw(rng: &mut SimRng, low: u32, high: u32) -> u32 {
    let value = rng.range(i64::from(low), i64::from(high) + 1);
    u32::try_from(value).unwrap_or(low)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{FIXTURE_SEED, fixture_registry, fixture_sim, id, units};

    #[test]
    fn new_game_creates_the_starting_population_in_the_entrance() {
        let sim = fixture_sim("test_minimal");
        // test_minimal: starting_population 6, after the entrance (1) and the elevator (2).
        let ids: Vec<_> = sim.state().residents().map(Resident::id).collect();
        assert_eq!(ids, (3..=8).map(ResidentId).collect::<Vec<_>>());
        assert_eq!(sim.state().population(), 6);
        assert_eq!(sim.state().max_population_reached(), 6);
        for resident in sim.state().residents() {
            assert_eq!(resident.room(), None);
            assert_eq!(resident.level(), 1);
            assert_eq!(resident.xp(), 0);
            assert_eq!(resident.morale(), 50);
            // base_max_health 100.
            assert_eq!(resident.health(), units(100));
            assert_eq!(resident.radiation(), Milli::ZERO);
        }
    }

    #[test]
    fn residents_are_common_with_names_from_the_pack() {
        let sim = fixture_sim("test_minimal");
        let registry = sim.registry();
        for resident in sim.state().residents() {
            assert_eq!(resident.aptitudes.len(), 7);
            assert!(resident.aptitudes.values().all(|v| (1..=3).contains(v)));
            let first_names = match resident.sex() {
                Sex::Female => &registry.names().female,
                Sex::Male => &registry.names().male,
            };
            assert!(first_names.iter().any(|n| n == resident.first_name()));
            assert!(
                registry
                    .names()
                    .last
                    .iter()
                    .any(|n| n == resident.last_name())
            );
        }
    }

    #[test]
    fn same_seed_gives_the_same_residents() {
        let registry = fixture_registry("test_minimal");
        let generate = || {
            let mut state = GameState::new(&registry).unwrap();
            let mut rng = SimRng::from_seed(FIXTURE_SEED);
            populate(&mut state, &registry, &mut rng);
            state
        };
        assert_eq!(generate(), generate());
        let mut other = GameState::new(&registry).unwrap();
        populate(&mut other, &registry, &mut SimRng::from_seed(7));
        assert_ne!(other, generate());
    }

    #[test]
    fn aptitudes_follow_the_draws_of_the_generator() {
        let registry = fixture_registry("test_minimal");
        let mut state = GameState::new(&registry).unwrap();
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        let resident = create(&mut state, &registry, &mut rng);
        // Same draws, replayed in the documented order: sex, first name, last name,
        // then one value in [1, 3] per aptitude in identifier order.
        let mut replay = SimRng::from_seed(FIXTURE_SEED);
        let sex = *replay.pick(&SEXES).unwrap();
        let first_names = match sex {
            Sex::Female => &registry.names().female,
            Sex::Male => &registry.names().male,
        };
        let first_name = replay.pick(first_names).unwrap().clone();
        let last_name = replay.pick(&registry.names().last).unwrap().clone();
        let expected: Vec<i64> = (0..7).map(|_| replay.range(1, 4)).collect();
        let resident = state.resident(resident).unwrap();
        assert_eq!(resident.sex(), sex);
        assert_eq!(resident.first_name(), first_name);
        assert_eq!(resident.last_name(), last_name);
        let values: Vec<i64> = registry
            .aptitudes()
            .map(|a| i64::from(resident.base_aptitude(&a.id)))
            .collect();
        assert_eq!(values, expected);
        assert_eq!(resident.base_aptitude(&id("test:unknown")), 0);
    }
}
