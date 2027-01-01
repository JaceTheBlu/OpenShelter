//! Same seed, same pack and same timed commands give the same state, byte for byte.
//!
//! Enriched at each phase with the new commands and systems (docs/QUALITY.md § 2).

use std::sync::Arc;

use openshelter_core::NewGameOptions;
use openshelter_core::data::load_packs;
use openshelter_core::ids::{ItemId, ResidentId, RoomId};
use openshelter_core::model::{CalendarDate, EquipSlot};
use openshelter_core::test_support::{fixture_registry, id, units};
use openshelter_core::units::Ms;
use openshelter_core::{Command, Simulation};

/// One hour of game time.
const ONE_HOUR: Ms = Ms::from_seconds(3_600);

/// A command and the game time at which it is applied.
type TimedCommand = (Ms, Command);

fn adjust(resource: &str, amount: i64) -> Command {
    Command::TestAdjustStock {
        resource: id(resource),
        amount: units(amount),
    }
}

fn build(def: &str, column: u8, floor: u8) -> Command {
    Command::BuildRoom {
        def: id(def),
        floor,
        column,
    }
}

fn assign(resident: u32, room: Option<u32>) -> Command {
    Command::AssignResident {
        resident: ResidentId(resident),
        room: room.map(RoomId),
    }
}

fn collect(room: u32) -> Command {
    Command::Collect { room: RoomId(room) }
}

fn scenario() -> Vec<TimedCommand> {
    vec![
        (Ms::ZERO, adjust("test:food", 10)),
        (Ms::from_seconds(10), build("test:generator", 4, 0)),
        (
            Ms::from_seconds(20),
            Command::BuildElevator {
                floor: 1,
                column: 3,
            },
        ),
        (Ms::from_seconds(30), build("test:kitchen", 4, 1)),
        // Refused (not adjacent).
        (Ms::from_seconds(40), build("test:kitchen", 20, 5)),
        (Ms::from_seconds(50), build("test:generator", 7, 0)),
        (
            Ms::from_seconds(60),
            Command::UpgradeRoom { room: RoomId(9) },
        ),
        (
            Ms::from_seconds(70),
            Command::DestroyRoom { room: RoomId(11) },
        ),
        (Ms::from_seconds(80), assign(3, Some(9))),
        (Ms::from_seconds(85), assign(4, Some(9))),
        (Ms::from_seconds(88), assign(3, None)),
        (Ms::from_seconds(90), adjust("test:water", -5)),
        // Refused (the generator is not ready yet).
        (Ms::from_seconds(95), collect(9)),
        // Production of the generator, with resident 4: collected now and then.
        (Ms::from_seconds(300), collect(9)),
        (Ms::from_seconds(600), adjust("test:cells", 100)),
        (Ms::from_seconds(900), collect(9)),
        // Rushes: drawn with the generator of the simulation, one refused (not rushable).
        (Ms::from_seconds(905), Command::Rush { room: RoomId(9) }),
        (Ms::from_seconds(910), Command::Rush { room: RoomId(1) }),
        (Ms::from_seconds(1_200), Command::Rush { room: RoomId(9) }),
        (Ms::from_seconds(1_500), collect(9)),
        (Ms::from_seconds(1_505), Command::Rush { room: RoomId(9) }),
        (Ms::from_seconds(1_510), Command::Rush { room: RoomId(9) }),
        (Ms::from_seconds(2_100), collect(9)),
        // Incidents: a fire in the generator (2 modules, capacity 4, resident 4 inside),
        // helpers above its capacity, a destruction refused.
        (
            Ms::from_seconds(2_200),
            Command::TestStartIncident {
                room: RoomId(9),
                incident: id("test:fire"),
            },
        ),
        (Ms::from_seconds(2_201), assign(5, Some(9))),
        (Ms::from_seconds(2_202), assign(6, Some(9))),
        (Ms::from_seconds(2_203), assign(7, Some(9))),
        (Ms::from_seconds(2_204), assign(8, Some(9))),
        (
            Ms::from_seconds(2_205),
            Command::DestroyRoom { room: RoomId(9) },
        ),
        // Raiders at the entrance: they break the door, then go through the shelter.
        (
            Ms::from_seconds(2_300),
            Command::TestStartIncident {
                room: RoomId(1),
                incident: id("test:raiders"),
            },
        ),
        // Refused (unknown resource): must not change anything either.
        (Ms::from_seconds(1_200), adjust("test:gold", 1)),
        (Ms::from_seconds(3_000), adjust("test:power", 7)),
    ]
}

