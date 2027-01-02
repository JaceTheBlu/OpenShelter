//! Read-only queries for the interface (docs/ARCHITECTURE.md § 3.10).
//!
//! The interface never computes a rule itself: it asks these functions.

use crate::commands::{build_elevator, build_room, start_craft};
use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::{ContentId, ResidentId, RoomId};
use crate::model::{Cell, Item};
use crate::model::{Expedition, Journal};
use crate::state::GameState;
use crate::systems::modes;
use crate::units::{Bp, Milli, Ms};

mod display;
mod extras;
mod family;
mod notifications;
mod outside;
mod quests;
mod risk;
mod upgrade;

pub use display::{
    AptitudeFit, AssignmentOption, BuildOptions, CollectPreview, CycleStatus, SwapPreview,
    TrainingStatus, XpProgress, antirad_preview, aptitude_fit, assignment_options, collect_preview,
    cycle_preview, cycle_status, door_max_health, elevator_build_options, equip_preview,
    incident_max_health, is_room_buildable, medkit_preview, resident_max_health, resident_rarity,
    revive_cost, room_build_options, swap_preview, training_status, xp_progress,
};
pub use extras::{
    AchievementStatus, ObjectiveStatus, RobotStatus, achievement_statuses, current_mode,
    door_next_health, objective_statuses, reroll_delay, reward_resources, robot_status,
};
pub use family::{
    CoupleBond, CoupleStatus, CourtshipBlocker, CourtshipProgress, PlaceLimit, PregnancyStatus,
    couple_status,
};
pub use notifications::{Forecast, ForecastKind, ForecastSubject, notification_forecast};
pub use outside::{DepartureCheck, departure_check, exploration_refusal, recall_duration};
pub use quests::{
    CriticalWindow, accelerator_cost, available_quests, critical_window, is_quest_available,
    quest_record, quest_slots,
};
pub use risk::{Risk, RiskFactor, RiskLevel, RiskReason, expedition_risk, quest_risk};
pub use upgrade::{
    StatChange, StatValue, UpgradePreview, UpgradeStat, UpgradeStatKind, upgrade_preview,
};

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

