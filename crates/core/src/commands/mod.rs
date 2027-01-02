//! `Command`: the actions of the player (docs/ARCHITECTURE.md § 3.4).
//!
//! Each variant has its module with `validate` (reads only) and `execute` (assumes
//! `validate` passed). A refused command changes nothing. `TestAdjustStock` and
//! `TestStartIncident` exist only for the tests, behind the `test-support` feature.

use serde::{Deserialize, Serialize};

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::{ContentId, ItemId, ResidentId, RobotId, RoomId, TeamId};
use crate::model::CalendarDate;
use crate::model::EquipSlot;
use crate::state::GameState;
use crate::systems::TickContext;

mod abandon_quest;
pub(crate) mod assign_resident;
pub(crate) mod build_elevator;
pub(crate) mod build_room;
mod cancel_craft;
mod catch_visitor;
pub(crate) mod claim_objective;
mod clear_expedition_report;
pub(crate) mod collect;
mod destroy_room;
mod dismiss_fallen;
mod equip_item;
mod evict_resident;
mod merge;
mod open_crate;
pub(crate) mod place_robot;
mod quest_choose;
pub(crate) mod quest_critical;
mod quest_target;
mod quest_use_medkit;
pub(crate) mod recall_explorer;
pub(crate) mod recall_robot;
pub(crate) mod rename_resident;
mod rename_shelter;
pub(crate) mod repair_robot;
pub(crate) mod reroll_objective;
pub(crate) mod revive_resident;
mod rush;
mod scrap_item;
mod sell_item;
pub(crate) mod send_robot;
mod set_appearance;
mod set_calendar_date;
mod set_room_theme;
pub(crate) mod start_craft;
pub(crate) mod start_exploration;
mod start_quest;
pub(crate) mod swap_resident;
#[cfg(any(test, feature = "test-support"))]
mod test_adjust_stock;
#[cfg(any(test, feature = "test-support"))]
mod test_give_crate;
#[cfg(any(test, feature = "test-support"))]
mod test_give_item;
#[cfg(any(test, feature = "test-support"))]
mod test_give_robot;
#[cfg(any(test, feature = "test-support"))]
mod test_grant_plan;
#[cfg(any(test, feature = "test-support"))]
mod test_roll_loot;
#[cfg(any(test, feature = "test-support"))]
mod test_start_incident;
mod tutorial_arrival;
mod unequip_item;
pub(crate) mod upgrade_room;
mod use_accelerator;
pub(crate) mod use_antirad;
pub(crate) mod use_medkit;

pub use use_accelerator::AcceleratorTarget;
pub(crate) use use_accelerator::cost as accelerator_cost_of;

