//! Tests of the workshops (GAME_RULES § 10.5 and the table of § 10.9).

use crate::Command;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ItemId, ResidentId, RoomId};
use crate::model::{ItemSource, Room};
use crate::queries;
use crate::simulation::Simulation;
use crate::test_support::{fixture_registry, fixture_sim, id, units};
use crate::units::Ms;

/// The workshop built by [`sim`].
const SHOP: RoomId = RoomId(9);

fn apply(sim: &mut Simulation, command: Command) {
    sim.apply(command).unwrap();
}

fn adjust(sim: &mut Simulation, resource: &str, amount: i64) {
    let resource = id(&format!("test:{resource}"));
    apply(
        sim,
        Command::TestAdjustStock {
            resource,
            amount: units(amount),
        },
    );
}

fn give(sim: &mut Simulation, thing: &str) {
    let def = id(&format!("test:{thing}"));
    apply(sim, Command::TestGiveItem { def });
}

fn build(sim: &mut Simulation, def: &str, column: u8) {
    let def = id(def);
    apply(
        sim,
        Command::BuildRoom {
            def,
            floor: 0,
            column,
        },
    );
}

fn assign(sim: &mut Simulation, resident: u32, room: Option<RoomId>) {
    let resident = ResidentId(resident);
    apply(sim, Command::AssignResident { resident, room });
}

/// A workshop with residents 3 and 4 (dexterity 4, morale 75), 100 of scrap and one wire.
fn sim() -> Simulation {
    let mut sim = fixture_sim("test_equipment");
    build(&mut sim, "test:workshop", 4);
    for resident in [3, 4] {
        assign(&mut sim, resident, Some(SHOP));
        let person = sim
            .state_mut()
            .residents
            .get_mut(&ResidentId(resident))
            .unwrap();
        person.aptitudes.insert(id("test:dexterity"), 4);
        person.morale = 75;
    }
    adjust(&mut sim, "scrap", 100);
    give(&mut sim, "wire");
    sim.drain_events();
    sim
}

fn start(sim: &mut Simulation, recipe: &str) -> Result<(), CommandError> {
    let recipe = id(&format!("test:{recipe}"));
    sim.apply(Command::StartCraft { room: SHOP, recipe })
}

fn craft(sim: &Simulation) -> (Ms, Ms) {
    let craft = sim.state().craft(SHOP).unwrap();
    (craft.elapsed(), craft.cycle())
}

/// Advances until the craft of the workshop is ready.
fn finish(sim: &mut Simulation) {
    for _ in 0..3_600 {
        sim.advance(Ms::from_seconds(1));
        if sim.state().craft(SHOP).unwrap().is_ready() {
            return;
        }
    }
    panic!("the craft never ended");
}

fn collect(sim: &mut Simulation) -> Result<(), CommandError> {
    sim.apply(Command::Collect { room: SHOP })
}

#[test]
fn a_craft_pays_at_once_and_lasts_by_the_formula() {
    let mut sim = sim();
    let cells = sim.state().stock(&id("test:cells"));
    start(&mut sim, "coverall").unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::CraftStarted {
            room: SHOP,
            recipe: id("test:coverall")
        }]
    );
    assert_eq!(sim.state().stock(&id("test:cells")), cells - units(50));
    assert_eq!(sim.state().stock(&id("test:scrap")), units(95));
    assert_eq!(queries::inventory(sim.state()).len(), 0);
    assert_eq!(craft(&sim), (Ms::ZERO, Ms::ZERO));
    sim.advance(Ms::from_millis(100));
    // 600 000 × 100 / (100 + 8 × 10 × 0.875) = 352 941.2, rounded up to 352 942 ms.
    assert_eq!(
        craft(&sim),
        (Ms::from_millis(100), Ms::from_millis(352_942))
    );
}

