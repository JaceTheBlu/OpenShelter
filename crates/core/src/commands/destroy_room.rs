//! `DestroyRoom`: removes a room and refunds part of its cost (GAME_RULES § 1.4).

use std::collections::BTreeSet;

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::FallenPlace;
use crate::model::{Cell, Occupant};
use crate::queries;
use crate::state::GameState;
use crate::systems::TickContext;
use crate::systems::visitor;

/// Checks, in this order: the room exists, its type can be destroyed, no incident is in
/// progress in it, no craft, it holds no resident, and every other room and elevator stays linked to
/// the entrance without it.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Result<(), CommandError> {
    let Some(instance) = state.room(room) else {
        return Err(CommandError::UnknownRoom { room });
    };
    let destructible = registry
        .room(instance.def())
        .is_some_and(|def| def.destructible);
    if !destructible {
        return Err(CommandError::NotDestructible { room });
    }
    if state.has_incident(room) {
        return Err(CommandError::IncidentInProgress { room });
    }
    if state.craft(room).is_some() {
        return Err(CommandError::CraftInProgress { room });
    }
    if !instance.residents().is_empty() {
        return Err(CommandError::RoomNotEmpty { room });
    }
    if !stays_connected_without(state, registry, room) {
        return Err(CommandError::WouldDisconnect { room });
    }
    Ok(())
}

/// Refunds, removes the room and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId) {
    let refund = queries::destroy_refund(ctx.state, ctx.registry, room).unwrap_or_default();
    ctx.state.earn(ctx.registry, refund);
    ctx.state.rooms.remove(&room);
    // Its fallen residents go to the entrance (GAME_RULES § 9.8).
    for fallen in ctx.state.fallen.values_mut() {
        if fallen.place == Some(FallenPlace::Room(room)) {
            fallen.place = None;
        }
    }
    ctx.state.rebuild_cache(ctx.registry);
    ctx.events.push(SimEvent::RoomDestroyed { room, refund });
    visitor::room_gone(ctx, room, None);
}

/// True if, once `removed` is gone, every room and elevator is still reachable from the
/// entrance: breadth-first search over the occupants of the grid. Rooms link to what
/// touches them on their floor; elevators also link to the elevators just above and below.
fn stays_connected_without(state: &GameState, registry: &Registry, removed: RoomId) -> bool {
    let Some(entrance) = registry
        .entrance()
        .and_then(|def| state.rooms().find(|r| r.def() == &def.id))
    else {
        return false;
    };
    let removed = Occupant::Room(removed);
    let mut seen = BTreeSet::from([Occupant::Room(entrance.id())]);
    let mut queue = vec![Occupant::Room(entrance.id())];
    while let Some(occupant) = queue.pop() {
        for next in links(state, occupant) {
            if next != removed && seen.insert(next) {
                queue.push(next);
            }
        }
    }
    let total = state.rooms().count() + state.elevators().count();
    seen.len() + 1 == total
}