/// An action of the player, serialized with a `type` field in `snake_case`
/// (`{"type": "build_room", "def": "base:generator", "floor": 2, "column": 4}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// Builds a room of one module of type `def`, whose leftmost cell is `column` on
    /// `floor` (GAME_RULES § 1.2).
    BuildRoom {
        /// Room type.
        def: ContentId,
        /// Floor.
        floor: u8,
        /// Leftmost column.
        column: u8,
    },
    /// Builds an elevator on `column` of `floor` (GAME_RULES § 1.2).
    BuildElevator {
        /// Floor.
        floor: u8,
        /// Column.
        column: u8,
    },
    /// Raises `room` by one level (GAME_RULES § 1.4 and § 1.5).
    UpgradeRoom {
        /// Room.
        room: RoomId,
    },
    /// Destroys `room` with a partial refund (GAME_RULES § 1.4).
    DestroyRoom {
        /// Room.
        room: RoomId,
    },
    /// Assigns `resident` to `room`; `None` sends it back to the entrance (GAME_RULES § 3.3).
    AssignResident {
        /// Resident.
        resident: ResidentId,
        /// Room, or `None` to unassign.
        room: Option<RoomId>,
    },
    /// Sends `resident` into the full `room` in place of its least fit resident, who takes the
    /// original place of `resident` (GAME_RULES § 3.3, « Échange »).
    SwapResident {
        /// Resident.
        resident: ResidentId,
        /// Full room.
        room: RoomId,
    },
    /// Collects the production of the ready `room` (GAME_RULES § 4.3).
    Collect {
        /// Room.
        room: RoomId,
    },
    /// Tries to end the cycle of `room` at once, with a risk of incident (GAME_RULES § 4.4).
    Rush {
        /// Room.
        room: RoomId,
    },
    /// Uses a medkit on `resident` (GAME_RULES § 9.7).
    UseMedkit {
        /// Resident.
        resident: ResidentId,
    },
    /// Uses an anti-rad on `resident` (GAME_RULES § 9.7).
    UseAntirad {
        /// Resident.
        resident: ResidentId,
    },
    /// Revives the fallen `resident` for its price (GAME_RULES § 9.8).
    ReviveResident {
        /// Fallen resident.
        resident: ResidentId,
    },
    /// Gives up the fallen `resident` for good (GAME_RULES § 9.8).
    DismissFallen {
        /// Fallen resident.
        resident: ResidentId,
    },
    /// Makes `resident` leave the shelter for good (GAME_RULES § 9.9).
    EvictResident {
        /// Resident.
        resident: ResidentId,
    },
    /// Gives `resident` another name (GAME_RULES § 9.9).
    RenameResident {
        /// Resident.
        resident: ResidentId,
        /// New first name.
        first_name: String,
        /// New last name.
        last_name: String,
    },
    /// Gives the shelter another name (GAME_RULES § 14.1).
    RenameShelter {
        /// New name.
        name: String,
    },
    /// Changes the appearance of `resident` at a hair salon (GAME_RULES § 14.2).
    SetAppearance {
        /// Resident.
        resident: ResidentId,
        /// New appearance.
        look: crate::model::Look,
    },
    /// Makes `resident` equip the stored `item` (GAME_RULES § 10.3).
    EquipItem {
        /// Resident.
        resident: ResidentId,
        /// Item.
        item: ItemId,
    },
    /// Makes `resident` put back what it has in `slot` (GAME_RULES § 10.3).
    UnequipItem {
        /// Resident.
        resident: ResidentId,
        /// Slot.
        slot: EquipSlot,
    },
    /// Recycles the stored `item` into scrap (GAME_RULES § 10.4).
    ScrapItem {
        /// Item.
        item: ItemId,
    },
    /// Sells the stored `item` for the currency of its rarity (GAME_RULES § 13.1).
    SellItem {
        /// Item.
        item: ItemId,
    },
    /// Makes the workshop `room` start `recipe` (GAME_RULES § 10.5).
    StartCraft {
        /// Workshop.
        room: RoomId,
        /// Recipe.
        recipe: ContentId,
    },
    /// Gives up the craft of `room` (GAME_RULES § 10.5).
    CancelCraft {
        /// Workshop.
        room: RoomId,
    },
    /// Changes the theme of `room`; `None` gives it its plain look (GAME_RULES § 10.7).
    SetRoomTheme {
        /// Room.
        room: RoomId,
        /// Owned theme, or `None`.
        theme: Option<ContentId>,
    },
    /// Test only: adds `amount` (negative: removes) to the stock of `resource`.
    #[cfg(any(test, feature = "test-support"))]
    TestAdjustStock {
        /// Resource.
        resource: crate::ids::ContentId,
        /// Amount added.
        amount: crate::units::Milli,
    },
    /// Sends `resident` to explore with `medkits` and `antirads` (GAME_RULES § 11.3).
    StartExploration {
        /// Resident.
        resident: ResidentId,
        /// Medkits carried.
        medkits: u32,
        /// Anti-rads carried.
        antirads: u32,
    },
    /// Calls the explorer `resident` back (GAME_RULES § 11.4).
    RecallExplorer {
        /// Resident.
        resident: ResidentId,
    },
    /// Erases the report of the finished exploration of `resident`.
    ClearExpeditionReport {
        /// Resident.
        resident: ResidentId,
    },
    /// Sends `team` on `quest` with `medkits` (GAME_RULES § 11.7).
    StartQuest {
        /// Quest.
        quest: ContentId,
        /// Residents, in the order of their places.
        team: Vec<ResidentId>,
        /// Medkits carried.
        medkits: u32,
    },
    /// Chooses the option of index `option` of the dialogue of `team`.
    QuestChoose {
        /// Team.
        team: TeamId,
        /// Index of the option.
        option: u32,
    },
    /// Turns `team` back without reward.
    AbandonQuest {
        /// Team.
        team: TeamId,
    },
    /// Heals `resident` with a medkit of `team`.
    QuestUseMedkit {
        /// Team.
        team: TeamId,
        /// Member healed.
        resident: ResidentId,
    },
    /// Aims the members of `team` at the enemy of index `enemy` (GAME_RULES § 11.8).
    QuestTarget {
        /// Team.
        team: TeamId,
        /// Index of the enemy.
        enemy: u32,
    },
    /// Arms the critical attack of `resident`, its strength set by the timing.
    QuestCritical {
        /// Team.
        team: TeamId,
        /// Member.
        resident: ResidentId,
    },
    /// Ends a wait at once for some accelerator (GAME_RULES § 11.9).
    UseAccelerator {
        /// What is waited for.
        target: AcceleratorTarget,
    },
    /// A robot serves `floor`, or is stored (`floor` absent, GAME_RULES § 12.2).
    PlaceRobot {
        /// The robot.
        robot: RobotId,
        /// Floor to serve.
        floor: Option<u8>,
    },
    /// A robot leaves to gather currency (§ 12.2).
    SendRobot {
        /// The robot.
        robot: RobotId,
    },
    /// An exploring robot turns back.
    RecallRobot {
        /// The robot.
        robot: RobotId,
    },
    /// A broken robot is repaired (§ 12.2).
    RepairRobot {
        /// The robot.
        robot: RobotId,
    },
    /// The resident of the welcome tutorial knocks at the door, once per game
    /// (GAME_RULES § 14.5).
    TutorialArrival,
    /// The welcome tutorial is finished or left: it brings nobody any more (§ 14.5).
    EndTutorial,
    /// The host tells the date, at launch, after each catch-up and when the day changes
    /// (§ 12.8).
    SetCalendarDate {
        /// The local date.
        #[serde(flatten)]
        date: CalendarDate,
    },
    /// The rare visitor of `room` is caught (§ 12.6).
    CatchVisitor {
        /// The room where it is.
        room: RoomId,
    },
    /// The reward of a reached objective is taken (§ 12.4).
    ClaimObjective {
        /// Slot, from 0.
        slot: u32,
    },
    /// Another objective is drawn in a slot.
    RerollObjective {
        /// Slot, from 0.
        slot: u32,
    },
    /// One crate of a type is opened (§ 12.3).
    OpenCrate {
        /// Crate type.
        #[serde(rename = "crate")]
        supply: ContentId,
    },
    /// Test only: the shelter receives a crate (§ 12.3).
    #[cfg(any(test, feature = "test-support"))]
    TestGiveCrate {
        /// Crate type.
        #[serde(rename = "crate")]
        supply: ContentId,
    },
    /// Test only: the shelter receives a robot of type `def` (§ 12.2).
    #[cfg(any(test, feature = "test-support"))]
    TestGiveRobot {
        /// Robot type.
        def: ContentId,
    },
    /// Test only: the shelter receives an item of type `def` (GAME_RULES § 10.2).
    #[cfg(any(test, feature = "test-support"))]
    TestGiveItem {
        /// Item type.
        def: ContentId,
    },
    /// Test only: the shelter receives the plan of `recipe` (GAME_RULES § 10.6).
    #[cfg(any(test, feature = "test-support"))]
    TestGrantPlan {
        /// Recipe.
        recipe: ContentId,
    },
    /// Test only: draws `table` and brings the result in (GAME_RULES § 11.2).
    #[cfg(any(test, feature = "test-support"))]
    TestRollLoot {
        /// Loot table.
        table: ContentId,
    },
    /// Test only: starts an incident of type `incident` in `room`, as a failed rush would.
    #[cfg(any(test, feature = "test-support"))]
    TestStartIncident {
        /// Room.
        room: RoomId,
        /// Incident type.
        incident: crate::ids::ContentId,
    },
}

