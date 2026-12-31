//! `AssignResident`: puts a resident to work in a room, or back in the entrance
//! (GAME_RULES § 3.3).

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ResidentId, RoomId};
use crate::queries;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order: the resident exists, the room exists, the resident is an adult
/// (`resident_is_child`, § 9.4), the room has a free place (the resident's own place counts
/// as free). A room with an incident in progress takes residents above its capacity
/// (GAME_RULES § 6.2). Back to the entrance is always allowed.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    room: Option<RoomId>,
) -> Result<(), CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    let Some(room) = room else {
        return Ok(());
    };
    if state.room(room).is_none() {
        return Err(CommandError::UnknownRoom { room });
    }
    if !person.is_adult() {
        return Err(CommandError::ResidentIsChild { resident });
    }
    if !has_place(state, registry, room, &[resident]) {
        return Err(CommandError::RoomFull { room });
    }
    Ok(())
}

/// True if `room` has a free place once the residents of `leaving` are out of it: fewer
/// other residents than its capacity, or an incident in progress, which lets residents in
/// beyond the capacity (GAME_RULES § 3.3 and § 6.2). False for an unknown room.
pub(crate) fn has_place(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    leaving: &[ResidentId],
) -> bool {
    let Some(instance) = state.room(room) else {
        return false;
    };
    if state.has_incident(room) {
        return true;
    }
    let capacity = queries::room_capacity(state, registry, room).unwrap_or(0);
    let others = instance
        .residents()
        .iter()
        .filter(|id| !leaving.contains(id))
        .count();
    u32::try_from(others).unwrap_or(u32::MAX) < capacity
}