#[test]
fn a_craft_is_kept_in_proportion_and_paused_without_residents() {
    let mut sim = sim();
    start(&mut sim, "coverall").unwrap();
    sim.advance(Ms::from_seconds(10));
    let (elapsed, cycle) = craft(&sim);
    assert_eq!(elapsed, Ms::from_seconds(10));
    assign(&mut sim, 4, None);
    let morale = sim.state_mut().residents.get_mut(&ResidentId(3)).unwrap();
    morale.morale = 75;
    sim.advance(Ms::from_millis(100));
    // 600 000 × 100 / (100 + 4 × 10 × 0.875) = 444 444.4, rounded up to 444 445 ms.
    let scaled = elapsed.as_millis() * 444_445 / cycle.as_millis();
    assert_eq!(
        craft(&sim),
        (Ms::from_millis(scaled + 100), Ms::from_millis(444_445))
    );
    assign(&mut sim, 3, None);
    let before = craft(&sim);
    sim.advance(Ms::from_seconds(5));
    assert_eq!(craft(&sim), before);
}

#[test]
fn a_blackout_or_a_fire_pauses_the_craft() {
    let mut sim = sim();
    start(&mut sim, "coverall").unwrap();
    sim.advance(Ms::from_seconds(1));
    apply(
        &mut sim,
        Command::TestStartIncident {
            room: SHOP,
            incident: id("test:fire"),
        },
    );
    let before = craft(&sim);
    sim.advance(Ms::from_millis(500));
    assert_eq!(craft(&sim), before);
    sim.state_mut().incidents.clear();
    adjust(&mut sim, "power", -1_000);
    sim.advance(Ms::from_seconds(30));
    assert!(!sim.state().room(SHOP).unwrap().is_powered());
    let before = craft(&sim);
    sim.advance(Ms::from_seconds(5));
    assert_eq!(craft(&sim), before);
}

#[test]
fn a_ready_craft_is_collected_once() {
    let mut sim = sim();
    start(&mut sim, "coverall").unwrap();
    assert_eq!(
        collect(&mut sim),
        Err(CommandError::NotReady { room: SHOP })
    );
    sim.drain_events();
    finish(&mut sim);
    assert!(
        sim.drain_events()
            .contains(&SimEvent::CraftReady { room: SHOP })
    );
    let xp = sim.state().resident(ResidentId(3)).unwrap().xp();
    let item = ItemId(sim.state().next_id);
    collect(&mut sim).unwrap();
    assert_eq!(
        sim.drain_events(),
        [
            SimEvent::CraftCollected {
                room: SHOP,
                recipe: id("test:coverall"),
                item: Some(item)
            },
            SimEvent::ItemReceived {
                item,
                def: id("test:coverall"),
                source: ItemSource::Craft
            }
        ]
    );
    // xp_per_craft 40 for each resident present.
    assert_eq!(sim.state().resident(ResidentId(3)).unwrap().xp(), xp + 40);
    assert_eq!(sim.state().craft(SHOP), None);
    assert_eq!(
        collect(&mut sim),
        Err(CommandError::NotReady { room: SHOP })
    );
}

#[test]
fn a_full_inventory_refuses_an_item_but_not_a_theme() {
    let mut sim = sim();
    start(&mut sim, "coverall").unwrap();
    finish(&mut sim);
    for _ in 0..4 {
        give(&mut sim, "gear");
    }
    assert_eq!(collect(&mut sim), Err(CommandError::InventoryFull));
    sim.apply(Command::CancelCraft { room: SHOP }).unwrap();
    start(&mut sim, "calm").unwrap();
    finish(&mut sim);
    sim.drain_events();
    collect(&mut sim).unwrap();
    assert_eq!(
        sim.drain_events().first(),
        Some(&SimEvent::CraftCollected {
            room: SHOP,
            recipe: id("test:calm"),
            item: None
        })
    );
    assert!(sim.state().owns_theme(&id("test:calm")));
}

#[test]
fn cancelling_gives_everything_back() {
    let mut sim = sim();
    let cells = sim.state().stock(&id("test:cells"));
    start(&mut sim, "coverall").unwrap();
    for _ in 0..4 {
        give(&mut sim, "gear");
    }
    sim.drain_events();
    sim.apply(Command::CancelCraft { room: SHOP }).unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::CraftCancelled {
            room: SHOP,
            recipe: id("test:coverall")
        }]
    );
    assert_eq!(sim.state().stock(&id("test:cells")), cells);
    assert_eq!(sim.state().stock(&id("test:scrap")), units(100));
    // The wire is back above the capacity of 4.
    assert_eq!(queries::inventory(sim.state()).len(), 5);
    assert_eq!(
        sim.apply(Command::CancelCraft { room: SHOP }),
        Err(CommandError::NoCraft { room: SHOP })
    );
    let nowhere = RoomId(99);
    assert_eq!(
        sim.apply(Command::CancelCraft { room: nowhere }),
        Err(CommandError::UnknownRoom { room: nowhere })
    );
}

