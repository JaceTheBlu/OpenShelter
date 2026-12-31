//! `BuildRoom`: builds a room of one module (GAME_RULES § 1.2 and § 1.4).

use crate::data::Registry;
use crate::data::defs::RoomDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::model::{Cell, MODULE_COLUMNS, Room};
use crate::queries;
use crate::state::GameState;
use crate::systems::{TickContext, unlocks};

/// Checks, in this order: the room type exists and can be built, it is unlocked, its cells
/// are inside the grid and free, it touches something on its floor, the player can pay.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    def: &ContentId,
    column: u8,
    floor: u8,
) -> Result<(), CommandError> {
    let room = buildable_def(registry, def)?;
    if unlocks::is_unlocked(state, registry, def) == Some(false) {
        return Err(CommandError::RoomLocked {
            def: def.clone(),
            unlock_population: room.unlock_population,
        });
    }
    if let Some(max) = room.max_count {
        // A merged room counts once (GAME_RULES § 11.7).
        let built = state.rooms().filter(|other| other.def() == def).count();
        if u32::try_from(built).unwrap_or(u32::MAX) >= max {
            return Err(CommandError::RoomLimitReached {
                def: def.clone(),
                max,
            });
        }
    }
    check_placement(state, column, floor)?;
    let needed = queries::build_cost(state, registry, def).unwrap_or_default();
    queries::check_currency(state, registry, needed)
}

/// Pays the cost, places the room and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, def: ContentId, column: u8, floor: u8) {
    let cost = queries::build_cost(ctx.state, ctx.registry, &def).unwrap_or_default();
    ctx.state.pay(ctx.registry, cost);
    let room = RoomId(ctx.state.next_id());
    ctx.state
        .rooms
        .insert(room, Room::new(room, def, column, floor));
    ctx.state.rebuild_cache(ctx.registry);
    ctx.events.push(SimEvent::RoomBuilt { room });
    super::merge::merge_around(ctx, room);
}

/// The room type `def`, if it exists and is not the entrance (created with the game).
fn buildable_def<'a>(registry: &'a Registry, def: &ContentId) -> Result<&'a RoomDef, CommandError> {
    let Some(room) = registry.room(def) else {
        return Err(CommandError::UnknownRoomType { def: def.clone() });
    };
    if queries::is_room_buildable(registry, def) == Some(false) {
        return Err(CommandError::NotBuildable { def: def.clone() });
    }
    Ok(room)
}