/// Runs one hour on the `test_minimal` fixture, advancing by `frame` at a time and
/// applying each command as soon as its time is reached.
fn run(seed: u64, commands: &[TimedCommand], frame: Ms) -> Simulation {
    run_on("test_minimal", seed, commands, frame)
}

/// [`run`] on the fixture `name`.
fn run_on(name: &str, seed: u64, commands: &[TimedCommand], frame: Ms) -> Simulation {
    let mut sim =
        Simulation::new_game(fixture_registry(name), seed, NewGameOptions::default()).unwrap();
    let mut pending = commands.iter().peekable();
    while sim.state().time() < ONE_HOUR {
        while let Some((_, command)) = pending.next_if(|(at, _)| *at <= sim.state().time()) {
            let _ = sim.apply(command.clone());
        }
        sim.advance(frame);
        sim.drain_events();
    }
    sim
}

#[test]
fn same_seed_and_commands_give_the_same_hash_after_one_hour() {
    let frame = Ms::from_millis(16);
    let a = run(42, &scenario(), frame);
    let b = run(42, &scenario(), frame);
    assert!(a.state().time() >= ONE_HOUR);
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.state(), b.state());
    assert_eq!(a.rng(), b.rng());
    // The generator produced and was collected: its resident gained experience (unless
    // the raiders killed it).
    let worker = a.state().resident(ResidentId(4));
    assert!(worker.is_none_or(|resident| resident.xp() > 0));
    // At least one rush was accepted.
    assert_ne!(a.state().room(RoomId(9)).unwrap().rushes(), &[]);
    // Resident 5 joined the fight against the fire: it won the experience of the fire.
    let helper = a.state().resident(ResidentId(5));
    assert!(helper.is_none_or(|resident| resident.xp() > 0));
}

#[test]
fn frame_length_does_not_change_the_result() {
    let a = run(42, &scenario(), Ms::from_millis(16));
    let b = run(42, &scenario(), Ms::from_millis(100));
    assert_eq!(a.state().hash(), b.state().hash());
}

#[test]
fn other_commands_give_another_hash() {
    let frame = Ms::from_millis(100);
    let mut commands = scenario();
    commands.push((Ms::from_seconds(3_500), adjust("test:food", 1)));
    let a = run(42, &scenario(), frame);
    let b = run(42, &commands, frame);
    assert_ne!(a.state().hash(), b.state().hash());
}

#[test]
fn levels_gained_are_deterministic() {
    // Collections every 40 s for one hour: resident 4 reaches several levels.
    let mut commands = vec![
        (Ms::ZERO, build("test:generator", 4, 0)),
        (Ms::from_seconds(1), assign(4, Some(9))),
    ];
    commands.extend((1..90).map(|n| (Ms::from_seconds(40 * n), collect(9))));
    let a = run(42, &commands, Ms::from_millis(100));
    let b = run(42, &commands, Ms::from_millis(100));
    assert!(a.state().resident(ResidentId(4)).unwrap().level() > 1);
    assert_eq!(a.state().hash(), b.state().hash());
}

#[test]
fn training_is_deterministic() {
    // Resident 4 trains for 30 minutes in a gym.
    let commands = vec![
        (Ms::ZERO, build("test:gym", 4, 0)),
        (Ms::from_seconds(1), assign(4, Some(9))),
        (Ms::from_seconds(1_800), assign(4, None)),
    ];
    let a = run(42, &commands, Ms::from_millis(100));
    let b = run(42, &commands, Ms::from_millis(100));
    let vigor = openshelter_core::ids::ContentId::parse("test:vigor").unwrap();
    assert!(
        a.state()
            .resident(ResidentId(4))
            .unwrap()
            .base_aptitude(&vigor)
            > 1
    );
    assert_eq!(a.state().hash(), b.state().hash());
}

