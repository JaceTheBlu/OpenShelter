//! Experience, levels and health per level (GAME_RULES § 9.1). No `tick`: every gain of
//! experience goes through [`grant_xp`] (§ 9.0), called by the commands and the systems.

use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::events::SimEvent;
use crate::ids::{ResidentId, RoomId};
use crate::model::Resident;
use crate::state::GameState;
use crate::systems::{health, pets};

/// Gives `amount` experience points to `resident`, then raises its level as long as its
/// experience reaches the next threshold, with a `ResidentLeveledUp` per level.
///
/// Nothing happens for a child or at the highest level. Without `rules.progression`, the experience only
/// adds up (phase 1). Unknown residents are ignored.
pub(crate) fn grant_xp(
    state: &mut GameState,
    registry: &Registry,
    events: &mut Vec<SimEvent>,
    resident: ResidentId,
    amount: u32,
) {
    let Some(person) = state.residents.get_mut(&resident) else {
        return;
    };
    if !person.is_adult() {
        return;
    }
    let amount = pets::multiplied_count(amount, pets::value(person, PetBonus::XpGain));
    let Some(progression) = &registry.rules().progression else {
        person.xp = person.xp.saturating_add(amount);
        return;
    };
    if person.level >= progression.max_level {
        return;
    }
    person.xp = person.xp.saturating_add(amount);
    while person.level < progression.max_level {
        let next = person.level.saturating_add(1);
        if progression.threshold(next).is_none_or(|xp| person.xp < xp) {
            break;
        }
        person.level = next;
        level_up(registry, person);
        events.push(SimEvent::ResidentLeveledUp {
            resident,
            level: next,
        });
    }
}

/// Gives `amount` experience points to each resident of `room`, by identifier.
pub(crate) fn grant_room_xp(
    state: &mut GameState,
    registry: &Registry,
    events: &mut Vec<SimEvent>,
    room: RoomId,
    amount: u32,
) {
    let Some(instance) = state.rooms.get(&room) else {
        return;
    };
    // Copied only to release the borrow of the room.
    let residents: Vec<ResidentId> = instance.residents.iter().copied().collect();
    for resident in residents {
        grant_xp(state, registry, events, resident, amount);
    }
}

