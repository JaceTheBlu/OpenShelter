//! Couples (GAME_RULES § 9.4): in each housing room, at most one courtship between an
//! unrelated woman and man, which ends in the bond of a couple. No draw.

use crate::data::Registry;
use crate::data::defs::{FamilyDef, RoomCategory};
use crate::events::SimEvent;
use crate::ids::{ResidentId, RoomId};
use crate::model::{Bond, Courtship, Resident, Sex};
use crate::state::GameState;
use crate::systems::{TickContext, production};
use crate::units::Ms;

/// Progress of a finished courtship: 100 % in basis points × milliseconds.
const COURTSHIP_GOAL: u64 = 10_000 * 1_000;

/// Ends the expired bonds, then advances the courtship of every housing room.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let Some(family) = &ctx.registry.rules().family else {
        return;
    };
    end_bonds(ctx.state);
    drop_broken_courtships(ctx.state, ctx.registry);
    let rooms: Vec<RoomId> = ctx
        .state
        .rooms()
        .filter(|room| !room.residents().is_empty())
        .map(crate::model::Room::id)
        .collect();
    for room in rooms {
        if is_active_housing(ctx.state, ctx.registry, room) {
            court(ctx, family, room);
        }
    }
}

/// Removes the bonds that reached their end, without event.
fn end_bonds(state: &mut GameState) {
    let now = state.time;
    for resident in state.residents.values_mut() {
        if resident.bond.is_some_and(|bond| now >= bond.until) {
            resident.bond = None;
        }
    }
}

/// True for a resident who can court (GAME_RULES § 9.4).
fn is_candidate(resident: &Resident) -> bool {
    resident.is_adult() && resident.bond.is_none()
}

/// True if one resident is a parent of the other or if they share a parent.
pub(crate) fn are_related(a: &Resident, b: &Resident) -> bool {
    let parents = |resident: &Resident| resident.parents.map(|(mother, father)| [mother, father]);
    let is_parent = |parent: &Resident, child: &Resident| {
        parents(child).is_some_and(|ids| ids.contains(&parent.id))
    };
    let siblings = match (parents(a), parents(b)) {
        (Some(of_a), Some(of_b)) => of_a.iter().any(|parent| of_b.contains(parent)),
        _ => false,
    };
    is_parent(a, b) || is_parent(b, a) || siblings
}

/// Forgets the courtships whose room is gone or whose two residents are no longer both
/// candidates of that room.
fn drop_broken_courtships(state: &mut GameState, registry: &Registry) {
    let rooms = &state.rooms;
    let residents = &state.residents;
    state.courtships.retain(|room, courtship| {
        rooms.get(room).is_some_and(|instance| {
            registry
                .room(instance.def())
                .is_some_and(|def| def.category == RoomCategory::Housing)
                && [courtship.female, courtship.male].iter().all(|id| {
                    instance.residents().contains(id) && residents.get(id).is_some_and(is_candidate)
                })
        })
    });
}

/// True for a powered housing room without blocking incident.
fn is_active_housing(state: &GameState, registry: &Registry, room: RoomId) -> bool {
    state.room(room).is_some_and(|instance| {
        instance.is_powered()
            && registry
                .room(instance.def())
                .is_some_and(|def| def.category == RoomCategory::Housing)
    }) && !production::is_blocked_by_incident(state, registry, room)
}

/// The next couple of `room`: the woman of smallest identifier who has an unrelated man,
/// with the unrelated man of smallest identifier.
fn choose(state: &GameState, room: RoomId) -> Option<(ResidentId, ResidentId)> {
    let candidates = || {
        state
            .room(room)
            .into_iter()
            .flat_map(|instance| instance.residents().iter())
            .filter_map(|id| state.resident(*id))
            .filter(|resident| is_candidate(resident))
    };
    candidates()
        .filter(|woman| woman.sex == Sex::Female)
        .find_map(|woman| {
            candidates()
                .find(|man| man.sex == Sex::Male && !are_related(woman, man))
                .map(|man| (woman.id, man.id))
        })
}

