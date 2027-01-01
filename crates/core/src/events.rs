//! `SimEvent`: what happened in the simulation, for the interface (docs/ARCHITECTURE.md § 3.5).
//!
//! Names are in the past tense. Serialized with a `type` field in `snake_case`
//! (`{"type": "room_built", "room": 12}`). The gameplay events arrive with their systems.

use serde::Serialize;

/// An event produced by a command or a simulation step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SimEvent {
    /// A room was built (GAME_RULES § 1.2).
    RoomBuilt {
        /// The new room.
        room: crate::ids::RoomId,
    },
    /// Two adjacent rooms merged into `room`; `absorbed` no longer exists (GAME_RULES § 1.3).
    RoomMerged {
        /// The room kept, now wider.
        room: crate::ids::RoomId,
        /// The room merged into it.
        absorbed: crate::ids::RoomId,
    },
    /// A room was raised to `level` (GAME_RULES § 1.5).
    RoomUpgraded {
        /// The room.
        room: crate::ids::RoomId,
        /// Its new level.
        level: u8,
    },
    /// A room was destroyed and `refund` given back (GAME_RULES § 1.4).
    RoomDestroyed {
        /// The room, which no longer exists.
        room: crate::ids::RoomId,
        /// Currency refunded.
        refund: crate::units::Milli,
    },
    /// A resident was assigned to `room`; `None`: sent back to the entrance (GAME_RULES § 3.3).
    ResidentAssigned {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Its room, or `None`.
        room: Option<crate::ids::RoomId>,
    },
    /// `resident` was sent into the full `room` in place of `evicted`, who went to
    /// `evicted_to` (`None`: the entrance) (GAME_RULES § 3.3, « Échange »).
    ResidentsSwapped {
        /// The resident sent into the room.
        resident: crate::ids::ResidentId,
        /// The room.
        room: crate::ids::RoomId,
        /// The resident who left the room.
        evicted: crate::ids::ResidentId,
        /// Its new room, or `None`.
        evicted_to: Option<crate::ids::RoomId>,
    },
    /// An elevator was built (GAME_RULES § 1.2).
    ElevatorBuilt {
        /// The new elevator.
        elevator: crate::ids::ElevatorId,
    },
    /// The production cycle of `room` is over: it waits for the collection (GAME_RULES § 4.1).
    RoomReady {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The production of `room` was collected (GAME_RULES § 4.3).
    ProductionCollected {
        /// The room.
        room: crate::ids::RoomId,
        /// Resource produced.
        resource: crate::ids::ContentId,
        /// Quantity added to the stock (what did not fit is lost).
        amount: crate::units::Milli,
        /// Bonus currency won (0 if none).
        bonus: crate::units::Milli,
    },
    /// The stock of `resource` reached its capacity and some of it was lost (GAME_RULES § 2.2).
    StorageFull {
        /// Resource.
        resource: crate::ids::ContentId,
    },
    /// The rush of `room` succeeded: its cycle is over and `cells` were won (GAME_RULES
    /// § 4.4). Followed by `RoomReady`.
    RushSucceeded {
        /// The room.
        room: crate::ids::RoomId,
        /// Currency won: `rush_success_cells × level`.
        cells: crate::units::Milli,
    },
    /// The rush of `room` failed: `incident`, drawn in its `rush_incidents` table, starts
    /// there (GAME_RULES § 4.4). Followed by `IncidentStarted`.
    RushFailed {
        /// The room.
        room: crate::ids::RoomId,
        /// Incident type drawn.
        incident: crate::ids::ContentId,
    },
    /// An incident of type `incident` started in `room`, by a failed rush or by the random
    /// check (GAME_RULES § 6.1).
    IncidentStarted {
        /// The room.
        room: crate::ids::RoomId,
        /// Incident type.
        incident: crate::ids::ContentId,
    },
    /// The incident of `from`, not resolved in time, spread to the adjacent `room`
    /// (GAME_RULES § 6.2).
    IncidentSpread {
        /// The room it spread to.
        room: crate::ids::RoomId,
        /// The room it came from.
        from: crate::ids::RoomId,
        /// Incident type.
        incident: crate::ids::ContentId,
    },
    /// The incident of `room` was resolved: its health reached 0 (GAME_RULES § 6.2).
    IncidentResolved {
        /// The room.
        room: crate::ids::RoomId,
        /// Incident type.
        incident: crate::ids::ContentId,
    },
    /// The raiders destroyed the door of the entrance `room` and are inside (GAME_RULES
    /// § 6.3).
    DoorDestroyed {
        /// The entrance.
        room: crate::ids::RoomId,
    },
    /// The raiders of `from` went on to `room` (GAME_RULES § 6.3).
    RaidersMoved {
        /// The room they entered.
        room: crate::ids::RoomId,
        /// The room they left.
        from: crate::ids::RoomId,
        /// Incident type.
        incident: crate::ids::ContentId,
    },
    /// Raiders in the production `room` took `amount` of the currency (GAME_RULES § 6.3).
    CurrencyStolen {
        /// The room.
        room: crate::ids::RoomId,
        /// Currency taken.
        amount: crate::units::Milli,
    },
    /// Raiders in the production `room` took `amount` of `resource`, which is not the
    /// currency (GAME_RULES § 13.3).
    ResourceStolen {
        /// The room.
        room: crate::ids::RoomId,
        /// Resource taken.
        resource: crate::ids::ContentId,
        /// Quantity taken.
        amount: crate::units::Milli,
    },
    /// The room type `def` is unlocked: the highest population reached its
    /// `unlock_population` (GAME_RULES § 7).
    RoomUnlocked {
        /// Room type.
        def: crate::ids::ContentId,
    },
    /// `resident` joined the shelter and waits at the entrance (GAME_RULES § 9.0).
    ResidentArrived {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Where it comes from.
        source: crate::model::ArrivalSource,
    },
    /// The training of `resident` raised its base `aptitude` to `value` (GAME_RULES
    /// § 9.3).
    AptitudeTrained {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Aptitude trained.
        aptitude: crate::ids::ContentId,
        /// New base value.
        value: u32,
    },
    /// The courtship of `room` ended: `female` and `male` are a couple (GAME_RULES § 9.4).
    CoupleFormed {
        /// Housing room.
        room: crate::ids::RoomId,
        /// The woman.
        female: crate::ids::ResidentId,
        /// The man.
        male: crate::ids::ResidentId,
    },
    /// `resident` is pregnant by `father` (GAME_RULES § 9.4).
    PregnancyStarted {
        /// The mother.
        resident: crate::ids::ResidentId,
        /// The father.
        father: crate::ids::ResidentId,
    },
    /// The child `resident` became an adult (GAME_RULES § 9.4).
    ResidentGrewUp {
        /// The resident.
        resident: crate::ids::ResidentId,
    },
    /// `resident` reached `level` and was healed (GAME_RULES § 9.1).
    ResidentLeveledUp {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Its new level.
        level: u8,
    },
    /// A medkit healed `resident` by `healed` milli-points (GAME_RULES § 9.7).
    MedkitUsed {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Health regained.
        healed: crate::units::Milli,
    },
    /// An anti-rad removed `removed` milli-points of radiation from `resident`
    /// (GAME_RULES § 9.7).
    AntiradUsed {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Radiation removed.
        removed: crate::units::Milli,
    },
    /// `resident` died and left the shelter (GAME_RULES § 3.5; revival arrives in phase 2).
    ResidentDied {
        /// The resident, which no longer exists.
        resident: crate::ids::ResidentId,
    },
    /// `resident` left to explore (GAME_RULES § 11.3).
    ExplorationStarted {
        /// The explorer.
        resident: crate::ids::ResidentId,
    },
    /// A round of an exploration was played (§ 11.3).
    ExplorationRoundPlayed {
        /// The explorer.
        resident: crate::ids::ResidentId,
        /// True if a fight of the round was won.
        victory: bool,
    },
    /// The explorer `resident` was called back and arrives at `arrives_at` (§ 11.4).
    ExplorerRecalled {
        /// The explorer.
        resident: crate::ids::ResidentId,
        /// Game time of the arrival.
        arrives_at: crate::units::Ms,
    },
    /// The explorer `resident` came home with its loot (§ 11.4).
    ExplorerReturned {
        /// The explorer.
        resident: crate::ids::ResidentId,
    },
    /// The explorer `resident` fell outside (§ 11.3.2); `ResidentDied` comes with it.
    ExplorerFell {
        /// The explorer.
        resident: crate::ids::ResidentId,
    },
    /// A quest team left the shelter (GAME_RULES § 11.7).
    QuestStarted {
        /// The team.
        team: crate::ids::TeamId,
        /// Its quest.
        quest: crate::ids::ContentId,
    },
    /// A team reached the quest room of index `room`.
    QuestRoomReached {
        /// The team.
        team: crate::ids::TeamId,
        /// Index of the room.
        room: u32,
    },
    /// The dialogue of a team was settled with the option of index `option`.
    QuestDialogueResolved {
        /// The team.
        team: crate::ids::TeamId,
        /// Index of the option.
        option: u32,
        /// Outcome of its check; true without check.
        success: bool,
    },
    /// The fight of a team ended.
    CombatEnded {
        /// The team.
        team: crate::ids::TeamId,
        /// True if every enemy fell.
        victory: bool,
        /// Number of enemies of the fight.
        enemies: u32,
    },
    /// The critical gauge of a member is full.
    CriticalReady {
        /// The team.
        team: crate::ids::TeamId,
        /// The member.
        resident: crate::ids::ResidentId,
    },
    /// A critical attack is armed for the next attack of the member.
    CriticalArmed {
        /// The team.
        team: crate::ids::TeamId,
        /// The member.
        resident: crate::ids::ResidentId,
        /// Multiplier of the damage.
        multiplier: crate::units::Bp,
        /// True if the timing was perfect.
        perfect: bool,
    },
    /// A wait was ended for `cost` units of accelerator.
    AcceleratorUsed {
        /// Units spent.
        cost: u32,
    },
    /// A team came home with its quest done.
    QuestCompleted {
        /// The team, which no longer exists.
        team: crate::ids::TeamId,
        /// The quest.
        quest: crate::ids::ContentId,
    },
    /// A team came home after turning back.
    QuestAbandoned {
        /// The team, which no longer exists.
        team: crate::ids::TeamId,
        /// The quest.
        quest: crate::ids::ContentId,
    },
    /// Every member of a team fell: the quest is lost.
    QuestFailed {
        /// The team, which no longer exists.
        team: crate::ids::TeamId,
        /// The quest.
        quest: crate::ids::ContentId,
    },
    /// The fallen `resident` was revived for `cost` and waits at the entrance
    /// A robot serves a floor or is stored (GAME_RULES § 12.2).
    RobotPlaced {
        /// The robot.
        robot: crate::ids::RobotId,
        /// Its floor; `None`: stored.
        floor: Option<u8>,
    },
    /// The shelter received crates (GAME_RULES § 12.3).
    CrateReceived {
        /// Crate type.
        #[serde(rename = "crate")]
        supply: crate::ids::ContentId,
        /// How many.
        count: u32,
        /// Where they come from.
        source: crate::model::CrateSource,
    },
    /// A crate was opened; its results are given in the order of its cards (§ 12.3).
    CrateOpened {
        /// Crate type.
        #[serde(rename = "crate")]
        supply: crate::ids::ContentId,
        /// The results of each card.
        cards: Vec<Vec<crate::model::Loot>>,
    },
    /// The objective of `slot` reached its target (GAME_RULES § 12.4).
    ObjectiveCompleted {
        /// The slot, from 0.
        slot: u32,
    },
    /// The reward of the objective of `slot` was taken.
    ObjectiveClaimed {
        /// The slot.
        slot: u32,
        /// The objective.
        objective: crate::ids::ContentId,
    },
    /// An achievement was obtained (GAME_RULES § 12.4).
    AchievementUnlocked {
        /// The achievement.
        achievement: crate::ids::ContentId,
    },
    /// A rare visitor came into `room` (GAME_RULES § 12.6).
    VisitorAppeared {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The visitor was caught.
    VisitorCaught {
        /// Currency added to the stock.
        cells: crate::units::Milli,
        /// Type of the crate won, if one was.
        #[serde(rename = "crate")]
        supply: Option<crate::ids::ContentId>,
    },
    /// The visitor left.
    VisitorLeft,
    /// A season became active at the new date (GAME_RULES § 12.8).
    SeasonStarted {
        /// The season.
        season: crate::ids::ContentId,
    },
    /// A season is over at the new date.
    SeasonEnded {
        /// The season.
        season: crate::ids::ContentId,
    },
    /// A robot left to explore (§ 12.2).
    RobotSent {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// An exploring robot was called back.
    RobotRecalled {
        /// The robot.
        robot: crate::ids::RobotId,
        /// Game time of its arrival.
        arrives_at: crate::units::Ms,
    },
    /// An exploring robot came home with its currency.
    RobotReturned {
        /// The robot.
        robot: crate::ids::RobotId,
        /// Currency brought.
        cells: crate::units::Milli,
    },
    /// A broken robot was repaired (§ 12.2).
    RobotRepaired {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// A robot was broken by an incident (§ 12.2).
    RobotBroken {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// (GAME_RULES § 9.8).
    ResidentRevived {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Currency paid.
        cost: crate::units::Milli,
    },
    /// The fallen `resident` was given up for good (GAME_RULES § 9.8).
    FallenDismissed {
        /// The resident, which no longer exists.
        resident: crate::ids::ResidentId,
    },
    /// `resident` was evicted and left the shelter for good (GAME_RULES § 9.9).
    ResidentEvicted {
        /// The resident, which no longer exists.
        resident: crate::ids::ResidentId,
    },
    /// `resident` has a new name (GAME_RULES § 9.9).
    ResidentRenamed {
        /// The resident.
        resident: crate::ids::ResidentId,
    },
    /// The hair salon changed the appearance of `resident` (GAME_RULES § 14.2).
    AppearanceChanged {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// Currency paid.
        cells: crate::units::Milli,
    },
    /// The shelter has a new name (GAME_RULES § 14.1).
    ShelterRenamed,
    /// `room` was disabled by a power shortage: it neither produces nor consumes
    /// (GAME_RULES § 2.4).
    RoomDisabled {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// `room`, disabled by a power shortage, works again (GAME_RULES § 2.4).
    RoomEnabled {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The new `item` of type `def` was put in the inventory (GAME_RULES § 10.2).
    ItemReceived {
        /// The item.
        item: crate::ids::ItemId,
        /// Item type.
        def: crate::ids::ContentId,
        /// Where it comes from.
        source: crate::model::ItemSource,
    },
    /// An item of type `def` was turned into scrap (GAME_RULES § 10.2 and § 10.4).
    ItemScrapped {
        /// Item type.
        def: crate::ids::ContentId,
        /// Scrap added to the stock (what did not fit is lost).
        scrap: crate::units::Milli,
        /// Why.
        reason: crate::model::ScrapReason,
    },
    /// A stored item was sold (GAME_RULES § 13.1).
    ItemSold {
        /// Item type.
        def: crate::ids::ContentId,
        /// Currency earned.
        cells: crate::units::Milli,
    },
    /// `resident` equipped `item`; `replaced` went back to the inventory (GAME_RULES
    /// § 10.3).
    ItemEquipped {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// The item.
        item: crate::ids::ItemId,
        /// Item taken off the same slot.
        replaced: Option<crate::ids::ItemId>,
    },
    /// `resident` put `item` back in the inventory (GAME_RULES § 10.3).
    ItemUnequipped {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// The item.
        item: crate::ids::ItemId,
    },
    /// The workshop `room` started `recipe` (GAME_RULES § 10.5).
    CraftStarted {
        /// The workshop.
        room: crate::ids::RoomId,
        /// Recipe.
        recipe: crate::ids::ContentId,
    },
    /// The craft of `room` is over: it waits for the collection (§ 10.5).
    CraftReady {
        /// The workshop.
        room: crate::ids::RoomId,
    },
    /// The craft of `room` was collected (§ 10.5).
    CraftCollected {
        /// The workshop.
        room: crate::ids::RoomId,
        /// Recipe.
        recipe: crate::ids::ContentId,
        /// Item made; `None` for a theme.
        item: Option<crate::ids::ItemId>,
    },
    /// The craft of `room` was given up and its cost and ingredients given back (§ 10.5).
    CraftCancelled {
        /// The workshop.
        room: crate::ids::RoomId,
        /// Recipe.
        recipe: crate::ids::ContentId,
    },
    /// The shelter learned the plan of `recipe` (GAME_RULES § 10.6).
    PlanLearned {
        /// Recipe.
        recipe: crate::ids::ContentId,
    },
    /// A plan already known was turned into scrap (§ 10.6).
    PlanDuplicated {
        /// Recipe.
        recipe: crate::ids::ContentId,
        /// Scrap added to the stock (what did not fit is lost).
        scrap: crate::units::Milli,
    },
    /// The theme of `room` changed (GAME_RULES § 10.7).
    RoomThemeChanged {
        /// The room.
        room: crate::ids::RoomId,
        /// New theme, or `None`.
        theme: Option<crate::ids::ContentId>,
    },
    /// A stock was changed by the test-only command `Command::TestAdjustStock`.
    #[cfg(any(test, feature = "test-support"))]
    TestStockAdjusted {
        /// Resource.
        resource: crate::ids::ContentId,
        /// Amount added (negative: removed).
        amount: crate::units::Milli,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{id, units};

    #[test]
    fn gameplay_events_serialize_with_their_identifiers() {
        let event = SimEvent::RoomBuilt {
            room: crate::ids::RoomId(12),
        };
        assert_eq!(
            serde_json::to_string(&event).unwrap(),
            r#"{"type":"room_built","room":12}"#
        );
    }

    #[test]
    fn event_serializes_with_a_snake_case_type() {
        let event = SimEvent::TestStockAdjusted {
            resource: id("test:food"),
            amount: units(5),
        };
        assert_eq!(
            serde_json::to_string(&event).unwrap(),
            r#"{"type":"test_stock_adjusted","resource":"test:food","amount":5000}"#
        );
    }
}