/// Checks that `command` can be applied to `state`. Changes nothing.
#[allow(clippy::too_many_lines)] // one arm per command
pub(crate) fn validate(
    command: &Command,
    state: &GameState,
    registry: &Registry,
) -> Result<(), CommandError> {
    match *command {
        Command::BuildRoom {
            ref def,
            floor,
            column,
        } => build_room::validate(state, registry, def, column, floor),
        Command::BuildElevator { floor, column } => {
            build_elevator::validate(state, registry, column, floor)
        }
        Command::UpgradeRoom { room } => upgrade_room::validate(state, registry, room),
        Command::DestroyRoom { room } => destroy_room::validate(state, registry, room),
        Command::AssignResident { resident, room } => {
            assign_resident::validate(state, registry, resident, room)
        }
        Command::SwapResident { resident, room } => {
            swap_resident::validate(state, registry, resident, room)
        }
        Command::Collect { room } => collect::validate(state, registry, room),
        Command::Rush { room } => rush::validate(state, registry, room),
        Command::UseMedkit { resident } => use_medkit::validate(state, registry, resident),
        Command::ReviveResident { resident } => {
            revive_resident::validate(state, registry, resident)
        }
        Command::DismissFallen { resident } => dismiss_fallen::validate(state, resident),
        Command::EvictResident { resident } => evict_resident::validate(state, resident),
        Command::RenameResident {
            resident,
            ref first_name,
            ref last_name,
        } => rename_resident::validate(state, resident, first_name, last_name),
        Command::RenameShelter { ref name } => rename_shelter::validate(state, name),
        Command::TutorialArrival => tutorial_arrival::validate(state),
        Command::EndTutorial => Ok(()),
        Command::SetAppearance { resident, look } => {
            set_appearance::validate(state, registry, resident, look)
        }
        Command::UseAntirad { resident } => use_antirad::validate(state, registry, resident),
        Command::EquipItem { resident, item } => {
            equip_item::validate(state, registry, resident, item)
        }
        Command::UnequipItem { resident, slot } => unequip_item::validate(state, resident, slot),
        Command::ScrapItem { item } => scrap_item::validate(state, item),
        Command::SellItem { item } => sell_item::validate(state, registry, item),
        Command::StartCraft { room, ref recipe } => {
            start_craft::validate(state, registry, room, recipe)
        }
        Command::CancelCraft { room } => cancel_craft::validate(state, room),
        Command::SetRoomTheme { room, ref theme } => {
            set_room_theme::validate(state, registry, room, theme.as_ref())
        }
        #[cfg(any(test, feature = "test-support"))]
        Command::TestAdjustStock { ref resource, .. } => {
            test_adjust_stock::validate(state, registry, resource)
        }
        Command::PlaceRobot { robot, floor } => place_robot::validate(state, robot, floor),
        Command::RepairRobot { robot } => repair_robot::validate(state, registry, robot),
        Command::SendRobot { robot } => send_robot::validate(state, registry, robot),
        Command::OpenCrate { ref supply } => open_crate::validate(state, registry, supply),
        Command::CatchVisitor { room } => catch_visitor::validate(state, room),
        Command::SetCalendarDate { date } => set_calendar_date::validate(date),
        Command::ClaimObjective { slot } => claim_objective::validate(state, registry, slot),
        Command::RerollObjective { slot } => reroll_objective::validate(state, registry, slot),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGiveCrate { ref supply } => test_give_crate::validate(registry, supply),
        Command::RecallRobot { robot } => recall_robot::validate(state, robot),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGiveRobot { ref def } => test_give_robot::validate(registry, def),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGiveItem { ref def } => test_give_item::validate(registry, def),
        Command::StartExploration {
            resident,
            medkits,
            antirads,
        } => start_exploration::validate(state, registry, resident, medkits, antirads),
        Command::StartQuest {
            ref quest,
            ref team,
            medkits,
        } => start_quest::validate(state, registry, quest, team, medkits),
        Command::QuestChoose { team, option } => {
            quest_choose::validate(state, registry, team, option)
        }
        Command::AbandonQuest { team } => abandon_quest::validate(state, team),
        Command::QuestUseMedkit { team, resident } => {
            quest_use_medkit::validate(state, registry, team, resident)
        }
        Command::UseAccelerator { target } => use_accelerator::validate(state, registry, target),
        Command::QuestTarget { team, enemy } => quest_target::validate(state, team, enemy),
        Command::QuestCritical { team, resident } => {
            quest_critical::validate(state, team, resident)
        }
        Command::RecallExplorer { resident } => recall_explorer::validate(state, resident),
        Command::ClearExpeditionReport { resident } => {
            clear_expedition_report::validate(state, resident)
        }
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGrantPlan { ref recipe } => test_grant_plan::validate(registry, recipe),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestRollLoot { ref table } => test_roll_loot::validate(registry, table),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestStartIncident { room, ref incident } => {
            test_start_incident::validate(state, registry, room, incident)
        }
    }
}