#[test]
fn courtships_are_deterministic() {
    // The six starting residents move into the entrance, then four into a dormitory.
    let mut commands = vec![(Ms::ZERO, build("test:dormitory", 4, 0))];
    commands.extend((3..7).map(|resident| (Ms::from_seconds(1), assign(resident, Some(9)))));
    let a = run(42, &commands, Ms::from_millis(100));
    let b = run(42, &commands, Ms::from_millis(100));
    assert_eq!(a.state().hash(), b.state().hash());
}

#[test]
fn births_are_deterministic() {
    // The six starting residents move into a dormitory of three modules: couples in the
    // first hour, then their children during a day away.
    let mut commands: Vec<_> = [4, 7, 10]
        .into_iter()
        .map(|column| (Ms::ZERO, build("test:dormitory", column, 0)))
        .collect();
    commands.extend((3..9).map(|resident| (Ms::from_seconds(1), assign(resident, Some(9)))));
    let mut a = run(42, &commands, Ms::from_millis(100));
    let mut b = run(42, &commands, Ms::from_millis(100));
    let report = a.catch_up(Ms::from_seconds(86_400));
    assert_eq!(report, b.catch_up(Ms::from_seconds(86_400)));
    assert!(!report.arrivals.is_empty());
    assert_eq!(a.state().hash(), b.state().hash());
}

#[test]
fn offline_progression_is_deterministic() {
    let frame = Ms::from_millis(16);
    let mut a = run(42, &scenario(), frame);
    let mut b = run(42, &scenario(), frame);
    let away = Ms::from_seconds(6 * 3_600 + 7);
    let report_a = a.catch_up(away);
    let report_b = b.catch_up(away);
    assert_eq!(report_a, report_b);
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.rng(), b.rng());
}

#[test]
fn recruitment_is_deterministic() {
    // Residents 3 and 4 work a radio for half an hour, then the player leaves for a day.
    let commands = vec![
        (Ms::ZERO, build("test:radio", 4, 0)),
        (Ms::from_seconds(1), assign(3, Some(9))),
        (Ms::from_seconds(1), assign(4, Some(9))),
    ];
    let mut a = run(42, &commands, Ms::from_millis(100));
    let mut b = run(42, &commands, Ms::from_millis(100));
    assert!(a.state().population() > 6);
    let away = Ms::from_seconds(86_400);
    assert_eq!(a.catch_up(away), b.catch_up(away));
    assert_eq!(a.state().hash(), b.state().hash());
}

#[test]
fn wanderers_are_deterministic() {
    // Two days away with room for two: wanderers knock at the door.
    let mut a = run(7, &[], Ms::from_millis(100));
    let mut b = run(7, &[], Ms::from_millis(100));
    let away = Ms::from_seconds(86_400);
    let report = a.catch_up(away);
    assert_eq!(report, b.catch_up(away));
    assert!(!report.arrivals.is_empty());
    assert_eq!(a.state().hash(), b.state().hash());
}

#[test]
fn falls_and_revivals_are_deterministic() {
    // A day without food, then the first resident is revived and another one dismissed.
    let revive = |sim: &mut Simulation| {
        sim.catch_up(Ms::from_seconds(86_400));
        sim.apply(Command::ReviveResident {
            resident: ResidentId(3),
        })
        .unwrap();
        sim.apply(Command::DismissFallen {
            resident: ResidentId(4),
        })
        .unwrap();
        sim.advance(Ms::from_seconds(60));
        sim.state().hash()
    };
    let mut a = run(42, &[], Ms::from_millis(100));
    let mut b = run(42, &[], Ms::from_millis(100));
    assert_eq!(revive(&mut a), revive(&mut b));
}

#[test]
fn evictions_and_names_are_deterministic() {
    let commands = vec![
        (
            Ms::from_seconds(1),
            Command::EvictResident {
                resident: ResidentId(3),
            },
        ),
        (
            Ms::from_seconds(2),
            Command::RenameResident {
                resident: ResidentId(4),
                first_name: " Ada ".to_owned(),
                last_name: "Roy".to_owned(),
            },
        ),
    ];
    let a = run(42, &commands, Ms::from_millis(100));
    let b = run(42, &commands, Ms::from_millis(100));
    assert_eq!(a.state().resident(ResidentId(3)), None);
    assert_eq!(
        a.state().resident(ResidentId(4)).unwrap().first_name(),
        "Ada"
    );
    assert_eq!(a.state().hash(), b.state().hash());
}

