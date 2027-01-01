//! Property tests: invariants of the state under random sequences of commands, and the
//! round trip of a save (docs/QUALITY.md § 2). Enriched at each phase with the new
//! commands.

use openshelter_core::AcceleratorTarget;
use openshelter_core::NewGameOptions;
use openshelter_core::constants::TICK;
use openshelter_core::ids::{ItemId, ResidentId, RobotId, RoomId, TeamId};
use openshelter_core::model::EquipSlot;
use openshelter_core::save;
use openshelter_core::test_support::{fixture_registry, id, units};
use openshelter_core::units::{Milli, Ms};
use openshelter_core::{Command, GameState, Simulation};
use proptest::prelude::*;

/// Random cases per property.
const CASES: u32 = 256;
/// Commands per case.
const COMMANDS: usize = 200;
/// Game time covered by a case.
const DURATION: Ms = Ms::from_seconds(3_600);
/// Longest wait after a command: 200 waits of less than 18 s fit in one hour.
const MAX_WAIT_MS: u64 = 18_000;

/// Random cases of the save round trip.
const SAVE_CASES: u32 = 64;
/// Commands per case of the save round trip.
const SAVE_COMMANDS: usize = 60;

/// Room types of the `test_minimal` fixture, the entrance included (refused).
const QUESTS: [&str; 2] = ["test:errand", "test:first"];

const LOOT_TABLES: [&str; 3] = ["test:junk", "test:early", "test:late"];

const ROOM_TYPES: [&str; 11] = [
    "test:entrance",
    "test:dormitory",
    "test:generator",
    "test:gym",
    "test:kitchen",
    "test:loom",
    "test:office",
    "test:radio",
    "test:storage",
    "test:water_plant",
    "test:workshop",
];

/// Item types of the `test_minimal` fixture, and one unknown (refused).
const ITEM_TYPES: [&str; 6] = [
    "test:hound",
    "test:blade",
    "test:coverall",
    "test:gear",
    "test:wire",
    "test:nothing",
];

/// Recipes of the `test_minimal` fixture, and one unknown (refused).
const RECIPES: [&str; 4] = ["test:blade", "test:calm", "test:coverall", "test:nothing"];

/// Incident types of the `test_minimal` fixture, and one unknown (refused).
const INCIDENT_TYPES: [&str; 4] = ["test:fire", "test:rats", "test:raiders", "test:flood"];

/// Any command of the player, on small coordinates and identifiers so that many of them
/// are accepted.
fn command() -> impl Strategy<Value = Command> {
    prop_oneof![3 => shelter_command(), 2 => equipment_command()]
}

/// Commands of the service robots (phase 5).
fn robot_command() -> impl Strategy<Value = Command> {
    prop_oneof![
        Just(Command::TestGiveRobot {
            def: id("test:bot")
        }),
        (1..60_u32, proptest::option::of(0..4_u8)).prop_map(|(robot, floor)| {
            Command::PlaceRobot {
                robot: RobotId(robot),
                floor,
            }
        }),
        (1..60_u32).prop_map(|robot| Command::SendRobot {
            robot: RobotId(robot)
        }),
        (1..60_u32).prop_map(|robot| Command::RecallRobot {
            robot: RobotId(robot)
        }),
        (1..60_u32).prop_map(|robot| Command::RepairRobot {
            robot: RobotId(robot)
        }),
    ]
}

/// Commands of the crates (phase 5).
fn crate_command() -> impl Strategy<Value = Command> {
    let supply = || prop_oneof![Just(id("test:box")), Just(id("test:kennel"))];
    prop_oneof![
        supply().prop_map(|supply| Command::TestGiveCrate { supply }),
        supply().prop_map(|supply| Command::OpenCrate { supply }),
        (0..3_u32).prop_map(|slot| Command::ClaimObjective { slot }),
        (1..30_u32).prop_map(|room| Command::CatchVisitor { room: RoomId(room) }),
        (1999..2030_u16, 0..14_u8, 0..33_u8).prop_map(|(year, month, day)| {
            let date = openshelter_core::model::CalendarDate { year, month, day };
            Command::SetCalendarDate { date }
        }),
        (0..3_u32).prop_map(|slot| Command::RerollObjective { slot }),
    ]
}

