//! `Rush`: tries to end a production cycle at once, with a risk of incident
//! (GAME_RULES § 4.4).

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::{IncidentOrigin, RoomState};
use crate::queries;
use crate::state::GameState;
use crate::systems::{TickContext, incidents, progression};

/// Checks, in this order: the room exists, its type can be rushed (production and a
/// non-empty `rush_incidents` table), no incident is in progress in it, a cycle is in
/// progress and the room is not disabled.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Result<(), CommandError> {
    let Some(instance) = state.room(room) else {
        return Err(CommandError::UnknownRoom { room });
    };
    let rushable = registry
        .room(instance.def())
        .is_some_and(|def| def.production.is_some() && !def.rush_incidents.is_empty());
    if !rushable {
        return Err(CommandError::NotRushable { room });
    }
    if state.has_incident(room) {
        return Err(CommandError::IncidentInProgress { room });
    }
    let producing = matches!(instance.state(), RoomState::Producing { .. });
    if !producing || !instance.is_powered() {
        return Err(CommandError::NotProducing { room });
    }
    Ok(())
}

/// Draws the failure with [`queries::rush_fail_chance`], records the rush for the heat,
/// then ends the cycle (success) or starts the incident drawn (failure).
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId) {
    let chance = queries::rush_fail_chance(ctx.state, ctx.registry, room).unwrap_or_default();
    let now = ctx.state.time;
    let window = ctx.registry.rules().rush_heat_window;
    let Some(instance) = ctx.state.rooms.get_mut(&room) else {
        return;
    };
    instance
        .rushes
        .retain(|at| now.checked_sub(*at).unwrap_or_default() < window);
    instance.rushes.push(now);
    if ctx.rng.roll_bp(chance) {
        fail(ctx, room);
    } else {
        succeed(ctx, room);
    }
}

/// Success: the room is ready, its residents gain `xp_per_rush` and the player
/// `rush_success_cells × level`.
fn succeed(ctx: &mut TickContext<'_>, room: RoomId) {
    let Some(instance) = ctx.state.rooms.get_mut(&room) else {
        return;
    };
    instance.state = RoomState::Ready;
    let cells = ctx.registry.rules().rush_success_cells * i64::from(instance.level);
    ctx.state.earn(ctx.registry, cells);
    let xp = ctx.registry.rules().xp_per_rush;
    progression::grant_room_xp(ctx.state, ctx.registry, ctx.events, room, xp);
    ctx.events.push(SimEvent::RushSucceeded { room, cells });
    ctx.events.push(SimEvent::RoomReady { room });
}