fn give(def: &str) -> Command {
    Command::TestGiveItem { def: id(def) }
}

/// The equipment (phase 3) on the `test_minimal` fixture.
fn equipment_scenario() -> Vec<TimedCommand> {
    // Six items for four places: the last two become scrap.
    let mut commands: Vec<TimedCommand> = ["blade", "coverall", "wire", "wire", "gear", "blade"]
        .iter()
        .map(|item| (Ms::from_seconds(1), give(&format!("test:{item}"))))
        .collect();
    commands.push((Ms::from_seconds(2), build("test:workshop", 4, 0)));
    // Items 9 (blade) and 10 (coverall): the identifiers follow those of the new game.
    for (resident, item) in [(3, 9), (4, 10)] {
        let resident = ResidentId(resident);
        let item = ItemId(item);
        commands.push((Ms::from_seconds(3), Command::EquipItem { resident, item }));
    }
    // Item 11 is a wire.
    let item = ItemId(11);
    commands.push((Ms::from_seconds(4), Command::ScrapItem { item }));
    // The workshop (room 13, after the items) makes a theme with two residents.
    let room = RoomId(13);
    let recipe = id("test:calm");
    commands.push((Ms::from_seconds(5), assign(5, Some(13))));
    commands.push((Ms::from_seconds(6), Command::StartCraft { room, recipe }));
    commands.push((Ms::from_seconds(2_000), Command::Collect { room }));
    // The same plan twice: learned, then turned into scrap.
    for _ in 0..2 {
        let recipe = id("test:blade");
        commands.push((Ms::from_seconds(2_100), Command::TestGrantPlan { recipe }));
    }
    // A dormitory takes the theme made.
    commands.push((Ms::from_seconds(2_200), build("test:dormitory", 7, 0)));
    let theme = Some(id("test:calm"));
    commands.push((
        Ms::from_seconds(2_300),
        Command::SetRoomTheme {
            room: RoomId(14),
            theme,
        },
    ));
    commands
}

#[test]
fn equipment_is_deterministic() {
    let commands = equipment_scenario();
    let a = run_on("test_minimal", 42, &commands, Ms::from_millis(16));
    let b = run_on("test_minimal", 42, &commands, Ms::from_millis(100));
    assert_eq!(a.state().items().count(), 3);
    let worn = a
        .state()
        .items()
        .filter(|item| a.state().is_equipped(item.id()));
    assert_eq!(worn.count(), 2);
    let theme = openshelter_core::ids::ContentId::parse("test:calm").unwrap();
    assert!(a.state().owns_theme(&theme));
    assert!(a.state().rooms().any(|room| room.theme() == Some(&theme)));
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.state(), b.state());
}

/// Explorations (phase 4) on the `test_minimal` fixture.
fn exploration_scenario() -> Vec<TimedCommand> {
    [(1, 3), (2, 4), (3, 5)]
        .iter()
        .map(|&(second, resident)| {
            let command = Command::StartExploration {
                resident: ResidentId(resident),
                medkits: 0,
                antirads: 0,
            };
            (Ms::from_seconds(second), command)
        })
        .chain([(
            Ms::from_seconds(1_800),
            Command::RecallExplorer {
                resident: ResidentId(4),
            },
        )])
        .collect()
}

#[test]
fn explorations_are_deterministic() {
    let commands = exploration_scenario();
    let a = run_on("test_minimal", 42, &commands, Ms::from_millis(16));
    let b = run_on("test_minimal", 42, &commands, Ms::from_millis(100));
    assert_eq!(a.state().expeditions().count(), 3);
    assert!(a.state().expeditions().all(|e| e.rounds() > 0));
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.state(), b.state());
    assert_eq!(a.rng(), b.rng());
}

/// A quest (phase 4) with a choice made and one left to its default.
#[test]
fn quests_are_deterministic() {
    let mut commands = vec![(Ms::from_seconds(1), build("test:office", 4, 0))];
    commands.push((
        Ms::from_seconds(2),
        Command::StartQuest {
            quest: id("test:errand"),
            team: vec![ResidentId(3), ResidentId(4)],
            medkits: 0,
        },
    ));
    let a = run_on("test_minimal", 42, &commands, Ms::from_millis(16));
    let b = run_on("test_minimal", 42, &commands, Ms::from_millis(100));
    let done = openshelter_core::queries::quest_record(a.state(), &id("test:errand"));
    assert_eq!(done.map(|record| record.successes), Some(1));
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.state(), b.state());
    assert_eq!(a.rng(), b.rng());
}

