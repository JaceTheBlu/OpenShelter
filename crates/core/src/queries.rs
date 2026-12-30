//! Read-only queries for the interface (docs/ARCHITECTURE.md § 3.10).
//!
//! The interface never computes a rule itself: it asks these functions.

use crate::commands::{build_elevator, build_room};
use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::{ContentId, ResidentId, RoomId};
use crate::model::Cell;
use crate::state::GameState;
use crate::units::Milli;

/// Cost of the next room of type `def` (GAME_RULES § 1.4):
/// `build_cost_base + build_cost_step × modules of this type already built`.
/// `None` for an unknown room type.
#[must_use]
pub fn build_cost(state: &GameState, registry: &Registry, def: &ContentId) -> Option<Milli> {
    let room = registry.room(def)?;
    let modules: i64 = state
        .rooms()
        .filter(|r| r.def() == def)
        .map(|r| i64::from(r.modules()))
        .sum();
    Some(room.build_cost_base + room.build_cost_step * modules)
}

/// Cost of an elevator (`rules.elevator_cost`, GAME_RULES § 1.4).
#[must_use]
pub fn elevator_cost(registry: &Registry) -> Milli {
    registry.rules().elevator_cost
}

/// Cost of raising `room` to its next level (GAME_RULES § 1.4):
/// `upgrade_cost(next level) × modules`. `None` for an unknown room or one at the last level.
#[must_use]
pub fn upgrade_cost(state: &GameState, registry: &Registry, room: RoomId) -> Option<Milli> {
    let instance = state.room(room)?;
    let def = registry.room(instance.def())?;
    let per_module = *def.upgrade_cost.get(instance.level().checked_add(1)?)?;
    Some(per_module * i64::from(instance.modules()))
}

/// Currency given back when `room` is destroyed (GAME_RULES § 1.4): `refund_percent` of the
/// current build cost of a module of its type ([`build_cost`]), times its modules, rounded
/// down to a whole unit (see docs/QUESTIONS.md Q-009). `None` for an unknown room.
#[must_use]
pub fn destroy_refund(state: &GameState, registry: &Registry, room: RoomId) -> Option<Milli> {
    let instance = state.room(room)?;
    let module_cost = build_cost(state, registry, instance.def())?;
    let total = (module_cost * i64::from(instance.modules())).scale_bp(registry.rules().refund);
    Some(Milli::from_units(total.whole_units()))
}

/// Number of residents `room` can hold (GAME_RULES § 3.3): `residents_per_module × modules`.
/// `None` for an unknown room.
#[must_use]
pub fn room_capacity(state: &GameState, registry: &Registry, room: RoomId) -> Option<u32> {
    let instance = state.room(room)?;
    let def = registry.room(instance.def())?;
    Some(
        def.residents_per_module
            .saturating_mul(u32::from(instance.modules())),
    )
}

/// Effective value of `aptitude` for `resident` (GAME_RULES § 3.1): base plus bonus, each
/// bounded by `aptitudes.json`. `None` for an unknown resident or aptitude.
#[must_use]
pub fn effective_aptitude(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    aptitude: &ContentId,
) -> Option<u32> {
    registry.aptitude(aptitude)?;
    let bounds = registry.aptitude_bounds()?;
    Some(
        state
            .resident(resident)?
            .effective_aptitude(aptitude, bounds),
    )
}

/// Total effective fortune (`rules.fortune_aptitude`) of the residents of `room`, and
/// their number (GAME_RULES § 4.3 and § 4.4). The total is 0 without a fortune aptitude.
pub(crate) fn fortune_of(state: &GameState, registry: &Registry, room: RoomId) -> (u64, u64) {
    let Some(instance) = state.room(room) else {
        return (0, 0);
    };
    let fortune = registry.rules().fortune_aptitude.as_ref();
    let bounds = registry.aptitude_bounds();
    let mut total: u64 = 0;
    let mut present: u64 = 0;
    for resident in instance
        .residents()
        .iter()
        .filter_map(|id| state.resident(*id))
    {
        if let (Some(fortune), Some(bounds)) = (fortune, bounds) {
            let value = resident.effective_aptitude(fortune, bounds);
            total = total.saturating_add(u64::from(value));
        }
        present = present.saturating_add(1);
    }
    (total, present)
}

/// Cells where a room of one module can start (leftmost cell), following the placement
/// rules of GAME_RULES § 1.2 (free cells inside the grid, touching something on the floor).
/// The cost and the unlocking are not checked here: see [`build_cost`].
#[must_use]
pub fn room_placements(state: &GameState) -> Vec<Cell> {
    cells(state)
        .filter(|cell| build_room::check_placement(state, cell.column, cell.floor).is_ok())
        .collect()
}

/// Cells where an elevator can be placed (GAME_RULES § 1.2), cost not checked.
#[must_use]
pub fn elevator_placements(state: &GameState) -> Vec<Cell> {
    cells(state)
        .filter(|cell| build_elevator::check_placement(state, cell.column, cell.floor).is_ok())
        .collect()
}

