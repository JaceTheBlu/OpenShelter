//! Arrivals that come from outside (GAME_RULES § 9.5 and § 9.6): the ready radios call a
//! new resident, then the wanderers knock at the door, after `family` (§ 9.10).

use crate::ids::RoomId;
use crate::model::{ArrivalSource, Room, RoomState};
use crate::systems::{TickContext, periods_crossed, production, resident_factory};
use crate::units::Ms;

/// The ready radios recruit, by identifier, then the wanderers are checked.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    recruit(ctx);
    wanderers(ctx);
}

/// Checks due during the `step` ending at `now`: the multiples of `period` in that step
/// that are strictly after the `grace` delay.
fn due_checks(now: Ms, step: Ms, period: Ms, grace: Ms) -> u64 {
    let after_grace = now.checked_sub(grace).unwrap_or(Ms::ZERO);
    periods_crossed(now, step.min(after_grace), period)
}

/// At each `wanderer_check_interval` after `incident_grace`, if there is room and no raid
/// is in progress, a draw of `wanderer_chance` brings a wanderer of a rarity drawn in
/// `wanderer_rarity`. Without room or during a raid nothing is drawn.
fn wanderers(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let Some(rules) = &registry.rules().recruitment else {
        return;
    };
    let checks = due_checks(
        ctx.state.time,
        ctx.step,
        rules.wanderer_check_interval,
        registry.rules().incident_grace,
    );
    for _ in 0..checks {
        let raid = ctx
            .state
            .incidents()
            .any(|(_, incident)| incident.raid().is_some());
        if raid || ctx.state.population() >= ctx.state.population_capacity() {
            return;
        }
        if !ctx.rng.roll_bp(rules.wanderer_chance) {
            continue;
        }
        let rarity = resident_factory::pick_rarity(registry, ctx.rng, &rules.wanderer_rarity);
        resident_factory::arrive(
            ctx.state,
            registry,
            ctx.rng,
            ctx.events,
            ArrivalSource::Wanderer,
            rarity,
            None,
        );
    }
}

