//! Couples, pregnancies and children (GAME_RULES § 9.4): in each housing room, at most one
//! courtship between an unrelated woman and man (no draw), which ends in the bond of a
//! couple and, if there is room, in a pregnancy; children are born, then grow up.

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::data::defs::{FamilyDef, RoomCategory};
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::ids::{ResidentId, RoomId};
use crate::model::{ArrivalSource, Bond, Courtship, Pregnancy, Resident, Room, Sex, Stage};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::systems::pets;
use crate::systems::{TickContext, production, resident_factory};
use crate::units::Bp;
use crate::units::Ms;

/// Progress of a finished courtship: 100 % in basis points × milliseconds.
pub(crate) const COURTSHIP_GOAL: u64 = 10_000 * 1_000;

/// Ends the expired bonds, brings the due children, grows the children up, then advances the courtship of every housing room.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let Some(family) = &ctx.registry.rules().family else {
        return;
    };
    // One pass over the residents finds what is due this step; the rest is only done if
    // there is something (docs/PERFORMANCE.md § 9, `bench_offline`).
    // Offline, nothing is read before the next due time, or before a place frees up for a
    // birth that waits for one.
    let now = ctx.state.time;
    let place = ctx.state.population() < ctx.state.population_capacity();
    let waiting = ctx.steady.as_deref().is_some_and(|steady| {
        steady.family_due.is_some_and(|due| now < due) && !(steady.birth_waiting && place)
    });
    if !waiting {
        let due = end_bonds(ctx.state);
        let population = ctx.state.population();
        let mothers = due.mothers.len();
        for mother in due.mothers {
            birth(ctx, family, mother);
        }
        let born = ctx.state.population().saturating_sub(population);
        // A birth can make a child due to grow up at once.
        let growing = due.growing || born > 0;
        if growing {
            grow_up(ctx);
        }
        if let Some(steady) = ctx.steady.as_deref_mut() {
            // A birth or a growth changes what was just found: read again next step.
            steady.family_due = (!growing).then_some(due.next);
            steady.birth_waiting = usize::try_from(born).unwrap_or(mothers) < mothers;
            steady.forget_lonely();
        }
    }
    drop_broken_courtships(ctx.state, ctx.registry);
    // A courtship changes neither the power nor the incidents: the rooms are chosen once
    // (docs/PERFORMANCE.md § 9, `bench_offline`).
    let rooms: Vec<RoomId> = match ctx.steady.as_deref() {
        Some(steady) => ctx
            .state
            .rooms()
            .zip(&steady.rooms)
            .filter(|(room, kept)| {
                kept.facts.housing
                    && !kept.lonely
                    && !kept.blocked
                    && room.is_powered()
                    && !room.residents().is_empty()
            })
            .map(|(room, _)| room.id())
            .collect(),
        None => ctx
            .state
            .rooms()
            .filter(|room| {
                !room.residents().is_empty() && is_active_housing(ctx.state, ctx.registry, room)
            })
            .map(Room::id)
            .collect(),
    };
    for room in rooms {
        if !court(ctx, family, room)
            && let Some(steady) = ctx.steady.as_deref_mut()
            && let Some(index) = steady.index(room)
            && let Some(kept) = steady.rooms.get_mut(index)
        {
            kept.lonely = true;
        }
    }
}

/// What a step has to do for the families.
struct Due {
    /// Mothers whose pregnancy is due, by identifier.
    mothers: Vec<ResidentId>,
    /// True if a child is due to grow up.
    growing: bool,
    /// First end of a bond, birth or growth after this step.
    next: Ms,
}

/// Removes the bonds that reached their end, without event, and finds what else is due.
fn end_bonds(state: &mut GameState) -> Due {
    let now = state.time;
    let mut due = Due {
        mothers: Vec::new(),
        growing: false,
        next: Ms::from_millis(u64::MAX),
    };
    for resident in state.residents.values_mut() {
        if let Some(bond) = resident.bond {
            if now >= bond.until {
                resident.bond = None;
            } else {
                due.next = due.next.min(bond.until);
            }
        }
        if let Some(pregnancy) = &resident.pregnancy {
            if now >= pregnancy.due {
                due.mothers.push(resident.id);
            } else {
                due.next = due.next.min(pregnancy.due);
            }
        }
        if let Stage::Child { grows_at } = resident.stage {
            if now >= grows_at {
                due.growing = true;
            } else {
                due.next = due.next.min(grows_at);
            }
        }
    }
    due
}