/// Occupants linked to `occupant` (see [`stays_connected_without`]).
fn links(state: &GameState, occupant: Occupant) -> Vec<Occupant> {
    let grid = state.grid();
    let (column, floor, width, is_elevator) = match occupant {
        Occupant::Room(id) => match state.room(id) {
            Some(room) => (room.column(), room.floor(), room.width(), false),
            None => return Vec::new(),
        },
        Occupant::Elevator(id) => match state.elevator(id) {
            Some(elevator) => (elevator.column(), elevator.floor(), 1, true),
            None => return Vec::new(),
        },
    };
    let beside = [column.checked_sub(1), column.checked_add(width)]
        .into_iter()
        .flatten()
        .filter_map(|c| grid.occupant(Cell::new(c, floor)));
    // Above or below an elevator, only another elevator links to it: a room covering that
    // column is not reachable from the elevator shaft.
    let stacked = [floor.checked_sub(1), floor.checked_add(1)]
        .into_iter()
        .flatten()
        .filter(|_| is_elevator)
        .filter_map(|f| grid.occupant(Cell::new(column, f)))
        .filter(|next| matches!(next, Occupant::Elevator(_)));
    beside.chain(stacked).collect()
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    fn build(sim: &mut Simulation, def: &str, column: u8, floor: u8) {
        let def = id(def);
        sim.apply(Command::BuildRoom { def, floor, column })
            .unwrap();
    }

    fn elevator(sim: &mut Simulation, column: u8, floor: u8) {
        sim.apply(Command::BuildElevator { floor, column }).unwrap();
    }

    fn destroy(room: u32) -> Command {
        Command::DestroyRoom { room: RoomId(room) }
    }

    fn cells(sim: &Simulation) -> crate::units::Milli {
        sim.state().stock(&id("test:cells"))
    }

    #[test]
    fn destroyed_room_is_removed_and_half_of_its_current_cost_refunded() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4, 0); // room 9: 1 000 − 100 = 900
        sim.drain_events();
        sim.apply(destroy(9)).unwrap();
        // Current cost of a generator module: 100 + 25 × 1 = 125; 50 % of 125 = 62.5,
        // rounded down to 62. 900 + 62 = 962.
        assert_eq!(cells(&sim), units(962));
        assert_eq!(sim.state().room(RoomId(9)), None);
        assert!(sim.state().is_cell_free(4, 0));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomDestroyed {
                room: RoomId(9),
                refund: units(62)
            }]
        );
    }

    #[test]
    fn destroyed_room_of_two_modules_refunds_each_module() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4, 0); // 106
        build(&mut sim, "test:generator", 7, 0); // 125, merged into room 9: 775 left
        sim.apply(destroy(9)).unwrap();
        // Current cost of a module: 100 + 25 × 2 = 150; 150 × 2 modules × 50 % = 150.
        // 775 + 150 = 925.
        assert_eq!(cells(&sim), units(925));
    }

    #[test]
    fn room_that_links_another_room_cannot_be_destroyed() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4, 0); // room 9, columns 4 to 6
        build(&mut sim, "test:kitchen", 7, 0); // room 10, only linked through room 9
        let error = sim.apply(destroy(9)).unwrap_err();
        assert_eq!(error, CommandError::WouldDisconnect { room: RoomId(9) });
        assert_eq!(error.code(), "would_disconnect");
        // The kitchen, at the end, can go.
        sim.apply(destroy(10)).unwrap();
    }

    #[test]
    fn room_with_another_path_around_it_can_be_destroyed() {
        let mut sim = fixture_sim("test_minimal");
        // Floor 0: entrance, elevator in column 3, generator 4 to 6, elevator in column 7.
        // Floor 1: elevators in columns 3 and 7, kitchen 4 to 6: a loop around the generator.
        elevator(&mut sim, 3, 1); // 9
        build(&mut sim, "test:kitchen", 4, 1); // 10
        build(&mut sim, "test:generator", 4, 0); // 11
        elevator(&mut sim, 7, 0); // 12
        elevator(&mut sim, 7, 1); // 13
        sim.apply(destroy(11)).unwrap();
        // The kitchen now links everything on its own.
        let error = sim.apply(destroy(10)).unwrap_err();
        assert_eq!(error, CommandError::WouldDisconnect { room: RoomId(10) });
    }

    #[test]
    fn room_above_an_elevator_does_not_link_to_it() {
        let mut sim = fixture_sim("test_minimal");
        // Floor 1: elevator in column 3, kitchen 4 to 6 (room 10), elevator in column 7 (11).
        // Floor 0: generator 4 to 6 (12), water plant 7 to 9 (13), right above elevator 11.
        elevator(&mut sim, 3, 1); // 9
        build(&mut sim, "test:kitchen", 4, 1); // 10
        elevator(&mut sim, 7, 1); // 11
        build(&mut sim, "test:generator", 4, 0); // 12
        build(&mut sim, "test:water_plant", 7, 0); // 13
        // Without the kitchen, elevator 11 only has a room above it: not a link.
        let error = sim.apply(destroy(10)).unwrap_err();
        assert_eq!(error, CommandError::WouldDisconnect { room: RoomId(10) });
    }

    #[test]
    fn room_with_residents_cannot_be_destroyed() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4, 0); // room 9
        let resident = ResidentId(3);
        let room = Some(RoomId(9));
        sim.apply(Command::AssignResident { resident, room })
            .unwrap();
        let error = sim.apply(destroy(9)).unwrap_err();
        assert_eq!(error, CommandError::RoomNotEmpty { room: RoomId(9) });
        assert_eq!(error.code(), "room_not_empty");
    }

    #[test]
    fn room_with_an_incident_cannot_be_destroyed() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4, 0); // room 9, empty
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        let error = sim.apply(destroy(9)).unwrap_err();
        assert_eq!(error, CommandError::IncidentInProgress { room: RoomId(9) });
        assert_eq!(error.code(), "incident_in_progress");
    }

    #[test]
    fn entrance_cannot_be_destroyed() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(destroy(1)).unwrap_err();
        assert_eq!(error, CommandError::NotDestructible { room: RoomId(1) });
        assert_eq!(error.code(), "not_destructible");
        let error = sim.apply(destroy(99)).unwrap_err();
        assert_eq!(error, CommandError::UnknownRoom { room: RoomId(99) });
    }
}