/// Commands of the equipment (phase 3).
fn equipment_command() -> impl Strategy<Value = Command> {
    let room = 1..40_u32;
    prop_oneof![
        (0..ITEM_TYPES.len()).prop_map(|item| Command::TestGiveItem {
            def: id(ITEM_TYPES[item]),
        }),
        (1..12_u32, 1..60_u32).prop_map(|(resident, item)| Command::EquipItem {
            resident: ResidentId(resident),
            item: ItemId(item),
        }),
        (1..12_u32, 0..3_u8).prop_map(|(resident, slot)| Command::UnequipItem {
            resident: ResidentId(resident),
            slot: match slot {
                0 => EquipSlot::Weapon,
                1 => EquipSlot::Outfit,
                _ => EquipSlot::Pet,
            },
        }),
        (1..60_u32).prop_map(|item| Command::ScrapItem { item: ItemId(item) }),
        (1..60_u32).prop_map(|item| Command::SellItem { item: ItemId(item) }),
        robot_command(),
        crate_command(),
        (room.clone(), 0..RECIPES.len()).prop_map(|(room, recipe)| Command::StartCraft {
            room: RoomId(room),
            recipe: id(RECIPES[recipe]),
        }),
        room.clone()
            .prop_map(|room| Command::CancelCraft { room: RoomId(room) }),
        (0..RECIPES.len()).prop_map(|recipe| Command::TestGrantPlan {
            recipe: id(RECIPES[recipe]),
        }),
        (1..12_u32, 0..3_u32, 0..3_u32).prop_map(|(resident, medkits, antirads)| {
            Command::StartExploration {
                resident: ResidentId(resident),
                medkits,
                antirads,
            }
        }),
        (
            0..QUESTS.len(),
            proptest::collection::vec(1..12_u32, 1..3),
            0..2_u32
        )
            .prop_map(|(quest, team, medkits)| Command::StartQuest {
                quest: id(QUESTS[quest]),
                team: team.into_iter().map(ResidentId).collect(),
                medkits,
            }),
        (1..80_u32, 0..2_u32).prop_map(|(team, option)| Command::QuestChoose {
            team: TeamId(team),
            option,
        }),
        (1..80_u32, 0..4_u32).prop_map(|(team, enemy)| Command::QuestTarget {
            team: TeamId(team),
            enemy,
        }),
        (1..80_u32, 1..12_u32).prop_map(|(team, resident)| Command::QuestCritical {
            team: TeamId(team),
            resident: ResidentId(resident),
        }),
        prop_oneof![
            (1..12_u32).prop_map(|r| AcceleratorTarget::Expedition(ResidentId(r))),
            (1..80_u32).prop_map(|t| AcceleratorTarget::Team(TeamId(t))),
            (1..80_u32).prop_map(|r| AcceleratorTarget::Craft(RoomId(r))),
        ]
        .prop_map(|target| Command::UseAccelerator { target }),
        (1..80_u32).prop_map(|team| Command::AbandonQuest { team: TeamId(team) }),
        (1..80_u32, 1..12_u32).prop_map(|(team, resident)| Command::QuestUseMedkit {
            team: TeamId(team),
            resident: ResidentId(resident),
        }),
        (1..12_u32).prop_map(|resident| Command::RecallExplorer {
            resident: ResidentId(resident),
        }),
        (1..12_u32).prop_map(|resident| Command::ClearExpeditionReport {
            resident: ResidentId(resident),
        }),
        (0..LOOT_TABLES.len()).prop_map(|table| Command::TestRollLoot {
            table: id(LOOT_TABLES[table]),
        }),
        (room.clone(), any::<bool>()).prop_map(|(room, calm)| Command::SetRoomTheme {
            room: RoomId(room),
            theme: calm.then(|| id("test:calm")),
        }),
        // Scrap to pay for the crafts.
        (0..50_i64).prop_map(|amount| Command::TestAdjustStock {
            resource: id("test:scrap"),
            amount: units(amount),
        }),
    ]
}