/// The child of `mother` (GAME_RULES § 9.4): draws its rarity from the weights of the parent
/// of highest rank, then the draws of an arrival, with the last name of the mother.
fn birth(ctx: &mut TickContext<'_>, family: &FamilyDef, mother: ResidentId) {
    let registry = ctx.registry;
    if ctx.state.population() >= ctx.state.population_capacity() {
        return;
    }
    let Some(woman) = ctx.state.resident(mother) else {
        return;
    };
    let Some(pregnancy) = woman.pregnancy() else {
        return;
    };
    let last_name = woman.last_name().to_owned();
    let father = pregnancy.father;
    // `None` is the default rarity; without rarities there is nothing to draw.
    let weights = [woman.rarity(), pregnancy.father_rarity.as_ref()]
        .into_iter()
        .filter_map(|id| {
            id.and_then(|id| registry.rarity(id))
                .or_else(|| registry.default_rarity())
        })
        .max_by_key(|def| def.rank)
        .map(|def| &def.child_weights);
    let pet = pets::value(woman, PetBonus::ChildRarity).max(pregnancy.father_pet_bonus);
    let rarity = weights.and_then(|weights| child_rarity(registry, ctx.rng, weights, pet));
    let grows_at = ctx.state.time + family.childhood;
    let Some(child) = resident_factory::arrive(
        ctx.state,
        registry,
        ctx.rng,
        ctx.events,
        ArrivalSource::Birth,
        rarity,
        Some(last_name),
    ) else {
        return;
    };
    if let Some(child) = ctx.state.residents.get_mut(&child) {
        child.parents = Some((mother, father));
        child.stage = Stage::Child { grows_at };
    }
    if let Some(woman) = ctx.state.residents.get_mut(&mother) {
        woman.pregnancy = None;
    }
}

/// Draws the rarity of a child from `weights`; a pet of value `pet` multiplies the weights of
/// the rarities of rank 1 or more (§ 12.1), in proportion, without rounding.
fn child_rarity(
    registry: &Registry,
    rng: &mut SimRng,
    weights: &BTreeMap<ContentId, u32>,
    pet: u32,
) -> Option<ContentId> {
    if pet == 0 {
        return resident_factory::pick_rarity(registry, rng, weights);
    }
    let scaled = weights
        .iter()
        .map(|(id, &weight)| {
            let rare = registry.rarity(id).is_some_and(|def| def.rank > 0);
            let factor = Bp::ONE.as_bp() + if rare { pet } else { 0 };
            (id.clone(), weight.saturating_mul(factor))
        })
        .collect();
    resident_factory::pick_rarity(registry, rng, &scaled)
}

/// Makes adults of the children who reached their age.
fn grow_up(ctx: &mut TickContext<'_>) {
    let now = ctx.state.time;
    for resident in ctx.state.residents.values_mut() {
        if let Stage::Child { grows_at } = resident.stage
            && now >= grows_at
        {
            resident.stage = Stage::Adult;
            ctx.events.push(SimEvent::ResidentGrewUp {
                resident: resident.id,
            });
        }
    }
}