/// Speed of a courtship in basis points per second (GAME_RULES § 9.4).
fn speed(registry: &Registry, family: &FamilyDef, couple: [&Resident; 2]) -> u64 {
    let charm: u64 = couple
        .iter()
        .map(|resident| {
            registry.aptitude_bounds().map_or(0, |bounds| {
                u64::from(resident.effective_aptitude(&family.courtship_aptitude, bounds))
            })
        })
        .sum();
    u64::from(family.courtship_base.as_bp())
        + charm * u64::from(family.courtship_per_aptitude.as_bp())
}

/// One step of the courtship of `room`, chosen first if the room has none.
fn court(ctx: &mut TickContext<'_>, family: &FamilyDef, room: RoomId) {
    let state = &mut *ctx.state;
    let new = |(female, male)| Courtship {
        female,
        male,
        progress: 0,
    };
    let current = state.courtships.get(&room).copied();
    let Some(mut courtship) = current.or_else(|| choose(state, room).map(new)) else {
        return;
    };
    let (Some(female), Some(male)) = (
        state.residents.get(&courtship.female),
        state.residents.get(&courtship.male),
    ) else {
        return;
    };
    let rate = speed(ctx.registry, family, [female, male]);
    courtship.progress = courtship
        .progress
        .saturating_add(rate.saturating_mul(ctx.step.as_millis()));
    if courtship.progress < COURTSHIP_GOAL {
        state.courtships.insert(room, courtship);
        return;
    }
    state.courtships.remove(&room);
    let until = state.time + family.couple_bond;
    form_couple(ctx, room, courtship, until);
}