/// Applies `command`, which [`validate`] accepted.
pub(crate) fn execute(command: Command, ctx: &mut TickContext<'_>) {
    match command {
        Command::BuildRoom { def, floor, column } => build_room::execute(ctx, def, column, floor),
        Command::BuildElevator { floor, column } => build_elevator::execute(ctx, column, floor),
        Command::UpgradeRoom { room } => upgrade_room::execute(ctx, room),
        Command::DestroyRoom { room } => destroy_room::execute(ctx, room),
        Command::AssignResident { resident, room } => {
            assign_resident::execute(ctx, resident, room);
        }
        Command::SwapResident { resident, room } => swap_resident::execute(ctx, resident, room),
        Command::Collect { room } => collect::execute(ctx, room),
        Command::Rush { room } => rush::execute(ctx, room),
        Command::UseMedkit { resident } => use_medkit::execute(ctx, resident),
        Command::ReviveResident { resident } => revive_resident::execute(ctx, resident),
        Command::DismissFallen { resident } => dismiss_fallen::execute(ctx, resident),
        Command::EvictResident { resident } => evict_resident::execute(ctx, resident),
        Command::RenameResident {
            resident,
            first_name,
            last_name,
        } => rename_resident::execute(ctx, resident, &first_name, &last_name),
        Command::RenameShelter { name } => rename_shelter::execute(ctx, &name),
        Command::TutorialArrival => tutorial_arrival::execute(ctx),
        Command::EndTutorial => ctx.state.tutorial_over = true,
        Command::SetAppearance { resident, look } => set_appearance::execute(ctx, resident, look),
        Command::UseAntirad { resident } => use_antirad::execute(ctx, resident),
        Command::EquipItem { resident, item } => equip_item::execute(ctx, resident, item),
        Command::UnequipItem { resident, slot } => unequip_item::execute(ctx, resident, slot),
        Command::ScrapItem { item } => scrap_item::execute(ctx, item),
        Command::SellItem { item } => sell_item::execute(ctx, item),
        Command::StartCraft { room, recipe } => start_craft::execute(ctx, room, &recipe),
        Command::CancelCraft { room } => cancel_craft::execute(ctx, room),
        Command::SetRoomTheme { room, theme } => set_room_theme::execute(ctx, room, theme),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestAdjustStock { resource, amount } => {
            test_adjust_stock::execute(ctx, resource, amount);
        }
        Command::PlaceRobot { robot, floor } => place_robot::execute(ctx, robot, floor),
        Command::RepairRobot { robot } => repair_robot::execute(ctx, robot),
        Command::SendRobot { robot } => send_robot::execute(ctx, robot),
        Command::OpenCrate { supply } => open_crate::execute(ctx, &supply),
        Command::CatchVisitor { .. } => catch_visitor::execute(ctx),
        Command::SetCalendarDate { date } => set_calendar_date::execute(ctx, date),
        Command::ClaimObjective { slot } => claim_objective::execute(ctx, slot),
        Command::RerollObjective { slot } => reroll_objective::execute(ctx, slot),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGiveCrate { supply } => test_give_crate::execute(ctx, &supply),
        Command::RecallRobot { robot } => recall_robot::execute(ctx, robot),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGiveRobot { def } => test_give_robot::execute(ctx, &def),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGiveItem { def } => test_give_item::execute(ctx, &def),
        Command::StartExploration {
            resident,
            medkits,
            antirads,
        } => start_exploration::execute(ctx, resident, medkits, antirads),
        Command::StartQuest {
            quest,
            team,
            medkits,
        } => start_quest::execute(ctx, &quest, team, medkits),
        Command::QuestChoose { team, option } => quest_choose::execute(ctx, team, option),
        Command::AbandonQuest { team } => abandon_quest::execute(ctx, team),
        Command::QuestUseMedkit { team, resident } => {
            quest_use_medkit::execute(ctx, team, resident);
        }
        Command::UseAccelerator { target } => use_accelerator::execute(ctx, target),
        Command::QuestTarget { team, enemy } => quest_target::execute(ctx, team, enemy),
        Command::QuestCritical { team, resident } => {
            quest_critical::execute(ctx, team, resident);
        }
        Command::RecallExplorer { resident } => recall_explorer::execute(ctx, resident),
        Command::ClearExpeditionReport { resident } => {
            clear_expedition_report::execute(ctx, resident);
        }
        #[cfg(any(test, feature = "test-support"))]
        Command::TestGrantPlan { recipe } => test_grant_plan::execute(ctx, &recipe),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestRollLoot { table } => test_roll_loot::execute(ctx, &table),
        #[cfg(any(test, feature = "test-support"))]
        Command::TestStartIncident { room, incident } => {
            test_start_incident::execute(ctx, room, &incident);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{id, units};

    #[test]
    fn command_round_trips_with_a_snake_case_type() {
        let command = Command::TestAdjustStock {
            resource: id("test:food"),
            amount: units(-2),
        };
        let json = serde_json::to_string(&command).unwrap();
        assert_eq!(
            json,
            r#"{"type":"test_adjust_stock","resource":"test:food","amount":-2000}"#
        );
        assert_eq!(serde_json::from_str::<Command>(&json).unwrap(), command);
    }

    #[test]
    fn build_room_reads_the_documented_json() {
        // Format of docs/ARCHITECTURE.md § 6.
        let json = r#"{"type": "build_room", "def": "base:generator", "floor": 2, "column": 4}"#;
        assert_eq!(
            serde_json::from_str::<Command>(json).unwrap(),
            Command::BuildRoom {
                def: id("base:generator"),
                floor: 2,
                column: 4
            }
        );
    }

    #[test]
    fn assign_resident_reads_a_null_room() {
        let json = r#"{"type": "assign_resident", "resident": 4, "room": null}"#;
        assert_eq!(
            serde_json::from_str::<Command>(json).unwrap(),
            Command::AssignResident {
                resident: ResidentId(4),
                room: None
            }
        );
    }

    #[test]
    fn swap_resident_reads_the_documented_json() {
        let json = r#"{"type": "swap_resident", "resident": 4, "room": 9}"#;
        assert_eq!(
            serde_json::from_str::<Command>(json).unwrap(),
            Command::SwapResident {
                resident: ResidentId(4),
                room: RoomId(9)
            }
        );
    }

    #[test]
    fn collect_reads_the_documented_json() {
        let json = r#"{"type": "collect", "room": 9}"#;
        assert_eq!(
            serde_json::from_str::<Command>(json).unwrap(),
            Command::Collect { room: RoomId(9) }
        );
    }

    #[test]
    fn rush_reads_the_documented_json() {
        let json = r#"{"type": "rush", "room": 9}"#;
        assert_eq!(
            serde_json::from_str::<Command>(json).unwrap(),
            Command::Rush { room: RoomId(9) }
        );
    }

    #[test]
    fn malformed_command_is_refused() {
        for json in [
            r#"{"type":"nothing"}"#,
            r#"{"resource":"test:food","amount":1}"#,
            r#"{"type":"test_adjust_stock","resource":"food","amount":1}"#,
            r#"{"type":"test_adjust_stock","resource":"test:food","amount":1,"x":0}"#,
        ] {
            assert!(serde_json::from_str::<Command>(json).is_err(), "{json}");
        }
    }
}