#[test]
fn starting_is_refused_in_the_order_of_the_table() {
    let mut sim = sim();
    let recipe = |thing: &str| id(&format!("test:{thing}"));
    let mut refused = |room: RoomId, thing: &str| {
        sim.apply(Command::StartCraft {
            room,
            recipe: recipe(thing),
        })
        .unwrap_err()
    };
    let nowhere = RoomId(99);
    assert_eq!(
        refused(nowhere, "none"),
        CommandError::UnknownRoom { room: nowhere }
    );
    let entrance = RoomId(1);
    assert_eq!(
        refused(entrance, "none"),
        CommandError::NotAWorkshop { room: entrance }
    );
    assert_eq!(
        refused(SHOP, "none"),
        CommandError::UnknownRecipe {
            recipe: recipe("none")
        }
    );
    // The blade is rare (rank 1): a workshop of level 1 makes rank 0.
    assert_eq!(
        refused(SHOP, "blade"),
        CommandError::RarityTooHigh {
            room: SHOP,
            recipe: recipe("blade")
        }
    );
    apply(&mut sim, Command::UpgradeRoom { room: SHOP });
    assert_eq!(
        start(&mut sim, "blade"),
        Err(CommandError::PlanUnknown {
            recipe: recipe("blade")
        })
    );
    apply(
        &mut sim,
        Command::TestStartIncident {
            room: SHOP,
            incident: id("test:fire"),
        },
    );
    assert_eq!(
        start(&mut sim, "coverall"),
        Err(CommandError::IncidentInProgress { room: SHOP })
    );
    sim.state_mut().incidents.clear();
    adjust(&mut sim, "scrap", -96);
    assert_eq!(
        start(&mut sim, "coverall"),
        Err(CommandError::NotEnoughResource {
            resource: id("test:scrap"),
            needed: units(5),
            available: units(4)
        })
    );
    adjust(&mut sim, "scrap", 1);
    let cells = sim.state().stock(&id("test:cells"));
    sim.state_mut().take(&id("test:cells"), cells);
    assert_eq!(
        start(&mut sim, "coverall"),
        Err(CommandError::NotEnoughCurrency {
            needed: units(50),
            available: units(0)
        })
    );
    adjust(&mut sim, "cells", 100);
    start(&mut sim, "coverall").unwrap();
    assert_eq!(
        start(&mut sim, "coverall"),
        Err(CommandError::CraftInProgress { room: SHOP })
    );
    apply(&mut sim, Command::CancelCraft { room: SHOP });
    let wire = queries::inventory(sim.state())[0].id();
    apply(&mut sim, Command::ScrapItem { item: wire });
    assert_eq!(
        start(&mut sim, "coverall"),
        Err(CommandError::MissingIngredients {
            item: recipe("wire"),
            needed: 1,
            available: 0
        })
    );
}

#[test]
fn a_workshop_refuses_a_kind_it_does_not_make() {
    let mut sim = sim();
    build(&mut sim, "test:loom", 7);
    let loom = sim.state().room_at(7, 0).unwrap().id();
    let recipe = id("test:calm");
    assert_eq!(
        sim.apply(Command::StartCraft {
            room: loom,
            recipe: recipe.clone()
        }),
        Err(CommandError::RecipeNotAllowed { room: loom, recipe })
    );
}

#[test]
fn a_workshop_with_a_craft_neither_merges_nor_goes() {
    let mut sim = sim();
    start(&mut sim, "coverall").unwrap();
    assert_eq!(
        sim.apply(Command::DestroyRoom { room: SHOP }),
        Err(CommandError::CraftInProgress { room: SHOP })
    );
    build(&mut sim, "test:workshop", 7);
    let modules: Vec<u8> = sim
        .state()
        .rooms()
        .filter(|room| room.def() == &id("test:workshop"))
        .map(Room::modules)
        .collect();
    assert_eq!(modules, [1, 1]);
    assert_eq!(
        sim.apply(Command::Rush { room: SHOP }),
        Err(CommandError::NotRushable { room: SHOP })
    );
    // It can be upgraded: the craft goes on.
    apply(&mut sim, Command::UpgradeRoom { room: SHOP });
    assert!(sim.state().craft(SHOP).is_some());
}