/// Bonds the two residents of a finished courtship.
fn form_couple(ctx: &mut TickContext<'_>, room: RoomId, courtship: Courtship, until: Ms) {
    let Courtship { female, male, .. } = courtship;
    for (resident, partner) in [(female, male), (male, female)] {
        if let Some(person) = ctx.state.residents.get_mut(&resident) {
            person.bond = Some(Bond { partner, until });
        }
    }
    ctx.events
        .push(SimEvent::CoupleFormed { room, female, male });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::constants::TICK;
    use crate::model::Stage;
    use crate::simulation::Simulation;
    use crate::systems::morale;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::Milli;

    /// The dormitory built by the tests.
    const DORMITORY: RoomId = RoomId(9);

    /// `test_minimal` with a dormitory and nobody in it; every resident has charm 2.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:dormitory"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        for resident in sim.state_mut().residents.values_mut() {
            resident.aptitudes.insert(id("test:charm"), 2);
        }
        sim.drain_events();
        sim
    }

    fn resident(sim: &mut Simulation, resident: u32) -> &mut Resident {
        sim.state_mut()
            .residents
            .get_mut(&ResidentId(resident))
            .unwrap()
    }

    /// Makes residents `first`… of the given sexes and puts them in the dormitory.
    fn move_in(sim: &mut Simulation, residents: &[(u32, Sex)]) {
        for &(id, sex) in residents {
            resident(sim, id).sex = sex;
            sim.state_mut().assign(ResidentId(id), Some(DORMITORY));
        }
    }

    fn couple(sim: &Simulation) -> Option<(u32, u32)> {
        sim.state()
            .courtship(DORMITORY)
            .map(|courtship| (courtship.female.0, courtship.male.0))
    }

    fn formed(events: &[SimEvent]) -> Vec<(u32, u32)> {
        events
            .iter()
            .filter_map(|event| match event {
                SimEvent::CoupleFormed { female, male, .. } => Some((female.0, male.0)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_smallest_identifiers_court_and_form_a_couple_at_the_speed_of_their_charm() {
        let mut sim = sim();
        move_in(
            &mut sim,
            &[
                (3, Sex::Male),
                (4, Sex::Female),
                (5, Sex::Male),
                (6, Sex::Female),
            ],
        );
        // 20 + (2 + 2) × 6 = 44 bp/s: 4 400 per step of 100 ms, 2 273 steps for
        // 10 000 000, that is 227 300 ms.
        sim.advance(Ms::from_millis(227_200));
        assert_eq!(couple(&sim), Some((4, 3)));
        assert_eq!(formed(&sim.drain_events()), []);
        sim.advance(TICK);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::CoupleFormed {
                room: DORMITORY,
                female: ResidentId(4),
                male: ResidentId(3)
            }]
        );
        // Bond of 21 600 s for both.
        let until = Ms::from_millis(227_300 + 21_600_000);
        for (one, other) in [(3, 4), (4, 3)] {
            assert_eq!(
                sim.state().resident(ResidentId(one)).unwrap().bond(),
                Some(Bond {
                    partner: ResidentId(other),
                    until
                })
            );
        }
        // The two others court next.
        sim.advance(TICK);
        assert_eq!(couple(&sim), Some((6, 5)));
    }

    #[test]
    fn related_residents_do_not_court() {
        let (mother, son) = (3, 4);
        let mut sim = sim();
        move_in(&mut sim, &[(mother, Sex::Female), (son, Sex::Male)]);
        resident(&mut sim, son).parents = Some((ResidentId(mother), ResidentId(8)));
        sim.advance(TICK);
        assert_eq!(couple(&sim), None);

        // Brother and sister, then half brother and half sister (same father).
        for parents in [(100, 101), (102, 101)] {
            resident(&mut sim, mother).parents = Some((ResidentId(100), ResidentId(101)));
            resident(&mut sim, son).parents = Some((ResidentId(parents.0), ResidentId(parents.1)));
            sim.advance(TICK);
            assert_eq!(couple(&sim), None);
        }
        // An unrelated man arrives: the woman courts him, not her brother.
        move_in(&mut sim, &[(5, Sex::Male)]);
        sim.advance(TICK);
        assert_eq!(couple(&sim), Some((3, 5)));
    }

    #[test]
    fn the_woman_of_smallest_identifier_without_a_partner_is_skipped() {
        let mut sim = sim();
        move_in(
            &mut sim,
            &[(3, Sex::Female), (4, Sex::Male), (5, Sex::Female)],
        );
        resident(&mut sim, 4).parents = Some((ResidentId(3), ResidentId(8)));
        sim.advance(TICK);
        assert_eq!(couple(&sim), Some((5, 4)));
    }

    #[test]
    fn a_disabled_room_or_an_incident_pauses_the_courtship() {
        let mut sim = sim();
        move_in(&mut sim, &[(3, Sex::Female), (4, Sex::Male)]);
        sim.advance(TICK);
        let progress = |sim: &Simulation| sim.state().courtship(DORMITORY).unwrap().progress;
        assert_eq!(progress(&sim), 4_400);
        sim.state_mut().rooms.get_mut(&DORMITORY).unwrap().powered = false;
        let registry = sim.registry().clone();
        let mut rng = crate::rng::SimRng::from_seed(1);
        let mut events = Vec::new();
        let mut run = |sim: &mut Simulation| {
            tick(&mut TickContext {
                state: sim.state_mut(),
                registry: &registry,
                rng: &mut rng,
                events: &mut events,
                step: TICK,
                offline: false,
                offline_xp: None,
            });
        };
        run(&mut sim);
        assert_eq!(progress(&sim), 4_400);
        sim.state_mut().rooms.get_mut(&DORMITORY).unwrap().powered = true;
        sim.apply(Command::TestStartIncident {
            room: DORMITORY,
            incident: id("test:fire"),
        })
        .unwrap();
        run(&mut sim);
        assert_eq!(progress(&sim), 4_400);
    }

    #[test]
    fn a_courtship_is_forgotten_when_one_of_the_two_leaves() {
        let mut sim = sim();
        move_in(&mut sim, &[(3, Sex::Female), (4, Sex::Male)]);
        sim.advance(TICK);
        assert_eq!(couple(&sim), Some((3, 4)));
        sim.apply(Command::AssignResident {
            resident: ResidentId(4),
            room: None,
        })
        .unwrap();
        assert_eq!(couple(&sim), None);
        // Back again: it starts from nothing.
        move_in(&mut sim, &[(4, Sex::Male)]);
        sim.advance(TICK);
        assert_eq!(sim.state().courtship(DORMITORY).unwrap().progress, 4_400);
        // A death too.
        sim.state_mut().remove_resident(ResidentId(3));
        assert_eq!(couple(&sim), None);
    }

    #[test]
    fn a_bond_raises_the_morale_target_until_its_end_and_goes_with_the_partner() {
        let mut sim = sim();
        let target = |sim: &Simulation| {
            let resident = sim.state().resident(ResidentId(3)).unwrap();
            morale::target(sim.state(), sim.registry(), resident)
        };
        let alone = target(&sim);
        resident(&mut sim, 3).bond = Some(Bond {
            partner: ResidentId(4),
            until: Ms::from_seconds(1),
        });
        assert_eq!(target(&sim), alone + 10);
        resident(&mut sim, 4).bond = Some(Bond {
            partner: ResidentId(3),
            until: Ms::from_seconds(1),
        });
        sim.advance(Ms::from_seconds(1));
        assert_eq!(sim.state().resident(ResidentId(3)).unwrap().bond(), None);
        assert_eq!(target(&sim), alone);

        resident(&mut sim, 3).bond = Some(Bond {
            partner: ResidentId(4),
            until: Ms::from_seconds(100),
        });
        sim.state_mut().remove_resident(ResidentId(4));
        assert_eq!(sim.state().resident(ResidentId(3)).unwrap().bond(), None);
    }

    /// Resident 3 as a child until long after the test.
    fn child(sim: &mut Simulation) {
        resident(sim, 3).stage = Stage::Child {
            grows_at: Ms::from_seconds(1_000_000),
        };
    }

    #[test]
    fn a_child_survives_hunger_and_thirst_with_one_point_of_health() {
        let mut sim = sim();
        child(&mut sim);
        let person = resident(&mut sim, 3);
        person.health = Milli::from_millis(1_001);
        person.radiation = units(99);
        for resource in ["test:food", "test:water"] {
            sim.state_mut().stocks.insert(id(resource), Milli::ZERO);
        }
        sim.advance(Ms::from_seconds(3_600));
        let person = sim.state().resident(ResidentId(3)).unwrap();
        assert_eq!(person.health(), units(1));
        // The radiation stops one point below the maximum health.
        assert_eq!(person.radiation(), units(99));
        // An adult in the same state dies.
        let person = resident(&mut sim, 3);
        person.stage = Stage::Adult;
        sim.advance(Ms::from_seconds(3_600));
        assert!(sim.state().resident(ResidentId(3)).is_none());
    }

    #[test]
    fn a_child_neither_courts_nor_trains_nor_learns() {
        let mut sim = sim();
        child(&mut sim);
        move_in(&mut sim, &[(3, Sex::Female), (4, Sex::Male)]);
        sim.advance(TICK);
        assert_eq!(couple(&sim), None);
        let registry = sim.registry().clone();
        let mut events = Vec::new();
        crate::systems::progression::grant_xp(
            sim.state_mut(),
            &registry,
            &mut events,
            ResidentId(3),
            1_000,
        );
        assert_eq!(events, []);
        assert_eq!(sim.state().resident(ResidentId(3)).unwrap().xp(), 0);
    }

    #[test]
    fn a_child_neither_fights_nor_is_hurt() {
        let mut sim = sim();
        child(&mut sim);
        sim.state_mut().assign(ResidentId(3), Some(DORMITORY));
        sim.apply(Command::TestStartIncident {
            room: DORMITORY,
            incident: id("test:fire"),
        })
        .unwrap();
        let fire = |sim: &Simulation| sim.state().incident(DORMITORY).unwrap().health();
        let before = fire(&sim);
        sim.advance(Ms::from_seconds(3));
        assert_eq!(fire(&sim), before);
        assert_eq!(
            sim.state().resident(ResidentId(3)).unwrap().health(),
            units(100)
        );
    }
}