/// Health of one new level (GAME_RULES § 9.1): `health_per_level_base + effective aptitude ×
/// health_per_level_per_aptitude` added to the maximum health, then the resident is healed.
fn level_up(registry: &Registry, resident: &mut Resident) {
    let Some(progression) = &registry.rules().progression else {
        return;
    };
    let value = registry.aptitude_bounds().map_or(0, |bounds| {
        resident.effective_aptitude(&progression.health_aptitude, bounds)
    });
    let gain = progression.health_per_level_base
        + progression.health_per_level_per_aptitude * i64::from(value);
    let gain = pets::multiplied(gain, pets::value(resident, PetBonus::MaxHealth));
    resident.health_gained += gain;
    resident.health = health::effective_max_health(registry, resident);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::model::RoomState;
    use crate::queries::{resident_max_health, xp_progress};
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Milli, Ms};

    /// `test_minimal` with resident 3: stamina 3, health 50.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        let person = resident(&mut sim, 3);
        person.aptitudes.insert(id("test:stamina"), 3);
        person.health = units(50);
        sim
    }

    fn resident(sim: &mut Simulation, resident: u32) -> &mut Resident {
        sim.state_mut()
            .residents
            .get_mut(&ResidentId(resident))
            .unwrap()
    }

    fn person(sim: &Simulation, resident: u32) -> &Resident {
        sim.state().resident(ResidentId(resident)).unwrap()
    }

    fn grant(sim: &mut Simulation, resident: u32, amount: u32) -> Vec<SimEvent> {
        sim.drain_events();
        let registry = sim.registry().clone();
        let mut events = Vec::new();
        grant_xp(
            sim.state_mut(),
            &registry,
            &mut events,
            ResidentId(resident),
            amount,
        );
        events
    }

    fn leveled(resident: u32, level: u8) -> SimEvent {
        SimEvent::ResidentLeveledUp {
            resident: ResidentId(resident),
            level,
        }
    }

    #[test]
    fn reaching_a_threshold_raises_the_level_and_heals() {
        let mut sim = sim();
        // seuil(2) = 100: nothing at 99.
        assert_eq!(grant(&mut sim, 3, 99), []);
        assert_eq!(person(&sim, 3).level(), 1);
        assert_eq!(grant(&mut sim, 3, 1), [leveled(3, 2)]);
        let person = person(&sim, 3);
        assert_eq!((person.level(), person.xp()), (2, 100));
        // 2 + 3 × 0.5 = 3.5 more: maximum 103.5, healed.
        assert_eq!(person.health_gained(), Milli::from_millis(3_500));
        assert_eq!(person.health(), Milli::from_millis(103_500));
        assert_eq!(
            resident_max_health(sim.state(), sim.registry(), ResidentId(3)),
            Some(Milli::from_millis(103_500))
        );
    }

    #[test]
    fn one_gain_may_raise_several_levels() {
        let mut sim = sim();
        // seuil(3) = 266, seuil(4) = 266 + 244 = 510.
        assert_eq!(grant(&mut sim, 3, 300), [leveled(3, 2), leveled(3, 3)]);
        assert_eq!(person(&sim, 3).health_gained(), units(7));
        assert_eq!(person(&sim, 3).health(), units(107));
    }

    #[test]
    fn radiation_stays_below_the_healed_health() {
        let mut sim = sim();
        resident(&mut sim, 3).radiation = units(10);
        grant(&mut sim, 3, 100);
        // Maximum 103.5 − 10 radiation = 93.5.
        assert_eq!(person(&sim, 3).health(), Milli::from_millis(93_500));
    }

    #[test]
    fn health_uses_the_effective_aptitude_of_the_moment() {
        let mut sim = sim();
        // Base 12 is bounded to base_max 10: 2 + 10 × 0.5 = 7.
        resident(&mut sim, 3)
            .aptitudes
            .insert(id("test:stamina"), 12);
        grant(&mut sim, 3, 100);
        assert_eq!(person(&sim, 3).health_gained(), units(7));
        // The next level with stamina 1: + 2.5.
        resident(&mut sim, 3)
            .aptitudes
            .insert(id("test:stamina"), 1);
        grant(&mut sim, 3, 166);
        assert_eq!(person(&sim, 3).health_gained(), Milli::from_millis(9_500));
    }

    #[test]
    fn nothing_is_gained_at_the_highest_level() {
        let mut sim = sim();
        // seuil(50) = 303 604 (GAME_RULES § 9.1).
        assert_eq!(grant(&mut sim, 3, 303_604).len(), 49);
        assert_eq!(person(&sim, 3).level(), 50);
        // 49 × 3.5 = 171.5.
        assert_eq!(person(&sim, 3).health_gained(), Milli::from_millis(171_500));
        assert_eq!(grant(&mut sim, 3, 10), []);
        assert_eq!(person(&sim, 3).xp(), 303_604);
    }

    #[test]
    fn without_progression_experience_only_adds_up() {
        let mut sim = fixture_sim("valid_single");
        let first = sim.state().residents().next().unwrap().id().0;
        let health = person(&sim, first).health();
        assert_eq!(grant(&mut sim, first, 100_000), []);
        assert_eq!(person(&sim, first).level(), 1);
        assert_eq!(person(&sim, first).xp(), 100_000);
        assert_eq!(person(&sim, first).health(), health);
        assert_eq!(
            xp_progress(sim.state(), sim.registry(), ResidentId(first)),
            None
        );
    }

    #[test]
    fn progress_gives_the_thresholds_of_the_level() {
        let mut sim = sim();
        grant(&mut sim, 3, 150);
        let progress = xp_progress(sim.state(), sim.registry(), ResidentId(3)).unwrap();
        assert_eq!(
            (progress.level, progress.xp, progress.current, progress.next),
            (2, 150, 100, Some(266))
        );
        grant(&mut sim, 3, 303_604);
        let progress = xp_progress(sim.state(), sim.registry(), ResidentId(3)).unwrap();
        assert_eq!((progress.current, progress.next), (303_604, None));
        assert_eq!(
            xp_progress(sim.state(), sim.registry(), ResidentId(99)),
            None
        );
    }

    #[test]
    fn a_collection_and_a_rush_grant_experience_through_the_levels() {
        let mut sim = sim();
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        // xp_per_collect 10: 90 + 10 = 100.
        resident(&mut sim, 3).xp = 90;
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Ready;
        sim.drain_events();
        sim.apply(Command::Collect { room: RoomId(9) }).unwrap();
        assert!(sim.drain_events().contains(&leveled(3, 2)));
        // xp_per_rush 25: 250 + 25 = 275 ≥ 266. Rushes until one succeeds.
        resident(&mut sim, 3).xp = 250;
        for _ in 0..50 {
            let room = sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap();
            room.state = RoomState::Producing {
                elapsed: Ms::ZERO,
                cycle: Ms::from_seconds(30),
            };
            room.rushes.clear();
            sim.state_mut().incidents.clear();
            sim.apply(Command::Rush { room: RoomId(9) }).unwrap();
            if person(&sim, 3).level() == 3 {
                break;
            }
        }
        assert!(sim.drain_events().contains(&leveled(3, 3)));
    }

    #[test]
    fn a_resolved_incident_grants_experience_through_the_levels() {
        let mut sim = sim();
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(1)),
        })
        .unwrap();
        resident(&mut sim, 3).health = units(100);
        resident(&mut sim, 3).xp = 90;
        sim.apply(Command::TestStartIncident {
            room: RoomId(1),
            incident: id("test:fire"),
        })
        .unwrap();
        sim.state_mut()
            .incidents
            .get_mut(&RoomId(1))
            .unwrap()
            .health = Milli::from_millis(1);
        sim.drain_events();
        sim.advance(Ms::from_seconds(1));
        // xp_reward of the fire: 20.
        assert!(sim.drain_events().contains(&leveled(3, 2)));
    }

    #[test]
    fn offline_experience_raises_the_levels_at_the_end() {
        let mut sim = sim();
        sim.apply(Command::BuildRoom {
            def: id("test:kitchen"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        resident(&mut sim, 3).xp = 90;
        sim.drain_events();
        sim.catch_up(Ms::from_seconds(120));
        assert!(person(&sim, 3).level() >= 2);
        assert!(person(&sim, 3).health_gained() >= Milli::from_millis(3_500));
        // The events of the offline progression are not kept.
        assert_eq!(sim.drain_events(), []);
    }
}