/// True for a resident who can court (GAME_RULES § 9.4).
pub(crate) fn is_candidate(resident: &Resident) -> bool {
    resident.is_adult() && resident.bond.is_none() && resident.pregnancy.is_none()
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
fn is_active_housing(state: &GameState, registry: &Registry, room: &Room) -> bool {
    room.is_powered()
        && registry
            .room(room.def())
            .is_some_and(|def| def.category == RoomCategory::Housing)
        && !production::is_blocked_by_incident(state, registry, room.id())
}

/// The next couple of `room`: the woman of smallest identifier who has an unrelated man,
/// with the unrelated man of smallest identifier.
fn choose(state: &GameState, room: RoomId) -> Option<(ResidentId, ResidentId)> {
    // The candidates of the room are read once, and nothing more is searched without a
    // woman and a man among them (docs/PERFORMANCE.md § 9, `bench_offline`).
    let mut women = Vec::new();
    let mut men = Vec::new();
    for id in state.room(room)?.residents() {
        let Some(resident) = state.resident(*id).filter(|r| is_candidate(r)) else {
            continue;
        };
        match resident.sex {
            Sex::Female => women.push(resident),
            Sex::Male => men.push(resident),
        }
    }
    women.iter().find_map(|woman| {
        men.iter()
            .find(|man| !are_related(woman, man))
            .map(|man| (woman.id, man.id))
    })
}

/// Speed of a courtship in basis points per second (GAME_RULES § 9.4).
pub(crate) fn speed(registry: &Registry, family: &FamilyDef, couple: [&Resident; 2]) -> u64 {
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

/// One step of the courtship of `room`, chosen first if the room has none; false if there
/// is nobody to choose.
fn court(ctx: &mut TickContext<'_>, family: &FamilyDef, room: RoomId) -> bool {
    let state = &mut *ctx.state;
    let new = |(female, male)| Courtship {
        female,
        male,
        progress: 0,
    };
    let current = state.courtships.get(&room).copied();
    let Some(mut courtship) = current.or_else(|| choose(state, room).map(new)) else {
        return false;
    };
    let (Some(female), Some(male)) = (
        state.residents.get(&courtship.female),
        state.residents.get(&courtship.male),
    ) else {
        return true;
    };
    let rate = speed(ctx.registry, family, [female, male]);
    courtship.progress = courtship
        .progress
        .saturating_add(rate.saturating_mul(ctx.step.as_millis()));
    if courtship.progress < COURTSHIP_GOAL {
        state.courtships.insert(room, courtship);
        return true;
    }
    state.courtships.remove(&room);
    form_couple(ctx, family, room, courtship);
    true
}

/// Bonds the two residents of a finished courtship, and starts a pregnancy if the shelter
/// has room for one more (occupancy below the capacity).
fn form_couple(ctx: &mut TickContext<'_>, family: &FamilyDef, room: RoomId, courtship: Courtship) {
    let Courtship { female, male, .. } = courtship;
    let until = ctx.state.time + family.couple_bond;
    for (resident, partner) in [(female, male), (male, female)] {
        if let Some(person) = ctx.state.residents.get_mut(&resident) {
            person.bond = Some(Bond { partner, until });
        }
    }
    ctx.events
        .push(SimEvent::CoupleFormed { room, female, male });
    if ctx.state.occupancy() >= ctx.state.population_capacity() {
        return;
    }
    let father_rarity = ctx
        .state
        .resident(male)
        .and_then(|man| man.rarity().cloned());
    let due = ctx.state.time + family.pregnancy;
    let father_pet_bonus = pets::value_of(ctx.state, male, PetBonus::ChildRarity);
    let Some(woman) = ctx.state.residents.get_mut(&female) else {
        return;
    };
    woman.pregnancy = Some(Pregnancy {
        father: male,
        father_rarity,
        due,
        father_pet_bonus,
    });
    ctx.events.push(SimEvent::PregnancyStarted {
        resident: female,
        father: male,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::constants::TICK;
    use crate::model::Stage;
    use crate::rng::SimRng;
    use crate::simulation::Simulation;
    use crate::systems::morale;
    use crate::test_support::{FIXTURE_SEED, fixture_registry};
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Milli, Ms};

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
        // Population 6, capacity 14: a pregnancy starts.
        assert_eq!(
            sim.drain_events(),
            [
                SimEvent::CoupleFormed {
                    room: DORMITORY,
                    female: ResidentId(4),
                    male: ResidentId(3)
                },
                SimEvent::PregnancyStarted {
                    resident: ResidentId(4),
                    father: ResidentId(3)
                }
            ]
        );
        // 9 000 s of pregnancy.
        assert_eq!(
            sim.state().resident(ResidentId(4)).unwrap().pregnancy(),
            Some(&Pregnancy {
                father: ResidentId(3),
                father_rarity: None,
                due: Ms::from_millis(227_300 + 9_000_000),
                father_pet_bonus: 0,
            })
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
                offline_gains: None,
                steady: None,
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

    /// A pregnancy of resident 4 by resident 3, due at once.
    fn pregnant(sim: &mut Simulation, father_rarity: Option<&str>) {
        let due = sim.state().time();
        let woman = resident(sim, 4);
        woman.sex = Sex::Female;
        woman.pregnancy = Some(Pregnancy {
            father: ResidentId(3),
            father_rarity: father_rarity.map(id),
            due,
            father_pet_bonus: 0,
        });
    }

    #[test]
    fn without_a_free_place_there_is_a_couple_but_no_pregnancy() {
        let mut sim = fixture_sim("test_minimal");
        // Capacity 8 without a dormitory: two more residents fill the shelter.
        let registry = sim.registry().clone();
        let mut rng = SimRng::from_seed(1);
        let mut events = Vec::new();
        for _ in 0..2 {
            resident_factory::arrive(
                sim.state_mut(),
                &registry,
                &mut rng,
                &mut events,
                ArrivalSource::Radio,
                None,
                None,
            )
            .unwrap();
        }
        resident(&mut sim, 3).sex = Sex::Male;
        resident(&mut sim, 4).sex = Sex::Female;
        let courtship = Courtship {
            female: ResidentId(4),
            male: ResidentId(3),
            progress: 0,
        };
        let family = registry.rules().family.as_ref().unwrap();
        let mut events = Vec::new();
        form_couple(
            &mut TickContext {
                state: sim.state_mut(),
                registry: &registry,
                rng: &mut rng,
                events: &mut events,
                step: TICK,
                offline: false,
                offline_xp: None,
                offline_gains: None,
                steady: None,
            },
            family,
            DORMITORY,
            courtship,
        );
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], SimEvent::CoupleFormed { .. }));
        assert_eq!(
            sim.state().resident(ResidentId(4)).unwrap().pregnancy(),
            None
        );
    }

    #[test]
    fn a_child_is_born_with_the_draws_of_its_parents_and_the_name_of_its_mother() {
        let mut sim = sim();
        // The father leaves before the birth: his rarity is kept by the pregnancy.
        pregnant(&mut sim, Some("test:legendary"));
        sim.state_mut().remove_resident(ResidentId(3));
        let mut replay = sim.rng().clone();
        let registry = sim.registry().clone();
        sim.advance(TICK);
        let events = sim.drain_events();
        // Legendary (rank 2) is above the default rarity of the mother: weights 50, 38, 12.
        let ranked = ["test:common", "test:rare", "test:legendary"];
        let index = replay.pick_weighted(&[50, 38, 12]).unwrap();
        let rarity = registry.rarity(&id(ranked[index])).unwrap();
        let sex = *replay.pick(&[Sex::Female, Sex::Male]).unwrap();
        let names = registry.names();
        let first_name = replay
            .pick(match sex {
                Sex::Female => &names.female,
                Sex::Male => &names.male,
            })
            .unwrap();
        let (low, high) = (rarity.aptitude_min, rarity.aptitude_max);
        let aptitudes: Vec<i64> = (0..7)
            .map(|_| replay.range(i64::from(low), i64::from(high) + 1))
            .collect();
        assert_eq!(sim.rng(), &replay);

        let child = sim.state().residents().last().unwrap();
        assert_eq!(
            events,
            [SimEvent::ResidentArrived {
                resident: child.id(),
                source: ArrivalSource::Birth
            }]
        );
        let mother = sim.state().resident(ResidentId(4)).unwrap();
        assert_eq!(mother.pregnancy(), None);
        assert_eq!(child.last_name(), mother.last_name());
        assert_eq!(
            (child.sex(), child.first_name()),
            (sex, first_name.as_str())
        );
        assert_eq!(child.rarity(), Some(&rarity.id));
        let values: Vec<i64> = child
            .aptitudes
            .values()
            .map(|value| i64::from(*value))
            .collect();
        assert_eq!(values, aptitudes);
        assert_eq!((child.level(), child.morale()), (1, 50));
        assert_eq!(child.health(), units(100));
        assert_eq!(child.room(), None);
        assert_eq!(child.parents(), Some((ResidentId(4), ResidentId(3))));
        // 7 200 s of childhood.
        assert_eq!(
            child.stage(),
            Stage::Child {
                grows_at: Ms::from_millis(100 + 7_200_000)
            }
        );
        let child = child.id();
        sim.advance(Ms::from_millis(7_199_900));
        assert!(!sim.state().resident(child).unwrap().is_adult());
        sim.drain_events();
        sim.advance(TICK);
        assert!(sim.state().resident(child).unwrap().is_adult());
        assert!(
            sim.drain_events()
                .contains(&SimEvent::ResidentGrewUp { resident: child })
        );
    }

    #[test]
    fn a_birth_waits_for_a_free_place() {
        let mut sim = fixture_sim("test_minimal");
        pregnant(&mut sim, None);
        let registry = sim.registry().clone();
        let mut rng = SimRng::from_seed(1);
        for _ in 0..2 {
            resident_factory::arrive(
                sim.state_mut(),
                &registry,
                &mut rng,
                &mut Vec::new(),
                ArrivalSource::Radio,
                None,
                None,
            )
            .unwrap();
        }
        sim.advance(Ms::from_seconds(10));
        assert_eq!(sim.state().population(), 8);
        assert_eq!(sim.state().occupancy(), 9);
        sim.state_mut().remove_resident(ResidentId(8));
        sim.advance(TICK);
        assert_eq!(sim.state().population(), 8);
        assert_eq!(sim.state().occupancy(), 8);
    }

    #[test]
    fn a_pregnant_woman_works_but_is_neither_hurt_nor_courted() {
        let mut sim = sim();
        pregnant(&mut sim, None);
        resident(&mut sim, 4).pregnancy.as_mut().unwrap().due = Ms::from_seconds(100_000);
        move_in(&mut sim, &[(4, Sex::Female), (5, Sex::Male)]);
        sim.advance(TICK);
        assert_eq!(couple(&sim), None);
        sim.apply(Command::TestStartIncident {
            room: DORMITORY,
            incident: id("test:fire"),
        })
        .unwrap();
        sim.state_mut().assign(ResidentId(5), None);
        let fire = sim.state().incident(DORMITORY).unwrap().health();
        sim.advance(Ms::from_seconds(3));
        assert_eq!(sim.state().incident(DORMITORY).unwrap().health(), fire);
        assert_eq!(
            sim.state().resident(ResidentId(4)).unwrap().health(),
            units(100)
        );
    }

    #[test]
    fn everything_advances_offline() {
        let mut sim = sim();
        sim.without_wanderers();
        move_in(&mut sim, &[(3, Sex::Female), (4, Sex::Male)]);
        // Courtship in 4 coarse steps (240 s), birth at 240 + 9 000 = 9 240 s, adult at
        // 9 240 + 7 200 = 16 440 s, before the end of the 6 h.
        let report = sim.catch_up(Ms::from_seconds(21_600));
        assert_eq!(report.arrivals, [(ArrivalSource::Birth, 1)].into());
        assert_eq!(sim.state().population(), 7);
        let child = sim.state().residents().last().unwrap();
        assert_eq!(child.parents(), Some((ResidentId(3), ResidentId(4))));
        assert!(child.is_adult());
        let mother = sim.state().resident(ResidentId(3)).unwrap();
        assert_eq!(mother.pregnancy(), None);
        assert_eq!(
            mother.bond().map(|bond| bond.until),
            Some(Ms::from_seconds(240 + 21_600))
        );
    }

    #[test]
    fn a_birth_waiting_for_a_place_comes_as_when_every_step_is_read() {
        let full = || {
            let mut sim = sim();
            sim.without_wanderers();
            sim.rules_mut().max_population = Some(8);
            let registry = std::sync::Arc::new(sim.registry().clone());
            sim.state_mut().rebuild_cache(&registry);
            assert_eq!(sim.state().population_capacity(), 8);
            move_in(&mut sim, &[(3, Sex::Female), (4, Sex::Male)]);
            sim.advance(Ms::from_seconds(300));
            assert!(
                sim.state()
                    .resident(ResidentId(3))
                    .unwrap()
                    .pregnancy()
                    .is_some()
            );
            // The shelter fills up before the birth.
            let model = sim.state().resident(ResidentId(6)).unwrap().clone();
            while sim.state().population() < 8 {
                let mut resident = model.clone();
                resident.id = ResidentId(sim.state_mut().next_id());
                sim.state_mut().add_resident(resident);
            }
            sim
        };
        let away = Ms::from_seconds(21_600);
        let (mut kept, mut read) = (full(), full());
        assert_eq!(kept.catch_up(away), read.catch_up_reading_every_step(away));
        assert_eq!(kept.state().hash(), read.state().hash());
        assert!(
            kept.state()
                .resident(ResidentId(3))
                .unwrap()
                .pregnancy()
                .is_some()
        );
        // A place frees up: the child arrives at the next step away.
        for sim in [&mut kept, &mut read] {
            sim.state_mut().remove_resident(ResidentId(6));
        }
        assert_eq!(kept.catch_up(away), read.catch_up_reading_every_step(away));
        assert_eq!(kept.state().hash(), read.state().hash());
        assert_eq!(
            kept.state().resident(ResidentId(3)).unwrap().pregnancy(),
            None
        );
    }

    #[test]
    fn births_unlock_the_rooms() {
        // The storage needs a population of 10: 6 at the start, 2 arrivals, 2 births.
        let mut sim = sim();
        sim.without_wanderers();
        sim.state_mut()
            .stocks
            .insert(id("test:cells"), units(10_000));
        sim.apply(Command::BuildElevator {
            floor: 1,
            column: 3,
        })
        .unwrap();
        sim.apply(Command::BuildRoom {
            def: id("test:dormitory"),
            floor: 1,
            column: 4,
        })
        .unwrap();
        let second = sim.state().rooms().last().unwrap().id();
        let registry = sim.registry().clone();
        let mut rng = SimRng::from_seed(1);
        for _ in 0..2 {
            resident_factory::arrive(
                sim.state_mut(),
                &registry,
                &mut rng,
                &mut Vec::new(),
                ArrivalSource::Radio,
                None,
                None,
            )
            .unwrap();
        }
        move_in(&mut sim, &[(3, Sex::Female), (4, Sex::Male)]);
        for (who, sex) in [(5, Sex::Female), (6, Sex::Male)] {
            resident(&mut sim, who).sex = sex;
            sim.state_mut().assign(ResidentId(who), Some(second));
        }
        for resource in ["test:food", "test:water", "test:power"] {
            sim.state_mut().stocks.insert(id(resource), units(1_000));
        }
        sim.drain_events();
        sim.advance(Ms::from_seconds(9_300));
        assert_eq!(sim.state().population(), 10);
        assert!(sim.drain_events().contains(&SimEvent::RoomUnlocked {
            def: id("test:storage")
        }));
    }

    #[test]
    fn child_rarity_multiplies_the_weights_of_the_rare_rarities() {
        let registry = fixture_registry("test_minimal");
        let weights = BTreeMap::from([(id("test:common"), 95), (id("test:rare"), 5)]);
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        let mut replay = rng.clone();
        let ranked = [id("test:common"), id("test:rare")];
        for _ in 0..200 {
            // A pet of 30 %: 95 × 10 000 against 5 × 13 000.
            let index = replay.pick_weighted(&[950_000, 65_000, 0]).unwrap();
            let drawn = child_rarity(&registry, &mut rng, &weights, 3_000);
            assert_eq!(drawn.as_ref(), Some(&ranked[index]));
        }
    }

    #[test]
    fn the_pet_of_the_father_is_kept_with_the_pregnancy() {
        let mut sim = sim();
        move_in(&mut sim, &[(3, Sex::Male), (4, Sex::Female)]);
        crate::systems::pets_tests::pet(&mut sim, ResidentId(3), PetBonus::ChildRarity, 2_000);
        sim.advance(Ms::from_seconds(600));
        let mother = sim.state().resident(ResidentId(4)).unwrap();
        assert_eq!(mother.pregnancy().unwrap().father_pet_bonus, 2_000);
    }
}