/// Each ready radio that is not paused (`production::pause`, Q-080) calls a resident while
/// there is room, then starts a new cycle; the others wait.
fn recruit(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    // The state first: it spares a search in the registry at every step.
    let waiting = |room: &Room| {
        room.state() == RoomState::Ready && production::pause(ctx.state, registry, room).is_none()
    };
    let radio = |room: &&Room| {
        room.state() == RoomState::Ready
            && registry
                .room(room.def())
                .is_some_and(|def| def.recruitment.is_some())
    };
    // Offline the radios are known: the other rooms are not looked at.
    let ready: Vec<RoomId> = match ctx.steady.as_deref() {
        Some(steady) => steady
            .rooms
            .iter()
            .filter(|kept| kept.facts.radio)
            .filter_map(|kept| ctx.state.room(kept.id))
            .filter(|room| waiting(room))
            .map(Room::id)
            .collect(),
        None => ctx
            .state
            .rooms()
            .filter(radio)
            .filter(|room| waiting(room))
            .map(Room::id)
            .collect(),
    };
    for room in ready {
        // No draw of rarity without a free place.
        if ctx.state.population() >= ctx.state.population_capacity() {
            return;
        }
        let rarity = registry.rules().recruitment.as_ref().and_then(|rules| {
            resident_factory::pick_rarity(registry, ctx.rng, &rules.radio_rarity)
        });
        let arrived = resident_factory::arrive(
            ctx.state,
            registry,
            ctx.rng,
            ctx.events,
            ArrivalSource::Radio,
            rarity,
            None,
        );
        if arrived.is_none() {
            return;
        }
        let cycle = ctx
            .state
            .room(room)
            .and_then(|instance| production::current_cycle(ctx.state, registry, instance));
        if let (Some(cycle), Some(instance)) = (cycle, ctx.state.rooms.get_mut(&room)) {
            instance.state = RoomState::Producing {
                elapsed: Ms::ZERO,
                cycle,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::ResidentId;
    use crate::queries::{CycleStatus, cycle_preview, cycle_status};
    use crate::simulation::Simulation;
    use crate::systems::morale;
    use crate::test_support::{fixture_sim, id};

    /// The radio built by the tests.
    const RADIO: RoomId = RoomId(9);

    /// Gives `resident` charm `charm`, its best aptitude, at the morale 82 it keeps in a
    /// radio of level 1 (50 + 10 assigned + 20 best aptitude + 2 radio), and puts it in
    /// `room`.
    fn work(sim: &mut Simulation, resident: u32, charm: u32, room: RoomId) {
        let aptitudes: Vec<_> = sim.registry().aptitudes().map(|a| a.id.clone()).collect();
        let person = sim
            .state_mut()
            .residents
            .get_mut(&ResidentId(resident))
            .unwrap();
        for aptitude in aptitudes {
            person.aptitudes.insert(aptitude, 1);
        }
        person.aptitudes.insert(id("test:charm"), charm);
        person.morale = 82;
        sim.state_mut().assign(ResidentId(resident), Some(room));
    }

    fn build_radio(sim: &mut Simulation, column: u8) {
        sim.apply(Command::BuildRoom {
            def: id("test:radio"),
            floor: 0,
            column,
        })
        .unwrap();
    }

    /// `test_minimal` with a radio and residents 3 (charm 3) and 4 (charm 5) in it.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        build_radio(&mut sim, 4);
        work(&mut sim, 3, 3, RADIO);
        work(&mut sim, 4, 5, RADIO);
        sim.drain_events();
        sim
    }

    fn state_of(sim: &Simulation) -> RoomState {
        sim.state().room(RADIO).unwrap().state()
    }

    fn arrivals(events: &[SimEvent]) -> Vec<ResidentId> {
        events
            .iter()
            .filter_map(|event| match event {
                SimEvent::ResidentArrived {
                    resident,
                    source: ArrivalSource::Radio,
                } => Some(*resident),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_radio_cycle_follows_the_formula_and_ends_with_an_arrival() {
        let mut sim = sim();
        // Morale 82: factor 5 000 + 82 × 50 = 9 100; charm 3 + 5 = 8, weight 10:
        // 80 × 9 100 / 10 000 = 72.8 → 72; 600 000 × 100 / 172 = 348 837.2 → 348 838 ms.
        sim.advance(Ms::from_millis(348_800));
        assert_eq!(
            state_of(&sim),
            RoomState::Producing {
                elapsed: Ms::from_millis(348_800),
                cycle: Ms::from_millis(348_838)
            }
        );
        sim.drain_events();
        sim.advance(Ms::from_millis(100));
        let events = sim.drain_events();
        assert_eq!(events[0], SimEvent::RoomReady { room: RADIO });
        let arrived = arrivals(&events);
        assert_eq!(arrived.len(), 1);
        assert_eq!(sim.state().population(), 7);
        assert_eq!(sim.state().max_population_reached(), 7);
        // The newcomer has the aptitudes of its rarity, drawn in `radio_rarity`.
        let person = sim.state().resident(arrived[0]).unwrap();
        let rarity = sim.registry().rarity(person.rarity().unwrap()).unwrap();
        let range = rarity.aptitude_min..=rarity.aptitude_max;
        assert!(person.aptitudes.values().all(|v| range.contains(v)));
        assert_eq!(person.room(), None);
        assert_eq!(
            state_of(&sim),
            RoomState::Producing {
                elapsed: Ms::ZERO,
                cycle: Ms::from_millis(348_838)
            }
        );
    }

    /// Fills the shelter up to `population` with copies of resident 8.
    fn fill(sim: &mut Simulation, population: u32) {
        let model = sim.state().resident(ResidentId(8)).unwrap().clone();
        while sim.state().population() < population {
            let mut resident = model.clone();
            resident.id = ResidentId(sim.state_mut().next_id());
            sim.state_mut().add_resident(resident);
        }
    }

    fn set_ready(sim: &mut Simulation) {
        sim.state_mut().rooms.get_mut(&RADIO).unwrap().state = RoomState::Ready;
    }

    #[test]
    fn a_ready_radio_without_room_waits_and_recruits_as_soon_as_there_is_room() {
        let mut sim = sim();
        fill(&mut sim, 8);
        set_ready(&mut sim);
        let rng = sim.rng().clone();
        sim.advance(Ms::from_seconds(60));
        assert_eq!(state_of(&sim), RoomState::Ready);
        assert_eq!(arrivals(&sim.drain_events()), []);
        // No draw of rarity while waiting.
        assert_eq!(sim.rng(), &rng);
        assert_eq!(
            cycle_status(sim.state(), sim.registry(), RADIO),
            Some(CycleStatus::Ready)
        );
        sim.state_mut().remove_resident(ResidentId(8));
        sim.advance(Ms::from_millis(100));
        assert_eq!(arrivals(&sim.drain_events()).len(), 1);
    }

    #[test]
    fn a_paused_radio_does_not_recruit() {
        let mut sim = sim();
        set_ready(&mut sim);
        sim.state_mut().assign(ResidentId(3), None);
        sim.state_mut().assign(ResidentId(4), None);
        sim.advance(Ms::from_seconds(1));
        assert_eq!(state_of(&sim), RoomState::Ready);
        assert_eq!(sim.state().population(), 6);
        assert_eq!(
            cycle_status(sim.state(), sim.registry(), RADIO),
            Some(CycleStatus::Ready)
        );
    }

    #[test]
    fn the_cycle_of_a_radio_can_be_previewed() {
        let sim = sim();
        // With resident 5 (charm 1 to 3) added, the cycle is shorter than 348 838 ms.
        let preview = cycle_preview(sim.state(), sim.registry(), RADIO, ResidentId(5));
        assert!(preview.unwrap() < Ms::from_millis(348_838));
    }

    #[test]
    fn a_radio_cannot_be_collected_nor_rushed() {
        let mut sim = sim();
        for ready in [false, true] {
            if ready {
                set_ready(&mut sim);
            } else {
                sim.advance(Ms::from_seconds(1));
            }
            let error = sim.apply(Command::Collect { room: RADIO }).unwrap_err();
            assert_eq!(error, CommandError::NotCollectable { room: RADIO });
            assert_eq!(error.code(), "not_collectable");
            let error = sim.apply(Command::Rush { room: RADIO }).unwrap_err();
            assert_eq!(error, CommandError::NotRushable { room: RADIO });
        }
    }

    /// Morale targeted by resident 6, unassigned: 50 + the radio bonus.
    fn bonus(sim: &Simulation) -> u8 {
        let resident = sim.state().resident(ResidentId(6)).unwrap();
        morale::target(sim.state(), sim.registry(), resident) - 50
    }

    #[test]
    fn the_radios_raise_the_morale_of_everyone_up_to_the_cap() {
        let mut sim = sim();
        // Level 1, 1 module: 2.
        assert_eq!(bonus(&sim), 2);
        // A kitchen between the two radios keeps them apart.
        sim.apply(Command::BuildRoom {
            def: id("test:kitchen"),
            floor: 0,
            column: 7,
        })
        .unwrap();
        build_radio(&mut sim, 10);
        // Level 3, 1 module (4), and level 1, 1 module (2) with a resident in it.
        let second = RoomId(11);
        sim.state_mut().rooms.get_mut(&RADIO).unwrap().level = 3;
        sim.state_mut().rooms.get_mut(&second).unwrap().modules = 1;
        // An empty radio gives nothing.
        assert_eq!(bonus(&sim), 4);
        sim.state_mut().assign(ResidentId(5), Some(second));
        assert_eq!(bonus(&sim), 6);
        // 4 × 2 modules + 2 = 10, the cap; 4 × 3 + 2 = 14, capped.
        sim.state_mut().rooms.get_mut(&RADIO).unwrap().modules = 3;
        assert_eq!(bonus(&sim), 10);
        // A disabled radio gives nothing.
        sim.state_mut().rooms.get_mut(&RADIO).unwrap().powered = false;
        assert_eq!(bonus(&sim), 2);
        sim.state_mut().rooms.get_mut(&RADIO).unwrap().powered = true;
        // Nor does a radio with an incident (the shelter also loses 10 to the incident).
        sim.apply(Command::TestStartIncident {
            room: RADIO,
            incident: id("test:fire"),
        })
        .unwrap();
        let resident = sim.state().resident(ResidentId(6)).unwrap();
        assert_eq!(
            morale::target(sim.state(), sim.registry(), resident),
            50 - 10 + 2
        );
    }

    #[test]
    fn the_radio_recruits_offline() {
        let mut sim = sim();
        // 10 min offline: one cycle of about 6 min, the next one not finished.
        let report = sim.catch_up(Ms::from_seconds(600));
        assert_eq!(report.arrivals.get(&ArrivalSource::Radio), Some(&1));
        assert_eq!(sim.state().population(), 7);
    }

    /// Residents who wandered in, from the pending events.
    fn wanderers(sim: &mut Simulation) -> usize {
        sim.drain_events()
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    SimEvent::ResidentArrived {
                        source: ArrivalSource::Wanderer,
                        ..
                    }
                )
            })
            .count()
    }

    /// Checks at which the draws of a new game of `test_minimal` (seed 42) succeed, over
    /// `checks` checks, replaying the draws of the generator: chance, then rarity, then
    /// the draws of the resident.
    fn replay(sim: &Simulation, checks: u32) -> u32 {
        let rules = sim.registry().rules().recruitment.clone().unwrap();
        let mut rng = sim.rng().clone();
        let mut state = sim.state().clone();
        let mut arrived = 0;
        for _ in 0..checks {
            if state.population() >= state.population_capacity() {
                break;
            }
            if !rng.roll_bp(rules.wanderer_chance) {
                continue;
            }
            let rarity =
                resident_factory::pick_rarity(sim.registry(), &mut rng, &rules.wanderer_rarity);
            resident_factory::arrive(
                &mut state,
                sim.registry(),
                &mut rng,
                &mut Vec::new(),
                ArrivalSource::Wanderer,
                rarity,
                None,
            );
            arrived += 1;
        }
        arrived
    }

    #[test]
    fn wanderers_arrive_at_the_checks_while_there_is_room() {
        let mut sim = fixture_sim("test_minimal");
        // Room for more than the arrivals of 24 checks of 20 %.
        sim.state_mut().cache.population_capacity = 100;
        let expected = replay(&sim, 24);
        assert!(expected > 0);
        // The 24 checks, alone: the other systems draw nothing.
        for check in 1..=24 {
            sim.state_mut().time = Ms::from_seconds(2_400) * check;
            sim.run_system(tick);
        }
        assert_eq!(wanderers(&mut sim), usize::try_from(expected).unwrap());
        assert_eq!(sim.state().population(), 6 + expected);
    }

    #[test]
    fn offline_checks_are_as_many_as_online() {
        let mut sim = fixture_sim("test_minimal");
        sim.state_mut().cache.population_capacity = 100;
        let expected = replay(&sim, 24);
        let report = sim.catch_up(Ms::from_seconds(57_600));
        assert_eq!(
            report.arrivals.get(&ArrivalSource::Wanderer),
            Some(&expected)
        );
    }

    #[test]
    fn no_check_draws_without_room_during_the_grace_or_a_raid() {
        // Full shelter: no draw at all (offline, nothing else draws either).
        let mut sim = fixture_sim("test_minimal");
        fill(&mut sim, 8);
        let rng = sim.rng().clone();
        sim.catch_up(Ms::from_seconds(9_600));
        assert_eq!(sim.rng(), &rng);
        assert_eq!(wanderers(&mut sim), 0);
        // A raid at the door (frozen offline): no draw either.
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::TestStartIncident {
            room: RoomId(1),
            incident: id("test:raiders"),
        })
        .unwrap();
        let rng = sim.rng().clone();
        sim.catch_up(Ms::from_seconds(9_600));
        assert_eq!(sim.rng(), &rng);
        assert_eq!(sim.state().population(), 6);
    }

    #[test]
    fn the_first_check_is_strictly_after_the_grace_delay() {
        let (grace, tick) = (Ms::from_seconds(600), Ms::from_millis(100));
        // A check at the very end of the grace delay does not count; the next one does.
        assert_eq!(due_checks(grace, tick, grace, grace), 0);
        assert_eq!(due_checks(grace, grace, grace, grace), 0);
        assert_eq!(due_checks(grace * 2, tick, grace, grace), 1);
        // A coarse step over both: only the second one.
        assert_eq!(due_checks(grace * 2, grace * 2, grace, grace), 1);
        // Without grace, both.
        assert_eq!(due_checks(grace * 2, grace * 2, grace, Ms::ZERO), 2);
    }
}
