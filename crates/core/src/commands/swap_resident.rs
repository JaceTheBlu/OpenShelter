//! `SwapResident`: sends a resident into a full room in place of its least fit resident, who
//! takes the original place of the first one (GAME_RULES § 3.3, « Échange »).

use crate::commands::assign_resident::has_place;
use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ResidentId, RoomId};
use crate::state::GameState;
use crate::systems::TickContext;

/// What a swap does: who leaves the room and where it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swap {
    /// Resident of the room who leaves it: the least fit.
    pub evicted: ResidentId,
    /// Room of the evicted resident after the swap; `None`: unassigned (entrance).
    pub destination: Option<RoomId>,
}

/// Plans the swap of `resident` into `room`, without changing anything.
///
/// Checks, in this order: the resident exists, the room exists, the resident is an adult
/// (`resident_is_child`), the resident is not already
/// in the room (`same_room`), the room has no free place for it and no incident in progress
/// (`room_not_full`: a plain assignment is enough), the room has a place once its least fit
/// resident is out (`room_full` otherwise: capacity exceeded, or no resident at all).
///
/// The least fit resident has the lowest effective value of the main aptitude of the room;
/// ties, and a room without main aptitude, go to the smallest identifier. It goes to the
/// original room of `resident` if `resident` had one and it has a place there once
/// `resident` is out, else it is unassigned.
pub(crate) fn plan(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    room: RoomId,
) -> Result<Swap, CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    let Some(target) = state.room(room) else {
        return Err(CommandError::UnknownRoom { room });
    };
    if !person.is_adult() {
        return Err(CommandError::ResidentIsChild { resident });
    }
    if person.room() == Some(room) {
        return Err(CommandError::SameRoom { room });
    }
    if has_place(state, registry, room, &[resident]) {
        return Err(CommandError::RoomNotFull { room });
    }
    let aptitude = registry
        .room(target.def())
        .and_then(|def| def.aptitude.as_ref());
    let bounds = registry.aptitude_bounds();
    let fit = |id: ResidentId| match (aptitude, bounds, state.resident(id)) {
        (Some(aptitude), Some(bounds), Some(other)) => other.effective_aptitude(aptitude, bounds),
        _ => 0,
    };
    let evicted = target
        .residents()
        .iter()
        .copied()
        .min_by_key(|id| (fit(*id), *id))
        .ok_or(CommandError::RoomFull { room })?;
    if !has_place(state, registry, room, &[resident, evicted]) {
        return Err(CommandError::RoomFull { room });
    }
    let destination = person
        .room()
        .filter(|origin| has_place(state, registry, *origin, &[resident, evicted]));
    Ok(Swap {
        evicted,
        destination,
    })
}

/// Checks that the swap of `resident` into `room` can be made ([`plan`]). Changes nothing.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    room: RoomId,
) -> Result<(), CommandError> {
    plan(state, registry, resident, room).map(|_| ())
}