/// Commands of the shelter and of its residents (phases 1 and 2).
fn shelter_command() -> impl Strategy<Value = Command> {
    let room = 1..40_u32;
    let resident = 1..12_u32;
    prop_oneof![
        (0..ROOM_TYPES.len(), 0..4_u8, 0..27_u8).prop_map(|(def, floor, column)| {
            Command::BuildRoom {
                def: id(ROOM_TYPES[def]),
                floor,
                column,
            }
        }),
        (0..4_u8, 0..27_u8).prop_map(|(floor, column)| Command::BuildElevator { floor, column }),
        room.clone()
            .prop_map(|room| Command::UpgradeRoom { room: RoomId(room) }),
        room.clone()
            .prop_map(|room| Command::DestroyRoom { room: RoomId(room) }),
        (resident.clone(), proptest::option::of(room.clone())).prop_map(|(resident, room)| {
            Command::AssignResident {
                resident: ResidentId(resident),
                room: room.map(RoomId),
            }
        }),
        resident.clone().prop_map(|resident| Command::UseMedkit {
            resident: ResidentId(resident),
        }),
        resident.clone().prop_map(|resident| Command::UseAntirad {
            resident: ResidentId(resident),
        }),
        resident
            .clone()
            .prop_map(|resident| Command::ReviveResident {
                resident: ResidentId(resident),
            }),
        resident
            .clone()
            .prop_map(|resident| Command::DismissFallen {
                resident: ResidentId(resident),
            }),
        resident
            .clone()
            .prop_map(|resident| Command::EvictResident {
                resident: ResidentId(resident),
            }),
        (resident.clone(), "[ a-zé\t]{0,30}").prop_map(|(resident, name)| {
            Command::RenameResident {
                resident: ResidentId(resident),
                first_name: name.clone(),
                last_name: name,
            }
        }),
        "[ a-zé\t]{0,30}".prop_map(|name| Command::RenameShelter { name }),
        Just(Command::TutorialArrival),
        Just(Command::EndTutorial),
        (resident.clone(), 0..4_u8, 0..10_u8, 0..12_u8, any::<bool>()).prop_map(
            |(resident, hair_style, hair_color, outfit_color, beard)| Command::SetAppearance {
                resident: ResidentId(resident),
                look: openshelter_core::model::Look {
                    hair_style,
                    hair_color,
                    outfit_color,
                    beard,
                },
            }
        ),
        // Medkits and anti-rad to use.
        (0..2_usize, 0..5_i64).prop_map(|(resource, amount)| Command::TestAdjustStock {
            resource: id(["test:medkit", "test:antirad"][resource]),
            amount: units(amount),
        }),
        (resident, room.clone()).prop_map(|(resident, room)| Command::SwapResident {
            resident: ResidentId(resident),
            room: RoomId(room),
        }),
        room.clone()
            .prop_map(|room| Command::Collect { room: RoomId(room) }),
        room.clone()
            .prop_map(|room| Command::Rush { room: RoomId(room) }),
        (room.clone(), 0..INCIDENT_TYPES.len()).prop_map(|(room, incident)| {
            Command::TestStartIncident {
                room: RoomId(room),
                incident: id(INCIDENT_TYPES[incident]),
            }
        }),
        // Currency only: the other stocks change by the rules alone.
        (0..2_000_i64).prop_map(|amount| Command::TestAdjustStock {
            resource: id("test:cells"),
            amount: units(amount),
        }),
    ]
}