/// Placement rules 1 and 2 of GAME_RULES § 1.2 for one module from `column` on `floor`.
pub(crate) fn check_placement(
    state: &GameState,
    column: u8,
    floor: u8,
) -> Result<(), CommandError> {
    let grid = state.grid();
    let inside = column
        .checked_add(MODULE_COLUMNS - 1)
        .is_some_and(|last| grid.contains(Cell::new(last, floor)));
    if !inside {
        return Err(CommandError::OutOfGrid { column, floor });
    }
    if !grid.is_span_free(column, floor, MODULE_COLUMNS) {
        return Err(CommandError::CellOccupied { column, floor });
    }
    let left = column.checked_sub(1);
    let right = column.checked_add(MODULE_COLUMNS);
    let touches = [left, right]
        .into_iter()
        .flatten()
        .any(|c| grid.occupant(Cell::new(c, floor)).is_some());
    if touches {
        Ok(())
    } else {
        Err(CommandError::NotAdjacent { column, floor })
    }
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::RoomId;
    use crate::model::Occupant;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    fn build(def: &str, column: u8, floor: u8) -> Command {
        Command::BuildRoom {
            def: id(def),
            floor,
            column,
        }
    }

    fn cells(sim: &Simulation) -> crate::units::Milli {
        sim.state().stock(&id("test:cells"))
    }

    #[test]
    fn room_next_to_the_first_elevator_is_built_and_paid() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(build("test:generator", 4, 0)).unwrap();
        // Identifiers 1 and 2 are the entrance and the elevator, 3 to 8 the residents.
        let room = sim.state().room(RoomId(9)).unwrap();
        assert_eq!(room.def(), &id("test:generator"));
        assert_eq!((room.column(), room.floor(), room.modules()), (4, 0, 1));
        for column in 4..7 {
            assert_eq!(
                sim.state()
                    .grid()
                    .occupant(crate::model::Cell::new(column, 0)),
                Some(Occupant::Room(RoomId(9)))
            );
        }
        // Cost 100 + 25 × 0 existing modules = 100; 1 000 − 100 = 900.
        assert_eq!(cells(&sim), units(900));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomBuilt { room: RoomId(9) }]
        );
    }

    #[test]
    fn cost_grows_with_the_modules_of_the_same_type() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(build("test:generator", 4, 0)).unwrap();
        sim.apply(build("test:kitchen", 7, 0)).unwrap();
        sim.apply(build("test:generator", 10, 0)).unwrap();
        // Generator 100, kitchen 100 (no kitchen yet), generator 100 + 25 × 1 = 125.
        // 1 000 − 100 − 100 − 125 = 675.
        assert_eq!(cells(&sim), units(675));
    }

    #[test]
    fn room_touching_an_elevator_on_its_right_is_built() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildElevator {
            floor: 1,
            column: 3,
        })
        .unwrap();
        // Columns 0 to 2 of floor 1 touch the new elevator (column 3) on their right.
        sim.apply(build("test:kitchen", 0, 1)).unwrap();
        assert_eq!(
            sim.state().room_at(0, 1).unwrap().def(),
            &id("test:kitchen")
        );
    }

    #[test]
    fn unknown_room_type_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(build("test:castle", 4, 0)).unwrap_err();
        assert_eq!(
            error,
            CommandError::UnknownRoomType {
                def: id("test:castle")
            }
        );
        assert_eq!(error.code(), "unknown_room_type");
    }

    #[test]
    fn entrance_cannot_be_built() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(build("test:entrance", 4, 0)).unwrap_err();
        assert_eq!(
            error,
            CommandError::NotBuildable {
                def: id("test:entrance")
            }
        );
        assert_eq!(error.code(), "not_buildable");
    }

    #[test]
    fn locked_room_type_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        // Storage needs a highest population of 10; no resident has lived here yet (0).
        let error = sim.apply(build("test:storage", 4, 0)).unwrap_err();
        assert_eq!(
            error,
            CommandError::RoomLocked {
                def: id("test:storage"),
                unlock_population: 10
            }
        );
        assert_eq!(error.code(), "room_locked");
    }

    #[test]
    fn room_past_the_grid_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        // 27 columns: columns 25 to 27 do not fit; floor 24 does not exist.
        for (column, floor) in [(25, 0), (4, 24), (255, 0)] {
            let error = sim
                .apply(build("test:generator", column, floor))
                .unwrap_err();
            assert_eq!(error, CommandError::OutOfGrid { column, floor });
            assert_eq!(error.code(), "out_of_grid");
        }
    }

    #[test]
    fn room_on_an_occupied_cell_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        // Columns 2 to 4 overlap the entrance (0 to 2) and the elevator (3).
        let error = sim.apply(build("test:generator", 2, 0)).unwrap_err();
        assert_eq!(
            error,
            CommandError::CellOccupied {
                column: 2,
                floor: 0
            }
        );
        assert_eq!(error.code(), "cell_occupied");
    }

    #[test]
    fn room_that_touches_nothing_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        // Column 5: cell 4 on the left is free. Floor 1: nothing at all.
        for (column, floor) in [(5, 0), (4, 1)] {
            let error = sim
                .apply(build("test:generator", column, floor))
                .unwrap_err();
            assert_eq!(error, CommandError::NotAdjacent { column, floor });
            assert_eq!(error.code(), "not_adjacent");
        }
    }

    #[test]
    fn room_without_enough_currency_is_refused_and_changes_nothing() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::TestAdjustStock {
            resource: id("test:cells"),
            amount: units(-901),
        })
        .unwrap();
        sim.drain_events();
        let before = sim.state().hash();
        // 1 000 − 901 = 99 cells for a cost of 100.
        let error = sim.apply(build("test:generator", 4, 0)).unwrap_err();
        assert_eq!(
            error,
            CommandError::NotEnoughCurrency {
                needed: units(100),
                available: units(99)
            }
        );
        assert_eq!(error.code(), "not_enough_currency");
        assert_eq!(sim.state().hash(), before);
        assert_eq!(sim.drain_events(), []);
    }
}