#[test]
fn crafts_advance_offline_and_wait_for_the_collection() {
    let mut sim = sim();
    start(&mut sim, "coverall").unwrap();
    let report = sim.catch_up(Ms::from_seconds(3_600));
    assert_eq!(report.crafts_ready, [SHOP]);
    assert!(sim.state().craft(SHOP).unwrap().is_ready());
}

#[test]
fn the_queries_give_the_recipes_and_the_craft() {
    let mut sim = sim();
    let options: Vec<_> = queries::craft_options(sim.state(), sim.registry(), SHOP)
        .into_iter()
        .map(|option| (option.recipe.to_string(), option.refusal.map(|e| e.code())))
        .collect();
    assert_eq!(
        options,
        [
            ("test:blade".to_owned(), Some("rarity_too_high")),
            ("test:calm".to_owned(), None),
            ("test:coverall".to_owned(), None),
        ]
    );
    assert_eq!(
        queries::craft_options(sim.state(), sim.registry(), RoomId(1)),
        []
    );
    assert_eq!(queries::craft_status(sim.state(), SHOP), None);
    start(&mut sim, "coverall").unwrap();
    sim.advance(Ms::from_millis(100));
    let status = queries::craft_status(sim.state(), SHOP).unwrap();
    assert_eq!(status.recipe, id("test:coverall"));
    assert_eq!(
        (status.elapsed, status.cycle, status.ready),
        (Ms::from_millis(100), Ms::from_millis(352_942), false)
    );
}

#[test]
fn a_loaded_game_keeps_its_craft() {
    let mut sim = sim();
    start(&mut sim, "coverall").unwrap();
    sim.advance(Ms::from_seconds(5));
    let registry = fixture_registry("test_equipment");
    let loaded = Simulation::from_save(registry, sim.to_save()).unwrap();
    assert_eq!(loaded.state(), sim.state());
}

fn grant(sim: &mut Simulation, recipe: &str) -> Vec<SimEvent> {
    let recipe = id(&format!("test:{recipe}"));
    sim.drain_events();
    apply(sim, Command::TestGrantPlan { recipe });
    sim.drain_events()
}

#[test]
fn a_recipe_with_a_plan_starts_once_the_plan_is_known() {
    let mut sim = sim();
    apply(&mut sim, Command::UpgradeRoom { room: SHOP });
    give(&mut sim, "wire");
    give(&mut sim, "gear");
    adjust(&mut sim, "cells", 1_000);
    let recipe = id("test:blade");
    assert_eq!(
        start(&mut sim, "blade"),
        Err(CommandError::PlanUnknown {
            recipe: recipe.clone()
        })
    );
    assert_eq!(
        grant(&mut sim, "blade"),
        [SimEvent::PlanLearned {
            recipe: recipe.clone()
        }]
    );
    assert_eq!(sim.state().known_plans().collect::<Vec<_>>(), [&recipe]);
    start(&mut sim, "blade").unwrap();
}

#[test]
fn a_plan_already_known_becomes_scrap() {
    let mut sim = sim();
    grant(&mut sim, "blade");
    // plan_duplicate_scrap 15.
    assert_eq!(
        grant(&mut sim, "blade"),
        [SimEvent::PlanDuplicated {
            recipe: id("test:blade"),
            scrap: units(15)
        }]
    );
    // A recipe without plan is always known; the stock is capped at 200.
    adjust(&mut sim, "scrap", 70);
    assert_eq!(
        grant(&mut sim, "coverall"),
        [SimEvent::PlanDuplicated {
            recipe: id("test:coverall"),
            scrap: units(15)
        }]
    );
    assert_eq!(sim.state().stock(&id("test:scrap")), units(200));
    let recipe = id("test:nothing");
    assert_eq!(
        sim.apply(Command::TestGrantPlan {
            recipe: recipe.clone()
        }),
        Err(CommandError::UnknownRecipe { recipe })
    );
}