/// No stock below 0 nor above its capacity; each resident in at most one room, listed by it;
/// radiation at most `max_health`, health between 0 and `max_health − radiation`, level within the
/// progression; each
/// incident in an existing room, with health left; raiders have been in their room.
fn check_invariants(state: &GameState, base_max_health: Milli) -> Result<(), TestCaseError> {
    for (resource, stock) in state.stocks() {
        prop_assert!(stock >= Milli::ZERO, "{resource} is negative: {stock:?}");
        if let Some(capacity) = state.storage_capacity(resource) {
            prop_assert!(stock <= capacity, "{resource}: {stock:?} > {capacity:?}");
        }
    }
    for resident in state.residents() {
        let listed: Vec<RoomId> = state
            .rooms()
            .filter(|room| room.residents().contains(&resident.id()))
            .map(openshelter_core::model::Room::id)
            .collect();
        let expected: Vec<RoomId> = resident.room().into_iter().collect();
        prop_assert_eq!(listed, expected);
        let max_health = resident.max_health(base_max_health);
        prop_assert!((1..=50).contains(&resident.level()));
        if !resident.is_adult() {
            prop_assert_eq!(resident.room(), None, "child at work");
        }
        prop_assert!(resident.radiation() <= max_health);
        prop_assert!(resident.health() >= Milli::ZERO);
        prop_assert!(resident.health() <= max_health - resident.radiation());
    }
    // Outside: an exploration of a living explorer, and no room.
    for resident in state.residents() {
        let outside = state
            .expedition(resident.id())
            .is_some_and(openshelter_core::model::Expedition::is_outside);
        let questing = state
            .quest_teams()
            .any(|team| team.members().contains(&resident.id()));
        prop_assert_eq!(
            resident.away().is_some(),
            outside || questing,
            "{:?}",
            resident.id()
        );
        if resident.away().is_some() {
            prop_assert_eq!(resident.room(), None);
        }
    }
    for item in state.items() {
        prop_assert!(
            ITEM_TYPES.contains(&item.def().to_string().as_str()),
            "unknown item {item:?}"
        );
    }
    // An equipped item exists and is worn once.
    let fallen = state
        .fallen()
        .map(openshelter_core::model::Fallen::resident);
    prop_assert!(state.robots().count() <= 2, "too many robots");
    let mut floors = std::collections::BTreeSet::new();
    for robot in state.robots() {
        prop_assert!(robot.health() >= Milli::ZERO);
        if let Some(floor) = robot.floor() {
            prop_assert!(floors.insert(floor), "two robots on floor {floor}");
        }
    }
    let mut worn = std::collections::BTreeSet::new();
    for resident in state.residents().chain(fallen) {
        for slot in [EquipSlot::Weapon, EquipSlot::Outfit, EquipSlot::Pet] {
            if let Some(item) = resident.equipped(slot) {
                prop_assert!(state.item(item).is_some(), "unknown item {item:?}");
                prop_assert!(worn.insert(item), "{item:?} worn twice");
            }
        }
    }
    for (room, craft) in state.crafts() {
        prop_assert!(state.room(room).is_some(), "craft in unknown room {room:?}");
        prop_assert!(craft.elapsed() <= craft.cycle());
    }
    for fallen in state.fallen() {
        prop_assert!(state.resident(fallen.resident().id()).is_none());
        prop_assert!(fallen.resident().room().is_none());
        if let Some(room) = fallen
            .place()
            .and_then(openshelter_core::model::FallenPlace::room)
        {
            prop_assert!(
                state.room(room).is_some(),
                "fallen in unknown room {room:?}"
            );
        }
    }
    for (room, incident) in state.incidents() {
        prop_assert!(
            state.room(room).is_some(),
            "incident in unknown room {room:?}"
        );
        prop_assert!(incident.health() > Milli::ZERO);
        if let Some(raid) = incident.raid() {
            prop_assert!(raid.visited().contains(&room));
            prop_assert!(raid.door() >= Milli::ZERO);
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn random_commands_keep_the_stocks_within_bounds(
        seed in any::<u64>(),
        steps in proptest::collection::vec((command(), 100..MAX_WAIT_MS), COMMANDS),
    ) {
        let mut sim = Simulation::new_game(fixture_registry("test_minimal"), seed, NewGameOptions::default()).unwrap();
        let base_max_health = sim.registry().rules().base_max_health;
        for (command, wait) in steps {
            let _ = sim.apply(command);
            sim.advance(Ms::from_millis(wait));
            sim.drain_events();
            check_invariants(sim.state(), base_max_health)?;
        }
        let rest = DURATION.checked_sub(sim.state().time()).unwrap_or(Ms::ZERO);
        sim.advance(rest);
        check_invariants(sim.state(), base_max_health)?;
    }
}

/// A wait of whole steps: the time not yet run (less than a step) is not part of a save,
/// so the game is saved between two steps.
fn whole_steps() -> impl Strategy<Value = u64> {
    (1..MAX_WAIT_MS / TICK.as_millis()).prop_map(|steps| steps * TICK.as_millis())
}

/// Saves `sim` to JSON text and loads it back with the same packs.
fn reload(sim: &Simulation) -> Simulation {
    let text = save::to_json(&sim.to_save()).expect("save");
    let file = save::from_json(&text).expect("read back");
    Simulation::from_save(fixture_registry("test_minimal"), file).expect("resume")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SAVE_CASES))]

    #[test]
    fn saved_game_loads_back_and_goes_on_identically(
        seed in any::<u64>(),
        steps in proptest::collection::vec((command(), whole_steps()), SAVE_COMMANDS),
        after in proptest::collection::vec((command(), whole_steps()), 10),
    ) {
        let mut sim = Simulation::new_game(fixture_registry("test_minimal"), seed, NewGameOptions::default()).unwrap();
        for (command, wait) in steps {
            let _ = sim.apply(command);
            sim.advance(Ms::from_millis(wait));
        }
        let mut loaded = reload(&sim);
        prop_assert_eq!(loaded.state().hash(), sim.state().hash());
        prop_assert_eq!(loaded.state(), sim.state());
        prop_assert_eq!(loaded.rng(), sim.rng());
        for (command, wait) in after {
            prop_assert_eq!(sim.apply(command.clone()), loaded.apply(command));
            sim.advance(Ms::from_millis(wait));
            loaded.advance(Ms::from_millis(wait));
        }
        prop_assert_eq!(loaded.state().hash(), sim.state().hash());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SAVE_CASES))]

    #[test]
    fn offline_progression_keeps_the_invariants_and_starts_no_incident(
        seed in any::<u64>(),
        steps in proptest::collection::vec((command(), 100..MAX_WAIT_MS), SAVE_COMMANDS),
        away in 0..48 * 3_600_000_u64,
    ) {
        let mut sim = Simulation::new_game(fixture_registry("test_minimal"), seed, NewGameOptions::default()).unwrap();
        for (command, wait) in steps {
            let _ = sim.apply(command);
            sim.advance(Ms::from_millis(wait));
        }
        let before: Vec<_> = sim.state().incidents().map(|(room, _)| room).collect();
        let base_max_health = sim.registry().rules().base_max_health;
        let report = sim.catch_up(Ms::from_millis(away));
        prop_assert!(report.duration <= sim.registry().rules().max_offline);
        check_invariants(sim.state(), base_max_health)?;
        // Incidents are frozen: no new one, none removed except with its room.
        for (room, _) in sim.state().incidents() {
            prop_assert!(before.contains(&room));
        }
    }
}