/// Moves the resident and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId, room: Option<RoomId>) {
    ctx.state.assign(resident, room);
    ctx.events
        .push(SimEvent::ResidentAssigned { resident, room });
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    fn assign(resident: u32, room: Option<u32>) -> Command {
        Command::AssignResident {
            resident: ResidentId(resident),
            room: room.map(RoomId),
        }
    }

    /// New game with a generator (room 9, 1 module, capacity 2) on columns 4 to 6.
    fn sim_with_generator() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.drain_events();
        sim
    }

    fn residents_of(sim: &Simulation, room: u32) -> Vec<ResidentId> {
        let room = sim.state().room(RoomId(room)).unwrap();
        room.residents().iter().copied().collect()
    }

    #[test]
    fn resident_is_assigned_to_a_room() {
        let mut sim = sim_with_generator();
        sim.apply(assign(3, Some(9))).unwrap();
        assert_eq!(
            sim.state().resident(ResidentId(3)).unwrap().room(),
            Some(RoomId(9))
        );
        assert_eq!(residents_of(&sim, 9), [ResidentId(3)]);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentAssigned {
                resident: ResidentId(3),
                room: Some(RoomId(9))
            }]
        );
    }

    #[test]
    fn resident_moves_from_one_room_to_another() {
        let mut sim = sim_with_generator();
        sim.apply(assign(3, Some(9))).unwrap();
        // The entrance (room 1) holds 2 residents per module.
        sim.apply(assign(3, Some(1))).unwrap();
        assert_eq!(residents_of(&sim, 9), []);
        assert_eq!(residents_of(&sim, 1), [ResidentId(3)]);
    }

    #[test]
    fn resident_is_unassigned_back_to_the_entrance() {
        let mut sim = sim_with_generator();
        sim.apply(assign(3, Some(9))).unwrap();
        sim.drain_events();
        sim.apply(assign(3, None)).unwrap();
        assert_eq!(sim.state().resident(ResidentId(3)).unwrap().room(), None);
        assert_eq!(residents_of(&sim, 9), []);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentAssigned {
                resident: ResidentId(3),
                room: None
            }]
        );
    }

    #[test]
    fn full_room_is_refused() {
        let mut sim = sim_with_generator();
        // Capacity: 2 residents per module × 1 module = 2.
        sim.apply(assign(3, Some(9))).unwrap();
        sim.apply(assign(4, Some(9))).unwrap();
        let error = sim.apply(assign(5, Some(9))).unwrap_err();
        assert_eq!(error, CommandError::RoomFull { room: RoomId(9) });
        assert_eq!(error.code(), "room_full");
        // A resident already there keeps its place.
        sim.apply(assign(4, Some(9))).unwrap();
        assert_eq!(residents_of(&sim, 9), [ResidentId(3), ResidentId(4)]);
    }

    #[test]
    fn room_with_an_incident_takes_residents_above_its_capacity() {
        let mut sim = sim_with_generator();
        sim.apply(assign(3, Some(9))).unwrap();
        sim.apply(assign(4, Some(9))).unwrap();
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        // Capacity 2, but the fire lets helpers in (GAME_RULES § 6.2).
        sim.apply(assign(5, Some(9))).unwrap();
        sim.apply(assign(6, Some(9))).unwrap();
        assert_eq!(
            residents_of(&sim, 9),
            [ResidentId(3), ResidentId(4), ResidentId(5), ResidentId(6)]
        );
        // Once the fire is over, the room is full again: nobody else gets in.
        sim.state_mut().incidents.clear();
        let error = sim.apply(assign(7, Some(9))).unwrap_err();
        assert_eq!(error, CommandError::RoomFull { room: RoomId(9) });
    }

    #[test]
    fn merged_room_has_the_capacity_of_its_modules() {
        let mut sim = sim_with_generator();
        sim.apply(assign(3, Some(9))).unwrap();
        sim.apply(assign(4, Some(9))).unwrap();
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 7,
        })
        .unwrap();
        // 2 × 2 modules = 4 places.
        sim.apply(assign(5, Some(9))).unwrap();
        sim.apply(assign(6, Some(9))).unwrap();
        let error = sim.apply(assign(7, Some(9))).unwrap_err();
        assert_eq!(error, CommandError::RoomFull { room: RoomId(9) });
    }

    #[test]
    fn residents_of_an_absorbed_room_follow_the_merge() {
        let mut sim = sim_with_generator(); // 1 000 − 100 = 900
        let resource = id("test:cells");
        let amount = units(200);
        sim.apply(Command::TestAdjustStock { resource, amount })
            .unwrap(); // 1 100
        sim.apply(Command::UpgradeRoom { room: RoomId(9) }).unwrap(); // − 400 = 700
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 7,
        })
        .unwrap(); // room 10, level 1: − 125 = 575
        sim.apply(assign(3, Some(10))).unwrap();
        sim.apply(Command::UpgradeRoom { room: RoomId(10) })
            .unwrap(); // − 400 = 175
        // Room 10 merged into room 9: the resident follows.
        assert_eq!(
            sim.state().resident(ResidentId(3)).unwrap().room(),
            Some(RoomId(9))
        );
        assert_eq!(residents_of(&sim, 9), [ResidentId(3)]);
    }

    #[test]
    fn unknown_resident_or_room_is_refused() {
        let mut sim = sim_with_generator();
        let error = sim.apply(assign(99, Some(9))).unwrap_err();
        assert_eq!(
            error,
            CommandError::UnknownResident {
                resident: ResidentId(99)
            }
        );
        assert_eq!(error.code(), "unknown_resident");
        let error = sim.apply(assign(3, Some(99))).unwrap_err();
        assert_eq!(error, CommandError::UnknownRoom { room: RoomId(99) });
    }

    #[test]
    fn a_child_cannot_work_but_can_go_back_to_the_entrance() {
        let mut sim = fixture_sim("test_minimal");
        let resident = ResidentId(3);
        sim.state_mut().residents.get_mut(&resident).unwrap().stage = crate::model::Stage::Child {
            grows_at: crate::units::Ms::from_seconds(10),
        };
        let error = sim
            .apply(Command::AssignResident {
                resident,
                room: Some(RoomId(1)),
            })
            .unwrap_err();
        assert_eq!(error, CommandError::ResidentIsChild { resident });
        assert_eq!(error.code(), "resident_is_child");
        sim.apply(Command::AssignResident {
            resident,
            room: None,
        })
        .unwrap();
        let swap = sim
            .apply(Command::SwapResident {
                resident,
                room: RoomId(1),
            })
            .unwrap_err();
        assert_eq!(swap, CommandError::ResidentIsChild { resident });
    }
}