/// Makes the swap that [`validate`] accepted and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId, room: RoomId) {
    let Ok(swap) = plan(ctx.state, ctx.registry, resident, room) else {
        return;
    };
    ctx.state.assign(resident, Some(room));
    ctx.state.assign(swap.evicted, swap.destination);
    ctx.events.push(SimEvent::ResidentsSwapped {
        resident,
        room,
        evicted: swap.evicted,
        evicted_to: swap.destination,
    });
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id};

    /// New game with a generator (room 9, vigor, 2 places) on columns 4 to 6 and a kitchen
    /// (room 10, dexterity, 2 places) on columns 7 to 9. Residents 3 to 8 have every
    /// aptitude at 1 but the vigor of `vigor` (resident 3 first).
    fn sim_with_rooms(vigor: [u32; 6]) -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        for (def, column) in [("test:generator", 4), ("test:kitchen", 7)] {
            sim.apply(Command::BuildRoom {
                def: id(def),
                floor: 0,
                column,
            })
            .unwrap();
        }
        let aptitudes: Vec<_> = sim.registry().aptitudes().map(|a| a.id.clone()).collect();
        for (resident, value) in (3..9).zip(vigor) {
            let person = sim
                .state_mut()
                .residents
                .get_mut(&ResidentId(resident))
                .unwrap();
            for aptitude in &aptitudes {
                person.aptitudes.insert(aptitude.clone(), 1);
            }
            person.aptitudes.insert(id("test:vigor"), value);
        }
        sim.drain_events();
        sim
    }

    fn assign(sim: &mut Simulation, resident: u32, room: Option<u32>) {
        sim.apply(Command::AssignResident {
            resident: ResidentId(resident),
            room: room.map(RoomId),
        })
        .unwrap();
    }

    fn swap(resident: u32, room: u32) -> Command {
        Command::SwapResident {
            resident: ResidentId(resident),
            room: RoomId(room),
        }
    }

    fn room_of(sim: &Simulation, resident: u32) -> Option<RoomId> {
        sim.state().resident(ResidentId(resident)).unwrap().room()
    }

    fn residents_of(sim: &Simulation, room: u32) -> Vec<ResidentId> {
        let room = sim.state().room(RoomId(room)).unwrap();
        room.residents().iter().copied().collect()
    }

    #[test]
    fn swap_evicts_the_least_fit_resident_to_the_original_room() {
        // Vigor: 3 → 5, 4 → 2, 5 → 7.
        let mut sim = sim_with_rooms([5, 2, 7, 1, 1, 1]);
        assign(&mut sim, 3, Some(9));
        assign(&mut sim, 4, Some(9));
        assign(&mut sim, 5, Some(10));
        sim.drain_events();
        sim.apply(swap(5, 9)).unwrap();
        // Resident 4 (vigor 2 < 5) leaves the generator for the kitchen, place of resident 5.
        assert_eq!(residents_of(&sim, 9), [ResidentId(3), ResidentId(5)]);
        assert_eq!(residents_of(&sim, 10), [ResidentId(4)]);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentsSwapped {
                resident: ResidentId(5),
                room: RoomId(9),
                evicted: ResidentId(4),
                evicted_to: Some(RoomId(10)),
            }]
        );
    }

    #[test]
    fn tie_goes_to_the_smallest_identifier() {
        // Vigor 2 for residents 3 and 4.
        let mut sim = sim_with_rooms([2, 2, 1, 1, 1, 1]);
        assign(&mut sim, 4, Some(9));
        assign(&mut sim, 3, Some(9));
        sim.apply(swap(5, 9)).unwrap();
        assert_eq!(residents_of(&sim, 9), [ResidentId(4), ResidentId(5)]);
        assert_eq!(room_of(&sim, 3), None);
    }

    #[test]
    fn resident_from_the_entrance_sends_the_evicted_one_to_the_entrance() {
        let mut sim = sim_with_rooms([3, 1, 4, 1, 1, 1]);
        assign(&mut sim, 3, Some(9));
        assign(&mut sim, 4, Some(9));
        // Resident 5 has no room: resident 4 (vigor 1) is unassigned.
        sim.apply(swap(5, 9)).unwrap();
        assert_eq!(residents_of(&sim, 9), [ResidentId(3), ResidentId(5)]);
        assert_eq!(room_of(&sim, 4), None);
    }

    #[test]
    fn room_without_aptitude_evicts_the_smallest_identifier() {
        let mut sim = sim_with_rooms([9, 1, 1, 1, 1, 1]);
        // The entrance (room 1, no main aptitude) holds 2 residents.
        assign(&mut sim, 3, Some(1));
        assign(&mut sim, 4, Some(1));
        assign(&mut sim, 5, Some(9));
        sim.apply(swap(5, 1)).unwrap();
        assert_eq!(residents_of(&sim, 1), [ResidentId(4), ResidentId(5)]);
        assert_eq!(room_of(&sim, 3), Some(RoomId(9)));
    }

    #[test]
    fn evicted_resident_is_unassigned_when_the_original_room_stays_full() {
        let mut sim = sim_with_rooms([1, 1, 1, 2, 3, 1]);
        // The kitchen holds 3 residents for 2 places, after a fire (GAME_RULES § 6.2).
        sim.apply(Command::TestStartIncident {
            room: RoomId(10),
            incident: id("test:fire"),
        })
        .unwrap();
        for resident in [3, 4, 5] {
            assign(&mut sim, resident, Some(10));
        }
        sim.state_mut().incidents.clear();
        assign(&mut sim, 6, Some(9));
        assign(&mut sim, 7, Some(9));
        sim.apply(swap(5, 9)).unwrap();
        // Resident 6 (vigor 2) leaves; the kitchen still has 2 residents for 2 places.
        assert_eq!(residents_of(&sim, 9), [ResidentId(5), ResidentId(7)]);
        assert_eq!(room_of(&sim, 6), None);
    }

    #[test]
    fn refused_swaps_change_nothing() {
        let mut sim = sim_with_rooms([1, 1, 1, 1, 1, 1]);
        assign(&mut sim, 3, Some(9));
        let before = sim.state().hash();
        // A free place: a plain assignment is enough.
        let error = sim.apply(swap(4, 9)).unwrap_err();
        assert_eq!(error, CommandError::RoomNotFull { room: RoomId(9) });
        assert_eq!(error.code(), "room_not_full");
        let error = sim.apply(swap(3, 9)).unwrap_err();
        assert_eq!(error, CommandError::SameRoom { room: RoomId(9) });
        assert_eq!(error.code(), "same_room");
        let error = sim.apply(swap(99, 9)).unwrap_err();
        assert_eq!(
            error,
            CommandError::UnknownResident {
                resident: ResidentId(99)
            }
        );
        let error = sim.apply(swap(4, 99)).unwrap_err();
        assert_eq!(error, CommandError::UnknownRoom { room: RoomId(99) });
        assert_eq!(sim.state().hash(), before);
    }

    #[test]
    fn room_with_an_incident_or_above_its_capacity_is_refused() {
        let mut sim = sim_with_rooms([1, 1, 1, 1, 1, 1]);
        assign(&mut sim, 3, Some(9));
        assign(&mut sim, 4, Some(9));
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        // During the fire, residents get in beyond the capacity: no swap.
        let error = sim.apply(swap(5, 9)).unwrap_err();
        assert_eq!(error, CommandError::RoomNotFull { room: RoomId(9) });
        assign(&mut sim, 5, Some(9));
        sim.state_mut().incidents.clear();
        // 3 residents for 2 places: one out is not enough.
        let error = sim.apply(swap(6, 9)).unwrap_err();
        assert_eq!(error, CommandError::RoomFull { room: RoomId(9) });
    }
}