/// Failure: an incident is drawn in the `rush_incidents` table of the room and starts there;
/// the cycle goes on (it is paused if the incident blocks the production).
fn fail(ctx: &mut TickContext<'_>, room: RoomId) {
    let Some(def) = ctx
        .state
        .room(room)
        .and_then(|instance| ctx.registry.room(instance.def()))
    else {
        return;
    };
    let weights: Vec<u32> = def.rush_incidents.iter().map(|i| i.weight).collect();
    let Some(index) = ctx.rng.pick_weighted(&weights) else {
        return;
    };
    let Some(entry) = def.rush_incidents.get(index) else {
        return;
    };
    let incident = entry.incident.clone();
    ctx.events.push(SimEvent::RushFailed {
        room,
        incident: incident.clone(),
    });
    incidents::start(ctx, room, &incident, IncidentOrigin::Rush);
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::model::RoomState;
    use crate::queries::{rush_fail_chance, rush_fail_percent, rush_heat};
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Bp, Ms};

    /// New game with a generator (room 9) whose cycle is in progress, resident 3 in it with
    /// a fortune of `fortune`, vigor 1, morale 50.
    fn producing_generator(fortune: u32) -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        set_fortune(&mut sim, 3, fortune);
        assign(&mut sim, 3, Some(9));
        sim.advance(Ms::from_seconds(1));
        sim.drain_events();
        sim
    }

    fn set_fortune(sim: &mut Simulation, resident: u32, fortune: u32) {
        let resident = sim
            .state_mut()
            .residents
            .get_mut(&ResidentId(resident))
            .unwrap();
        resident.aptitudes.insert(id("test:fortune"), fortune);
        resident.aptitudes.insert(id("test:vigor"), 1);
        resident.morale = 50;
    }

    fn assign(sim: &mut Simulation, resident: u32, room: Option<u32>) {
        sim.apply(Command::AssignResident {
            resident: ResidentId(resident),
            room: room.map(RoomId),
        })
        .unwrap();
    }

    fn rush(room: u32) -> Command {
        Command::Rush { room: RoomId(room) }
    }

    fn chance(sim: &Simulation) -> Bp {
        rush_fail_chance(sim.state(), sim.registry(), RoomId(9)).unwrap()
    }

    /// Rushes room 9 again and again (the cycle restarted and the incident removed each
    /// time) until `wanted` happens; returns the events of that rush.
    fn rush_until(sim: &mut Simulation, wanted: fn(&SimEvent) -> bool) -> Vec<SimEvent> {
        for _ in 0..200 {
            let room = sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap();
            room.state = RoomState::Producing {
                elapsed: Ms::ZERO,
                cycle: Ms::from_seconds(30),
            };
            room.rushes.clear();
            sim.state_mut().incidents.clear();
            sim.apply(rush(9)).unwrap();
            let events = sim.drain_events();
            if events.iter().any(wanted) {
                return events;
            }
        }
        panic!("never happened");
    }

    #[test]
    fn fail_chance_follows_the_formula() {
        let mut sim = producing_generator(3);
        // test_minimal: base 0.40, heat 0.12, fortune 0.02.
        // Fortune 3, no heat: 4 000 − 3 × 200 / 1 = 3 400 bp, shown 34 %.
        assert_eq!(chance(&sim), Bp::from_bp(3_400));
        assert_eq!(
            rush_fail_percent(sim.state(), sim.registry(), RoomId(9)),
            Some(34)
        );
        // Fortunes 3 and 4: 4 000 − (3 + 4) × 200 / 2 = 3 300.
        set_fortune(&mut sim, 4, 4);
        assign(&mut sim, 4, Some(9));
        assert_eq!(chance(&sim), Bp::from_bp(3_300));
        // Heat 2: 4 000 + 2 × 1 200 − 700 = 5 700.
        let now = sim.state().time();
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().rushes = vec![now, now];
        assert_eq!(rush_heat(sim.state(), sim.registry(), RoomId(9)), 2);
        assert_eq!(chance(&sim), Bp::from_bp(5_700));
        // Heat 6: 4 000 + 7 200 − 700 = 10 500, bounded to 9 500.
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().rushes = vec![now; 6];
        assert_eq!(chance(&sim), Bp::from_bp(9_500));
        // Nobody: 4 000 + 7 200, bounded to 9 500.
        assign(&mut sim, 3, None);
        assign(&mut sim, 4, None);
        assert_eq!(chance(&sim), Bp::from_bp(9_500));
        // No production: no chance.
        assert_eq!(
            rush_fail_chance(sim.state(), sim.registry(), RoomId(1)),
            None
        );
        assert_eq!(
            rush_fail_chance(sim.state(), sim.registry(), RoomId(99)),
            None
        );
    }

    #[test]
    fn shown_percent_is_rounded_to_the_nearest() {
        // Fortune is at least 1 (base_min). Room of 2 modules: 4 places.
        let mut sim = producing_generator(1);
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().modules = 2;
        // Fortunes 1 and 2: 4 000 − 3 × 200 / 2 = 3 700 → 37 %.
        set_fortune(&mut sim, 4, 2);
        assign(&mut sim, 4, Some(9));
        assert_eq!(chance(&sim), Bp::from_bp(3_700));
        assert_eq!(
            rush_fail_percent(sim.state(), sim.registry(), RoomId(9)),
            Some(37)
        );
        // Fortunes 1, 2 and 1: 4 000 − 800 / 3 = 4 000 − 266 = 3 734 → 37 %.
        set_fortune(&mut sim, 5, 1);
        assign(&mut sim, 5, Some(9));
        assert_eq!(chance(&sim), Bp::from_bp(3_734));
        assert_eq!(
            rush_fail_percent(sim.state(), sim.registry(), RoomId(9)),
            Some(37)
        );
        // Fortunes 1, 2, 1 and 1: 4 000 − 1 000 / 4 = 3 750 → 37.5, rounded up to 38 %.
        set_fortune(&mut sim, 6, 1);
        assign(&mut sim, 6, Some(9));
        assert_eq!(chance(&sim), Bp::from_bp(3_750));
        assert_eq!(
            rush_fail_percent(sim.state(), sim.registry(), RoomId(9)),
            Some(38)
        );
    }

    #[test]
    fn heat_counts_the_rushes_of_the_last_ten_minutes() {
        let mut sim = producing_generator(1);
        let now = sim.state().time(); // 1 s
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().rushes = vec![now];
        // Window 600 s: still counted 599.9 s later, no longer 600 s later.
        sim.advance(Ms::from_millis(599_900));
        assert_eq!(rush_heat(sim.state(), sim.registry(), RoomId(9)), 1);
        sim.advance(Ms::from_millis(100));
        assert_eq!(rush_heat(sim.state(), sim.registry(), RoomId(9)), 0);
    }

    #[test]
    fn successful_rush_ends_the_cycle_and_pays() {
        let mut sim = producing_generator(10);
        let cells = sim.state().stock(&id("test:cells"));
        let events = rush_until(&mut sim, |e| matches!(e, SimEvent::RushSucceeded { .. }));
        // rush_success_cells 20 × level 1 = 20; xp_per_rush 25.
        assert_eq!(
            events,
            [
                SimEvent::RushSucceeded {
                    room: RoomId(9),
                    cells: units(20)
                },
                SimEvent::RoomReady { room: RoomId(9) }
            ]
        );
        assert_eq!(
            sim.state().room(RoomId(9)).unwrap().state(),
            RoomState::Ready
        );
        let gained = sim.state().stock(&id("test:cells")) - cells;
        let resident = sim.state().resident(ResidentId(3)).unwrap();
        // Each success paid 20 and gave 25 experience; failures gave nothing.
        assert_eq!(gained.whole_units() / 20, i64::from(resident.xp() / 25));
        assert!(resident.xp() >= 25);
    }

    #[test]
    fn failed_rush_starts_an_incident_of_the_room() {
        let mut sim = producing_generator(1);
        let events = rush_until(&mut sim, |e| matches!(e, SimEvent::RushFailed { .. }));
        // The generator of test_minimal has only fire in its rush table.
        assert_eq!(
            events,
            [
                SimEvent::RushFailed {
                    room: RoomId(9),
                    incident: id("test:fire")
                },
                SimEvent::IncidentStarted {
                    room: RoomId(9),
                    incident: id("test:fire")
                }
            ]
        );
        // Fire: health 60 × 1 module, started by the rush.
        let incident = sim.state().incident(RoomId(9)).unwrap();
        assert_eq!(incident.health(), units(60));
        assert_eq!(incident.origin(), crate::model::IncidentOrigin::Rush);
        // The cycle is kept (paused by the fire, which blocks the production).
        let state = sim.state().room(RoomId(9)).unwrap().state();
        assert!(matches!(state, RoomState::Producing { .. }));
    }

    #[test]
    fn rush_is_refused_during_an_incident() {
        let mut sim = producing_generator(1);
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:rats"),
        })
        .unwrap();
        let before = sim.state().hash();
        let error = sim.apply(rush(9)).unwrap_err();
        assert_eq!(error, CommandError::IncidentInProgress { room: RoomId(9) });
        assert_eq!(error.code(), "incident_in_progress");
        assert_eq!(sim.state().hash(), before);
    }

    #[test]
    fn each_rush_adds_heat() {
        let mut sim = producing_generator(1);
        sim.apply(rush(9)).unwrap();
        // Success or failure, the rush counts: 4 000 + 1 200 − 1 × 200 = 5 000 now.
        assert_eq!(rush_heat(sim.state(), sim.registry(), RoomId(9)), 1);
        let room = sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap();
        room.state = RoomState::Producing {
            elapsed: Ms::ZERO,
            cycle: Ms::from_seconds(30),
        };
        assert_eq!(chance(&sim), Bp::from_bp(5_000));
    }

    #[test]
    fn rooms_without_rush_table_or_cycle_are_refused() {
        let mut sim = producing_generator(1);
        // The entrance has no production.
        let error = sim.apply(rush(1)).unwrap_err();
        assert_eq!(error, CommandError::NotRushable { room: RoomId(1) });
        assert_eq!(error.code(), "not_rushable");
        // The kitchen of test_minimal has no rush table.
        sim.apply(Command::BuildRoom {
            def: id("test:kitchen"),
            floor: 0,
            column: 7,
        })
        .unwrap(); // room 10
        let error = sim.apply(rush(10)).unwrap_err();
        assert_eq!(error, CommandError::NotRushable { room: RoomId(10) });
        // Ready, idle or disabled: not producing.
        for state in [RoomState::Ready, RoomState::Idle] {
            sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = state;
            let error = sim.apply(rush(9)).unwrap_err();
            assert_eq!(error, CommandError::NotProducing { room: RoomId(9) });
            assert_eq!(error.code(), "not_producing");
        }
        let room = sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap();
        room.state = RoomState::Producing {
            elapsed: Ms::ZERO,
            cycle: Ms::from_seconds(30),
        };
        room.powered = false;
        let error = sim.apply(rush(9)).unwrap_err();
        assert_eq!(error, CommandError::NotProducing { room: RoomId(9) });
        let error = sim.apply(rush(99)).unwrap_err();
        assert_eq!(error, CommandError::UnknownRoom { room: RoomId(99) });
    }
}