/// Refuses with `NotEnoughCurrency` if the player has less than `needed`.
pub(crate) fn check_currency(
    state: &GameState,
    registry: &Registry,
    needed: Milli,
) -> Result<(), CommandError> {
    let available = state.stock(&registry.rules().currency);
    if available < needed {
        return Err(CommandError::NotEnoughCurrency { needed, available });
    }
    Ok(())
}

/// Every cell of the grid, floor by floor, left to right.
fn cells(state: &GameState) -> impl Iterator<Item = Cell> {
    let grid = state.grid();
    (0..grid.floors()).flat_map(move |floor| (0..grid.columns()).map(move |c| Cell::new(c, floor)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::test_support::{fixture_sim, id, units};

    #[test]
    fn build_cost_counts_the_modules_of_the_type() {
        let mut sim = fixture_sim("test_minimal");
        let generator = id("test:generator");
        // No generator: 100 + 25 × 0 = 100.
        assert_eq!(
            build_cost(sim.state(), sim.registry(), &generator),
            Some(units(100))
        );
        sim.apply(Command::BuildRoom {
            def: generator.clone(),
            floor: 0,
            column: 4,
        })
        .unwrap();
        // One module: 100 + 25 × 1 = 125.
        assert_eq!(
            build_cost(sim.state(), sim.registry(), &generator),
            Some(units(125))
        );
        assert_eq!(
            build_cost(sim.state(), sim.registry(), &id("test:castle")),
            None
        );
        assert_eq!(elevator_cost(sim.registry()), units(50));
    }

    #[test]
    fn upgrade_cost_and_refund_of_a_room() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        let room = RoomId(9);
        // Level 1 to 2: 400 × 1 module.
        assert_eq!(
            upgrade_cost(sim.state(), sim.registry(), room),
            Some(units(400))
        );
        // 50 % of (100 + 25 × 1) = 62.5, rounded down to 62.
        assert_eq!(
            destroy_refund(sim.state(), sim.registry(), room),
            Some(units(62))
        );
        assert_eq!(upgrade_cost(sim.state(), sim.registry(), RoomId(99)), None);
        assert_eq!(
            destroy_refund(sim.state(), sim.registry(), RoomId(99)),
            None
        );
        sim.state_mut().rooms.get_mut(&room).unwrap().level = 3;
        assert_eq!(upgrade_cost(sim.state(), sim.registry(), room), None);
    }

    #[test]
    fn room_capacity_is_two_per_module() {
        let sim = fixture_sim("test_minimal");
        // The entrance: residents_per_module 2 × 1 module.
        assert_eq!(
            room_capacity(sim.state(), sim.registry(), RoomId(1)),
            Some(2)
        );
        assert_eq!(room_capacity(sim.state(), sim.registry(), RoomId(99)), None);
    }

    #[test]
    fn effective_aptitude_is_the_bounded_base_value() {
        let mut sim = fixture_sim("test_minimal");
        let vigor = id("test:vigor");
        let resident = ResidentId(3);
        let base = sim
            .state()
            .resident(resident)
            .unwrap()
            .base_aptitude(&vigor);
        // No equipment in phase 1: effective = base (1 to 3).
        let value = effective_aptitude(sim.state(), sim.registry(), resident, &vigor);
        assert_eq!(value, Some(base));
        // Bounds of test_minimal: base 1 to 10, bonus up to 5.
        let aptitudes = &mut sim
            .state_mut()
            .residents
            .get_mut(&resident)
            .unwrap()
            .aptitudes;
        aptitudes.insert(vigor.clone(), 12);
        let value = effective_aptitude(sim.state(), sim.registry(), resident, &vigor);
        assert_eq!(value, Some(10));
        let aptitudes = &mut sim
            .state_mut()
            .residents
            .get_mut(&resident)
            .unwrap()
            .aptitudes;
        aptitudes.insert(vigor.clone(), 0);
        let value = effective_aptitude(sim.state(), sim.registry(), resident, &vigor);
        assert_eq!(value, Some(1));
        let unknown = effective_aptitude(sim.state(), sim.registry(), resident, &id("test:luck"));
        assert_eq!(unknown, None);
        let nobody = effective_aptitude(sim.state(), sim.registry(), ResidentId(99), &vigor);
        assert_eq!(nobody, None);
    }

    #[test]
    fn room_placements_of_a_new_game_touch_the_first_elevator() {
        let sim = fixture_sim("test_minimal");
        // Only columns 4 to 6 of floor 0 touch something (the elevator of column 3).
        assert_eq!(room_placements(sim.state()), [Cell::new(4, 0)]);
    }

    #[test]
    fn elevator_placements_of_a_new_game() {
        let sim = fixture_sim("test_minimal");
        // Beside the elevator (column 4 of floor 0) and below it (column 3 of floor 1).
        assert_eq!(
            elevator_placements(sim.state()),
            [Cell::new(4, 0), Cell::new(3, 1)]
        );
    }
}
