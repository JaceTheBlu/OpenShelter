//! Training of the main aptitude in the training rooms (GAME_RULES § 9.3).
//!
//! A resident of an active training room advances toward its next point of base aptitude;
//! at most one point per step.

use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::model::{Resident, Room};
use crate::state::GameState;
use crate::systems::pets;
use crate::systems::{TickContext, production};
use crate::units::{Bp, Ms};

/// The training a room gives.
pub(crate) struct Lesson<'a> {
    /// Aptitude trained.
    pub aptitude: &'a ContentId,
    /// Time per point of aptitude and per point of the current value, at the room level.
    pub time_per_point: Ms,
    /// True if the room is powered and no incident blocks it.
    pub active: bool,
}

/// The training of `room`; `None` for a room that trains nothing.
pub(crate) fn lesson<'a>(
    state: &GameState,
    registry: &'a Registry,
    room: RoomId,
) -> Option<Lesson<'a>> {
    let instance = state.room(room)?;
    let def = registry.room(instance.def())?;
    let training = def.training.as_ref()?;
    Some(Lesson {
        aptitude: def.aptitude.as_ref()?,
        time_per_point: *training.time_per_point.get(instance.level())?,
        active: instance.is_powered() && !production::is_blocked_by_incident(state, registry, room),
    })
}

/// Base value of `aptitude` a training starts from, and whether it can still grow.
pub(crate) fn trainable_value(
    registry: &Registry,
    resident: &Resident,
    aptitude: &ContentId,
) -> Option<(u32, bool)> {
    let bounds = registry.aptitude_bounds()?;
    let value = resident.base_aptitude(aptitude).max(bounds.base_min);
    Some((value, value < bounds.base_max))
}

/// Time to gain the point after `value` (GAME_RULES § 9.3):
/// `time_per_point × value × 10 000 / morale_factor`, rounded up.
pub(crate) fn point_duration(time_per_point: Ms, value: u32, morale_factor: Bp) -> Ms {
    let work =
        u128::from(time_per_point.as_millis()) * u128::from(value) * u128::from(Bp::ONE.as_bp());
    // The morale factor is at least 5 000.
    let factor = u128::from(morale_factor.as_bp().max(1));
    Ms::from_millis(u64::try_from(work.div_ceil(factor)).unwrap_or(u64::MAX))
}

/// [`point_duration`] for `resident`, shortened by its pet (§ 12.1).
pub(crate) fn lesson_duration(time_per_point: Ms, value: u32, resident: &Resident) -> Ms {
    let duration = point_duration(time_per_point, value, resident.morale_factor());
    pets::shortened(duration, pets::value(resident, PetBonus::TrainingSpeed))
}

/// Advances the training of every resident of the active training rooms by one step.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    if ctx.steady.is_some() {
        tick_kept(ctx);
        return;
    }
    let registry = ctx.registry;
    let trains = |room: &Room| {
        registry
            .room(room.def())
            .is_some_and(|def| def.training.is_some())
    };
    let rooms: Vec<RoomId> = ctx
        .state
        .rooms()
        .filter(|room| !room.residents().is_empty() && trains(room))
        .map(Room::id)
        .collect();
    for room in rooms {
        let Some(lesson) = lesson(ctx.state, registry, room).filter(|lesson| lesson.active) else {
            continue;
        };
        let Some(instance) = ctx.state.rooms.get(&room) else {
            continue;
        };
        for id in instance.residents() {
            let resident = ctx.state.residents.get_mut(id);
            if let Some(resident) = resident.filter(|resident| resident.is_adult()) {
                train(ctx.events, registry, resident, &lesson, ctx.step);
            }
        }
    }
}

/// [`tick`] offline, where what the content says of the rooms and the incidents that block
/// them are kept (docs/PERFORMANCE.md § 9, `bench_offline`).
fn tick_kept(ctx: &mut TickContext<'_>) {
    let Some(steady) = ctx.steady.as_deref() else {
        return;
    };
    let state = &mut *ctx.state;
    for kept in &steady.rooms {
        let (Some(time_per_point), Some(aptitude)) =
            (kept.facts.training, kept.facts.aptitude.as_ref())
        else {
            continue;
        };
        // Only the training rooms are looked up.
        let Some(room) = state.rooms.get(&kept.id) else {
            continue;
        };
        if !room.is_powered() || kept.blocked {
            continue;
        }
        let lesson = Lesson {
            aptitude,
            time_per_point,
            active: true,
        };
        for id in room.residents() {
            let resident = state.residents.get_mut(id);
            if let Some(resident) = resident.filter(|resident| resident.is_adult()) {
                train(ctx.events, ctx.registry, resident, &lesson, ctx.step);
            }
        }
    }
}