/// True if the room type `def` is unlocked: the highest population reached is at least its
/// `unlock_population` (GAME_RULES § 7). `None` for an unknown room type.
#[must_use]
pub fn is_room_unlocked(state: &GameState, registry: &Registry, def: &ContentId) -> Option<bool> {
    crate::systems::unlocks::is_unlocked(state, registry, def)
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
/// down to a whole unit (see docs/QUESTIONS.md Q-009). `None` for an unknown room or a room
/// type that cannot be destroyed (the entrance).
#[must_use]
pub fn destroy_refund(state: &GameState, registry: &Registry, room: RoomId) -> Option<Milli> {
    let instance = state.room(room)?;
    if !registry.room(instance.def())?.destructible {
        return None;
    }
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

/// Lowest failure chance of a rush: 5 % (GAME_RULES § 4.4).
const RUSH_MIN_FAIL: Bp = Bp::from_bp(500);
/// Highest failure chance of a rush: 95 % (GAME_RULES § 4.4).
const RUSH_MAX_FAIL: Bp = Bp::from_bp(9_500);
/// Basis points in one percent.
const BP_PER_PERCENT: u32 = 100;

/// Number of rushes of `room` in the last `rules.rush_heat_window` of game time (GAME_RULES
/// § 4.4): rushes less than the window ago. 0 for an unknown room.
#[must_use]
pub fn rush_heat(state: &GameState, registry: &Registry, room: RoomId) -> u32 {
    let Some(instance) = state.room(room) else {
        return 0;
    };
    let window = registry.rules().rush_heat_window;
    let recent = instance
        .rushes()
        .iter()
        .filter(|at| state.time().checked_sub(**at).unwrap_or(Ms::ZERO) < window)
        .count();
    u32::try_from(recent).unwrap_or(u32::MAX)
}

/// Failure chance of a rush of `room` now (GAME_RULES § 4.4):
/// `rush_base_fail + heat × rush_heat_fail − average fortune × rush_fortune_reduction`,
/// bounded to 5 %…95 %. The fortune term is `Σ fortune × reduction / residents`, rounded
/// down (0 without resident). `None` for an unknown room or one without production.
#[must_use]
pub fn rush_fail_chance(state: &GameState, registry: &Registry, room: RoomId) -> Option<Bp> {
    let instance = state.room(room)?;
    registry.room(instance.def())?.production.as_ref()?;
    let rules = registry.rules();
    let heat = rush_heat(state, registry, room);
    let (fortune, present) = fortune_of(state, registry, room);
    Some(fail_chance(
        rules.rush_base_fail,
        rules
            .rush_heat_fail
            .as_bp()
            .saturating_mul(heat)
            .saturating_add(modes::of(state, registry).rush_fail_bonus.as_bp()),
        fortune.saturating_mul(u64::from(rules.rush_fortune_reduction.as_bp())),
        present,
    ))
}

/// Failure chance of a rush of `room` as shown to the player: [`rush_fail_chance`] rounded
/// to the nearest percent (half up).
#[must_use]
pub fn rush_fail_percent(state: &GameState, registry: &Registry, room: RoomId) -> Option<u32> {
    let chance = rush_fail_chance(state, registry, room)?.as_bp();
    Some(chance.saturating_add(BP_PER_PERCENT / 2) / BP_PER_PERCENT)
}

/// `base + heat − fortune / present`, bounded to [`RUSH_MIN_FAIL`]…[`RUSH_MAX_FAIL`]; `heat`
/// and `fortune` are already multiplied by their factors, in basis points.
fn fail_chance(base: Bp, heat: u32, fortune: u64, present: u64) -> Bp {
    let reduction = i64::try_from(fortune.checked_div(present).unwrap_or(0)).unwrap_or(i64::MAX);
    let chance = i64::from(base.as_bp())
        .saturating_add(i64::from(heat))
        .saturating_sub(reduction);
    let bounded = chance.clamp(
        i64::from(RUSH_MIN_FAIL.as_bp()),
        i64::from(RUSH_MAX_FAIL.as_bp()),
    );
    Bp::from_bp(u32::try_from(bounded).unwrap_or(RUSH_MAX_FAIL.as_bp()))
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

/// Items in the inventory, not equipped, by identifier (GAME_RULES § 10.2).
#[must_use]
pub fn inventory(state: &GameState) -> Vec<&Item> {
    state.stored_items().collect()
}

/// A recipe of the kinds a workshop makes, and why it cannot be started now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CraftOption {
    /// Recipe.
    pub recipe: ContentId,
    /// What `StartCraft` would answer; `None` if it would be accepted.
    pub refusal: Option<CommandError>,
}

/// Recipes of the workshop `room`, by identifier, each with the cause of its refusal
/// (GAME_RULES § 10.9). Empty if the room is not a workshop.
#[must_use]
pub fn craft_options(state: &GameState, registry: &Registry, room: RoomId) -> Vec<CraftOption> {
    let Some(crafting) = state
        .room(room)
        .and_then(|instance| registry.room(instance.def()))
        .and_then(|def| def.crafting.as_ref())
    else {
        return Vec::new();
    };
    registry
        .recipes()
        .filter(|recipe| crafting.kinds.contains(&recipe.kind))
        .map(|recipe| CraftOption {
            recipe: recipe.id.clone(),
            refusal: start_craft::validate(state, registry, room, &recipe.id).err(),
        })
        .collect()
}

/// The craft of a workshop, for the display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CraftStatus {
    /// Recipe being made.
    pub recipe: ContentId,
    /// Time already done.
    pub elapsed: Ms,
    /// Duration at the last step it advanced; 0 before the first one.
    pub cycle: Ms,
    /// True if it waits for the collection.
    pub ready: bool,
}

/// Craft in progress in `room` (GAME_RULES § 10.5).
#[must_use]
pub fn craft_status(state: &GameState, room: RoomId) -> Option<CraftStatus> {
    state.craft(room).map(|craft| CraftStatus {
        recipe: craft.recipe().clone(),
        elapsed: craft.elapsed(),
        cycle: craft.cycle(),
        ready: craft.is_ready(),
    })
}

/// Currency earned by selling an item of type `def`: the `sell_value` of its rarity; 0 if
/// it cannot be sold or is unknown (GAME_RULES § 13.1).
#[must_use]
pub fn sell_value(registry: &Registry, def: &ContentId) -> Milli {
    registry
        .item(def)
        .and_then(|item| registry.rarity(&item.rarity))
        .map_or(Milli::ZERO, |rarity| rarity.sell_value)
}

/// Places of the inventory (GAME_RULES § 10.2); 0 if the loaded packs have no items.
#[must_use]
pub fn inventory_capacity(state: &GameState) -> u32 {
    state.inventory_capacity()
}

/// The journal of the exploration of `resident`, over or not (GAME_RULES § 11.6).
#[must_use]
pub fn expedition_journal(state: &GameState, resident: ResidentId) -> Option<&Journal> {
    state.expedition(resident).map(Expedition::journal)
}

/// Price of a change of appearance: the cheapest hair salon at work; `None` without one.
#[must_use]
pub fn salon_cost(state: &GameState, registry: &Registry) -> Option<Milli> {
    state
        .rooms()
        .filter(|room| room.is_powered())
        .filter_map(|room| {
            let salon = registry.room(room.def())?.salon.as_ref()?;
            salon.cost.get(room.level()).copied()
        })
        .min()
}

/// Price of a change of appearance at the hair salon `room`: now, and after its next upgrade
/// (`None` at the last level); `None` for a room that is not a salon.
#[must_use]
pub fn salon_prices(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Option<(Milli, Option<Milli>)> {
    let room = state.room(room)?;
    let salon = registry.room(room.def())?.salon.as_ref()?;
    let next = room.level().checked_add(1);
    Some((
        salon.cost.get(room.level()).copied()?,
        next.and_then(|level| salon.cost.get(level).copied()),
    ))
}

/// True if `name` can be the name of a shelter (GAME_RULES § 14.1).
#[must_use]
pub fn is_valid_shelter_name(name: &str) -> bool {
    crate::commands::rename_resident::is_valid(name)
}

/// The name proposed for a new game of seed `seed`: one of the names of the packs, without
/// consuming the random generator of the game; empty if the packs have none.
#[must_use]
pub fn default_shelter_name(registry: &Registry, seed: u64) -> &str {
    let names = &registry.names().shelters;
    let Ok(count) = u64::try_from(names.len()) else {
        return "";
    };
    let index = seed
        .checked_rem(count)
        .and_then(|i| usize::try_from(i).ok());
    index.and_then(|i| names.get(i)).map_or("", String::as_str)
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
        // The entrance (room 1) cannot be destroyed, so it has no refund.
        assert_eq!(destroy_refund(sim.state(), sim.registry(), RoomId(1)), None);
        sim.state_mut().rooms.get_mut(&room).unwrap().level = 3;
        assert_eq!(upgrade_cost(sim.state(), sim.registry(), room), None);
    }

    #[test]
    fn rush_fail_chance_is_bounded_to_five_and_ninety_five_percent() {
        // 500 − 10 × 200 / 1 = −1 500, bounded to 500.
        assert_eq!(fail_chance(Bp::from_bp(500), 0, 2_000, 1), Bp::from_bp(500));
        // 9 000 + 1 200 = 10 200, bounded to 9 500.
        assert_eq!(
            fail_chance(Bp::from_bp(9_000), 1_200, 0, 0),
            Bp::from_bp(9_500)
        );
        // Inside the bounds: 4 000 + 0 − 600 / 2 = 3 700.
        assert_eq!(
            fail_chance(Bp::from_bp(4_000), 0, 600, 2),
            Bp::from_bp(3_700)
        );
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
