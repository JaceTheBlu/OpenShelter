//! Automatic merging of adjacent rooms (GAME_RULES § 1.3).
//!
//! Called after a room is built and after it is upgraded. Not a command of its own.

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::FallenPlace;
use crate::model::{Cell, MAX_MODULES, Occupant};
use crate::state::GameState;
use crate::systems::TickContext;
use crate::systems::visitor;

/// Merges `room` with the room on its left, then with the room on its right, when they
/// can merge (same type, same level, mergeable type, 3 modules at most together).
///
/// The room with the lower identifier (the older one) is kept and absorbs the other; it
/// keeps the residents of both. One `RoomMerged` event per merge.
pub(crate) fn merge_around(ctx: &mut TickContext<'_>, room: RoomId) {
    let mut current = room;
    for side in [Side::Left, Side::Right] {
        if let Some(other) = mergeable_neighbor(ctx.state, ctx.registry, current, side) {
            current = merge(ctx, current, other);
        }
    }
}

/// Side of a room.
#[derive(Debug, Clone, Copy)]
enum Side {
    Left,
    Right,
}

/// The room just on `side` of `room`, if both can merge.
fn mergeable_neighbor(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    side: Side,
) -> Option<RoomId> {
    let this = state.room(room)?;
    let column = match side {
        Side::Left => this.column().checked_sub(1)?,
        Side::Right => this.column().checked_add(this.width())?,
    };
    let Some(Occupant::Room(other)) = state.grid().occupant(Cell::new(column, this.floor())) else {
        return None;
    };
    let other_room = state.room(other)?;
    let mergeable = registry.room(this.def()).is_some_and(|def| def.mergeable);
    let fits = this.modules().saturating_add(other_room.modules()) <= MAX_MODULES;
    let same = other_room.def() == this.def() && other_room.level() == this.level();
    // A room with an incident does not merge (docs/QUESTIONS.md Q-015).
    // Nor a workshop with a craft (GAME_RULES § 10.5).
    let calm = !state.has_incident(room)
        && !state.has_incident(other)
        && state.craft(room).is_none()
        && state.craft(other).is_none();
    (mergeable && fits && same && calm).then_some(other)
}