/// One step of `lesson` for `resident`.
fn train(
    events: &mut Vec<SimEvent>,
    registry: &Registry,
    resident: &mut Resident,
    lesson: &Lesson<'_>,
    step: Ms,
) {
    let Some((value, grows)) = trainable_value(registry, resident, lesson.aptitude) else {
        return;
    };
    if !grows {
        resident.training_elapsed = Ms::ZERO;
        return;
    }
    let elapsed = resident.training_elapsed + step;
    // A point never takes less than at a morale of 100, whose duration needs no division:
    // the exact duration is only computed from there (docs/PERFORMANCE.md § 9).
    let pet = pets::value(resident, PetBonus::TrainingSpeed);
    if elapsed < pets::shortened(lesson.time_per_point * u64::from(value), pet) {
        resident.training_elapsed = elapsed;
        return;
    }
    let duration = lesson_duration(lesson.time_per_point, value, resident);
    let Some(rest) = elapsed.checked_sub(duration) else {
        resident.training_elapsed = elapsed;
        return;
    };
    let value = value.saturating_add(1);
    resident.aptitudes.insert(lesson.aptitude.clone(), value);
    let at_max = trainable_value(registry, resident, lesson.aptitude).is_some_and(|(_, g)| !g);
    resident.training_elapsed = if at_max { Ms::ZERO } else { rest };
    events.push(SimEvent::AptitudeTrained {
        resident: resident.id,
        aptitude: lesson.aptitude.clone(),
        value,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::constants::TICK;
    use crate::ids::ResidentId;
    use crate::queries::training_status;
    use crate::rng::SimRng;
    use crate::simulation::Simulation;
    use crate::test_support::{FIXTURE_SEED, fixture_sim, id, units};

    /// Resident trained by the tests.
    const TRAINEE: ResidentId = ResidentId(3);
    /// First room built by the tests.
    const GYM: RoomId = RoomId(9);

    /// `test_minimal` with resident 3 (vigor 2, morale 100) in a gym (600 / 520 / 450 s
    /// per point and per point of vigor).
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, 4);
        assign(&mut sim, Some(GYM));
        let resident = trainee(&mut sim);
        resident.aptitudes.insert(id("test:vigor"), 2);
        resident.morale = 100;
        sim.drain_events();
        sim
    }

    fn build(sim: &mut Simulation, column: u8) {
        sim.apply(Command::BuildRoom {
            def: id("test:gym"),
            floor: 0,
            column,
        })
        .unwrap();
    }

    fn assign(sim: &mut Simulation, room: Option<RoomId>) {
        sim.apply(Command::AssignResident {
            resident: TRAINEE,
            room,
        })
        .unwrap();
    }

    fn trainee(sim: &mut Simulation) -> &mut Resident {
        sim.state_mut().residents.get_mut(&TRAINEE).unwrap()
    }

    fn elapsed(sim: &Simulation) -> Ms {
        sim.state().resident(TRAINEE).unwrap().training_elapsed()
    }

    fn vigor(sim: &Simulation) -> u32 {
        sim.state()
            .resident(TRAINEE)
            .unwrap()
            .base_aptitude(&id("test:vigor"))
    }

    /// One step of the training system alone: nothing else (morale) changes.
    fn step(sim: &mut Simulation) -> Vec<SimEvent> {
        let registry = sim.registry().clone();
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        let mut events = Vec::new();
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
        events
    }

    fn remaining(sim: &Simulation) -> Option<Ms> {
        training_status(sim.state(), sim.registry(), TRAINEE)
            .unwrap()
            .remaining
    }

    #[test]
    fn duration_depends_on_the_room_level_the_value_and_the_morale() {
        let mut sim = sim();
        // Level 1, vigor 2: 600 × 2 = 1 200 s at morale 100 (factor 1.0); at morale 50
        // (factor 0.75), 1 200 / 0.75 = 1 600 s.
        assert_eq!(remaining(&sim), Some(Ms::from_seconds(1_200)));
        trainee(&mut sim).morale = 50;
        assert_eq!(remaining(&sim), Some(Ms::from_seconds(1_600)));
        // Level 3: 450 × 2 = 900 s, and 900 / 0.75 = 1 200 s.
        sim.state_mut().rooms.get_mut(&GYM).unwrap().level = 3;
        assert_eq!(remaining(&sim), Some(Ms::from_seconds(1_200)));
        trainee(&mut sim).morale = 100;
        assert_eq!(remaining(&sim), Some(Ms::from_seconds(900)));
        // Rounded up: 600 × 4 / 0.9 = 2 666.666… s.
        assert_eq!(
            point_duration(Ms::from_seconds(600), 4, Bp::from_bp(9_000)),
            Ms::from_millis(2_666_667)
        );
    }

    #[test]
    fn a_point_is_gained_at_the_end_of_the_duration() {
        let mut sim = sim();
        // 1 200 000 ms: the last step but one.
        trainee(&mut sim).training_elapsed = Ms::from_millis(1_199_800);
        assert_eq!(step(&mut sim), []);
        assert_eq!(vigor(&sim), 2);
        assert_eq!(
            step(&mut sim),
            [SimEvent::AptitudeTrained {
                resident: TRAINEE,
                aptitude: id("test:vigor"),
                value: 3
            }]
        );
        assert_eq!(vigor(&sim), 3);
        assert_eq!(elapsed(&sim), Ms::ZERO);
        // The advance beyond the duration is kept, one point at most per step.
        trainee(&mut sim).training_elapsed = Ms::from_seconds(10_000);
        step(&mut sim);
        // Vigor 3 → 4 costs 1 800 s: 10 000.1 − 1 800 = 8 200.1 s left.
        assert_eq!(vigor(&sim), 4);
        assert_eq!(elapsed(&sim), Ms::from_millis(8_200_100));
    }

    #[test]
    fn nothing_grows_beyond_the_highest_value() {
        let mut sim = sim();
        trainee(&mut sim).aptitudes.insert(id("test:vigor"), 9);
        trainee(&mut sim).training_elapsed = Ms::from_seconds(100_000);
        step(&mut sim);
        assert_eq!(vigor(&sim), 10);
        assert_eq!(elapsed(&sim), Ms::ZERO);
        assert_eq!(step(&mut sim), []);
        assert_eq!(elapsed(&sim), Ms::ZERO);
        assert_eq!(remaining(&sim), None);
        assert_eq!(sim.state().resident(TRAINEE).unwrap().room(), Some(GYM));
    }

    #[test]
    fn a_disabled_room_or_an_incident_stops_the_training() {
        let mut sim = sim();
        step(&mut sim);
        assert_eq!(elapsed(&sim), TICK);
        sim.state_mut().rooms.get_mut(&GYM).unwrap().powered = false;
        step(&mut sim);
        assert_eq!(elapsed(&sim), TICK);
        assert_eq!(remaining(&sim), None);
        sim.state_mut().rooms.get_mut(&GYM).unwrap().powered = true;
        sim.apply(Command::TestStartIncident {
            room: GYM,
            incident: id("test:fire"),
        })
        .unwrap();
        step(&mut sim);
        assert_eq!(elapsed(&sim), TICK);
        assert_eq!(remaining(&sim), None);
    }

    #[test]
    fn leaving_the_room_loses_the_advance_but_upgrade_and_merge_keep_it() {
        let mut sim = sim();
        step(&mut sim);
        let cells = id("test:cells");
        sim.state_mut().stocks.insert(cells, units(10_000));
        // Same room again: nothing is lost.
        assign(&mut sim, Some(GYM));
        assert_eq!(elapsed(&sim), TICK);
        // A second gym next to the first one merges with it.
        build(&mut sim, 7);
        assert_eq!(sim.state().room(GYM).unwrap().modules(), 2);
        assert_eq!(elapsed(&sim), TICK);
        sim.apply(Command::UpgradeRoom { room: GYM }).unwrap();
        assert_eq!(sim.state().room(GYM).unwrap().level(), 2);
        assert_eq!(elapsed(&sim), TICK);
        assign(&mut sim, None);
        assert_eq!(elapsed(&sim), Ms::ZERO);
        assert_eq!(training_status(sim.state(), sim.registry(), TRAINEE), None);
    }

    #[test]
    fn offline_training_equals_online_training() {
        // Vigor 3 is the best aptitude: morale target 50 + 10 + 20 = 80, factor 0.9.
        // Durations 2 000 s, 2 666.667 s, then 3 333.334 s: after 2 h, vigor 5 and
        // 7 200 − 4 666.667 = 2 533.333 s of the third point.
        let prepare = || {
            let mut sim = sim();
            let resident = trainee(&mut sim);
            resident.aptitudes.insert(id("test:vigor"), 3);
            resident.morale = 80;
            sim
        };
        let mut online = prepare();
        online.advance(Ms::from_seconds(7_200));
        let mut offline = prepare();
        offline.catch_up(Ms::from_seconds(7_200));
        for sim in [&online, &offline] {
            assert_eq!(sim.state().resident(TRAINEE).unwrap().morale(), 80);
            assert_eq!(vigor(sim), 5);
            assert_eq!(elapsed(sim), Ms::from_millis(2_533_333));
        }
    }

    #[test]
    fn status_names_the_aptitude_and_its_value() {
        let sim = sim();
        let status = training_status(sim.state(), sim.registry(), TRAINEE).unwrap();
        assert_eq!((status.aptitude, status.value), (id("test:vigor"), 2));
        // A resident outside a training room.
        assert_eq!(
            training_status(sim.state(), sim.registry(), ResidentId(4)),
            None
        );
    }
}