/// Pets (phase 5): received, worn by workers, an explorer and a couple, then released.
#[test]
fn pets_are_deterministic() {
    let mut commands = vec![(Ms::from_seconds(1), build("test:generator", 4, 0))];
    let def = id("test:bot");
    commands.push((Ms::from_seconds(1), Command::TestGiveRobot { def }));
    // Items of a new game take the identifiers that follow the residents.
    commands.extend((0..4).map(|n| {
        let def = id("test:hound");
        (Ms::from_seconds(2 + n), Command::TestGiveItem { def })
    }));
    for (resident, item) in [(3, 11), (4, 12), (5, 13)] {
        let command = Command::EquipItem {
            resident: ResidentId(resident),
            item: ItemId(item),
        };
        commands.push((Ms::from_seconds(10), command));
    }
    let robot = openshelter_core::ids::RobotId(10);
    let floor = Some(0);
    commands.push((Ms::from_seconds(11), Command::PlaceRobot { robot, floor }));
    commands.push((
        Ms::from_seconds(12),
        Command::StartExploration {
            resident: ResidentId(5),
            medkits: 0,
            antirads: 0,
        },
    ));
    let a = run_on("test_minimal", 42, &commands, Ms::from_millis(16));
    let b = run_on("test_minimal", 42, &commands, Ms::from_millis(100));
    let worn = |sim: &Simulation, resident| {
        let resident = sim.state().resident(ResidentId(resident));
        resident.and_then(|person| person.equipped(EquipSlot::Pet))
    };
    assert_eq!(worn(&a, 5), Some(ItemId(13)));
    assert_eq!(a.state().robots().count(), 1);
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.state(), b.state());
    assert_eq!(a.rng(), b.rng());
}

/// Crates (phase 5) received and opened, kennels included.
#[test]
fn crates_are_deterministic() {
    let supply = || id("test:box");
    let commands: Vec<TimedCommand> = (1..8)
        .flat_map(|second| {
            let at = Ms::from_seconds(second);
            let give = Command::TestGiveCrate { supply: supply() };
            [(at, give), (at, Command::OpenCrate { supply: supply() })]
        })
        .collect();
    let a = run_on("test_minimal", 42, &commands, Ms::from_millis(16));
    let b = run_on("test_minimal", 42, &commands, Ms::from_millis(100));
    assert_eq!(a.state().crate_count(&supply()), 0);
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.state(), b.state());
    assert_eq!(a.rng(), b.rng());
}

#[test]
fn survival_objectives_visitors_and_seasons_are_deterministic() {
    // The `base` pack in survival mode during the winter season, the visitor chased in
    // every room each minute and the objectives claimed, then a day away.
    let run = || {
        let packs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs");
        let registry = load_packs(std::path::Path::new(packs)).unwrap().registry;
        let options = NewGameOptions {
            mode: Some(id("base:survival")),
            name: None,
        };
        let mut sim = Simulation::new_game(Arc::new(registry), 42, options).unwrap();
        sim.apply(Command::SetCalendarDate {
            date: CalendarDate {
                year: 2027,
                month: 12,
                day: 20,
            },
        })
        .unwrap();
        for _ in 0..60 {
            sim.advance(Ms::from_seconds(60));
            for room in 1..3 {
                let _ = sim.apply(Command::CatchVisitor { room: RoomId(room) });
            }
            for slot in 0..3 {
                let _ = sim.apply(Command::ClaimObjective { slot });
            }
        }
        let report = sim.catch_up(Ms::from_seconds(86_400));
        (sim, report)
    };
    let (a, report_a) = run();
    let (b, report_b) = run();
    assert!(a.state().mode().is_some());
    assert_ne!(a.state().active_seasons().len(), 0);
    assert_ne!(a.state().objectives(), []);
    assert_eq!(report_a, report_b);
    assert_eq!(a.state().hash(), b.state().hash());
    assert_eq!(a.rng(), b.rng());
}