/// Merges `a` and `b` (adjacent, checked by the caller) into the older one; returns it.
fn merge(ctx: &mut TickContext<'_>, a: RoomId, b: RoomId) -> RoomId {
    let (kept, absorbed) = if a < b { (a, b) } else { (b, a) };
    let Some(gone) = ctx.state.rooms.remove(&absorbed) else {
        return a;
    };
    let Some(room) = ctx.state.rooms.get_mut(&kept) else {
        return a;
    };
    room.column = room.column.min(gone.column);
    room.modules = room.modules.saturating_add(gone.modules);
    // Each room holds at most its capacity (`residents_per_module × modules`) except during
    // an incident, and rooms with an incident do not merge: the union fits in the capacity
    // of the merged room (sum of both). A room left above its capacity by an incident
    // keeps everyone (docs/QUESTIONS.md Q-008 and Q-015).
    room.residents.extend(gone.residents.iter().copied());
    for resident in &gone.residents {
        if let Some(resident) = ctx.state.residents.get_mut(resident) {
            resident.room = Some(kept);
        }
    }
    for fallen in ctx.state.fallen.values_mut() {
        if fallen.place == Some(FallenPlace::Room(absorbed)) {
            fallen.place = Some(FallenPlace::Room(kept));
        }
    }
    ctx.state.rebuild_cache(ctx.registry);
    visitor::room_gone(ctx, absorbed, Some(kept));
    ctx.events.push(SimEvent::RoomMerged {
        room: kept,
        absorbed,
    });
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::ids::ResidentId;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id};

    fn build(sim: &mut Simulation, def: &str, column: u8) {
        let def = id(def);
        sim.apply(Command::BuildRoom {
            def,
            floor: 0,
            column,
        })
        .unwrap();
    }

    fn modules_at(sim: &Simulation, column: u8) -> (RoomId, u8, u8) {
        let room = sim.state().room_at(column, 0).unwrap();
        (room.id(), room.column(), room.modules())
    }

    #[test]
    fn two_rooms_of_one_module_merge_into_two_modules() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // id 9
        build(&mut sim, "test:generator", 7); // id 10, absorbed by 9
        assert_eq!(modules_at(&sim, 8), (RoomId(9), 4, 2));
        assert_eq!(sim.state().room(RoomId(10)), None);
        let events = sim.drain_events();
        assert_eq!(
            events.last(),
            Some(&SimEvent::RoomMerged {
                room: RoomId(9),
                absorbed: RoomId(10)
            })
        );
    }

    #[test]
    fn kept_room_keeps_its_production_state() {
        use crate::model::RoomState;
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // id 9
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Ready;
        build(&mut sim, "test:generator", 7); // id 10, absorbed by 9 (docs/QUESTIONS.md Q-011)
        assert_eq!(
            sim.state().room(RoomId(9)).unwrap().state(),
            RoomState::Ready
        );
    }

    #[test]
    fn room_of_two_modules_and_one_module_merge_into_three() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4);
        build(&mut sim, "test:generator", 7);
        build(&mut sim, "test:generator", 10);
        // 2 + 1 = 3 modules, columns 4 to 12.
        assert_eq!(modules_at(&sim, 12), (RoomId(9), 4, 3));
        assert_eq!(sim.state().rooms().count(), 2);
    }

    #[test]
    fn room_built_between_two_rooms_merges_with_both() {
        let mut sim = fixture_sim("test_minimal");
        // Reach column 13 of floor 0 from floor 1, so that two generators can stand on
        // floor 0 with a gap of one module between them.
        sim.apply(Command::BuildElevator {
            floor: 1,
            column: 3,
        })
        .unwrap(); // id 9
        for column in [4, 7, 10] {
            let def = id("test:kitchen"); // ids 10, 11, 12: merged into 10
            sim.apply(Command::BuildRoom {
                def,
                floor: 1,
                column,
            })
            .unwrap();
        }
        sim.apply(Command::BuildElevator {
            floor: 1,
            column: 13,
        })
        .unwrap(); // id 13
        sim.apply(Command::BuildElevator {
            floor: 0,
            column: 13,
        })
        .unwrap(); // id 14
        build(&mut sim, "test:generator", 4); // id 15, columns 4 to 6
        build(&mut sim, "test:generator", 10); // id 16, columns 10 to 12
        sim.drain_events();
        build(&mut sim, "test:generator", 7); // id 17, in the middle
        // 17 merges with 15 on its left (15 is kept), then 15 with 16 on its right.
        assert_eq!(modules_at(&sim, 7), (RoomId(15), 4, 3));
        assert_eq!(
            sim.drain_events(),
            [
                SimEvent::RoomBuilt { room: RoomId(17) },
                SimEvent::RoomMerged {
                    room: RoomId(15),
                    absorbed: RoomId(17)
                },
                SimEvent::RoomMerged {
                    room: RoomId(15),
                    absorbed: RoomId(16)
                },
            ]
        );
    }

    #[test]
    fn rooms_do_not_merge_beyond_three_modules() {
        let mut sim = fixture_sim("test_minimal");
        for column in [4, 7, 10, 13] {
            build(&mut sim, "test:generator", column);
        }
        // 3 modules on columns 4 to 12; the fourth module stays a room of its own.
        assert_eq!(modules_at(&sim, 4), (RoomId(9), 4, 3));
        assert_eq!(modules_at(&sim, 13), (RoomId(12), 13, 1));
    }

    #[test]
    fn unmergeable_room_type_does_not_merge() {
        let mut sim = fixture_sim("test_unmergeable");
        build(&mut sim, "test:lounge", 4);
        build(&mut sim, "test:lounge", 7);
        assert_eq!(modules_at(&sim, 4), (RoomId(9), 4, 1));
        assert_eq!(modules_at(&sim, 7), (RoomId(10), 7, 1));
    }

    #[test]
    fn rooms_of_different_types_do_not_merge() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4);
        build(&mut sim, "test:kitchen", 7);
        assert_eq!(sim.state().rooms().count(), 3);
    }

    #[test]
    fn rooms_of_different_levels_merge_once_they_have_the_same_level() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // id 9
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().level = 2;
        build(&mut sim, "test:generator", 7); // id 10, level 1: no merge
        assert_eq!(modules_at(&sim, 7), (RoomId(10), 7, 1));
        let state = sim.state_mut();
        state
            .rooms
            .get_mut(&RoomId(9))
            .unwrap()
            .residents
            .insert(ResidentId(100));
        let room = state.rooms.get_mut(&RoomId(10)).unwrap();
        room.residents.insert(ResidentId(101));
        // What an upgrade of room 10 to level 2 does (T1.04).
        room.level = 2;
        sim.run_system(|ctx| merge_around(ctx, RoomId(10)));
        let merged = sim.state().room(RoomId(9)).unwrap();
        assert_eq!((merged.modules(), merged.level()), (2, 2));
        let residents: Vec<_> = merged.residents().iter().copied().collect();
        assert_eq!(residents, [ResidentId(100), ResidentId(101)]);
    }
}
