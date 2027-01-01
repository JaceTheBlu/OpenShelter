//! One test per effect of the pets (GAME_RULES § 12.1), with values computed by hand. The
//! effects in the exploration, the quests and the family are tested next to those systems.

use crate::Command;
use crate::data::defs::PetBonus;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ItemId, ResidentId, RoomId};
use crate::model::{EquipSlot, Stage};
use crate::queries;
use crate::simulation::Simulation;
use crate::systems::{pets, production, progression, training};
use crate::test_support::{fixture_sim, id, units};
use crate::units::{Bp, Milli, Ms};

const BOB: ResidentId = ResidentId(3);
const ADA: ResidentId = ResidentId(4);
const GENERATOR: RoomId = RoomId(9);

/// Gives `resident` the effect of a pet of `bonus` worth `value` basis points.
pub(crate) fn pet(sim: &mut Simulation, resident: ResidentId, bonus: PetBonus, value: u32) {
    let person = sim.state_mut().residents.get_mut(&resident).unwrap();
    person.gear.pet = Some((bonus, Bp::from_bp(value)));
}

/// A generator (base cycle 30 s, weight 10) with Bob and Ada: vigor and stamina 3 and 5,
/// morale 50.
fn workers() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    sim.apply(Command::BuildRoom {
        def: id("test:generator"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    for (resident, value) in [(BOB, 3), (ADA, 5)] {
        let person = sim.state_mut().residents.get_mut(&resident).unwrap();
        person.aptitudes.insert(id("test:vigor"), value);
        person.aptitudes.insert(id("test:stamina"), 3);
        person.morale = 50;
        sim.apply(Command::AssignResident {
            resident,
            room: Some(GENERATOR),
        })
        .unwrap();
    }
    sim.drain_events();
    sim
}

fn cycle(sim: &Simulation) -> Ms {
    let room = sim.state().room(GENERATOR).unwrap();
    production::current_cycle(sim.state(), sim.registry(), room).unwrap()
}

#[test]
fn a_pet_is_drawn_once_equipped_and_released() {
    let give = || {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::TestGiveItem {
            def: id("test:hound"),
        })
        .unwrap();
        let item = match sim.drain_events().last() {
            Some(SimEvent::ItemReceived { item, .. }) => *item,
            other => panic!("{other:?}"),
        };
        (sim, item)
    };
    let (mut sim, hound) = give();
    let value = sim.state().item(hound).unwrap().bonus().unwrap();
    assert!((1_000..=2_000).contains(&value.as_bp()), "{value:?}");
    // The same seed draws the same value.
    assert_eq!(give().0.state().item(hound).unwrap().bonus(), Some(value));
    // Stored, it takes a place of the inventory.
    assert_eq!(queries::inventory(sim.state()).len(), 1);
    sim.apply(Command::EquipItem {
        resident: BOB,
        item: hound,
    })
    .unwrap();
    assert_eq!(queries::inventory(sim.state()).len(), 0);
    let person = sim.state().resident(BOB).unwrap();
    assert_eq!(person.gear.pet, Some((PetBonus::Damage, value)));
    assert_eq!(
        sim.apply(Command::ScrapItem { item: hound }),
        Err(CommandError::ItemInUse { item: hound })
    );
    sim.apply(Command::UnequipItem {
        resident: BOB,
        slot: EquipSlot::Pet,
    })
    .unwrap();
    assert_eq!(sim.state().resident(BOB).unwrap().gear.pet, None);
    sim.apply(Command::ScrapItem { item: hound }).unwrap();
    assert_eq!(sim.state().item(hound), None);
}

#[test]
fn a_child_has_no_pet() {
    let mut sim = fixture_sim("test_minimal");
    sim.apply(Command::TestGiveItem {
        def: id("test:hound"),
    })
    .unwrap();
    let item = sim
        .state()
        .items
        .keys()
        .copied()
        .next()
        .unwrap_or(ItemId(0));
    let person = sim.state_mut().residents.get_mut(&BOB).unwrap();
    person.stage = Stage::Child {
        grows_at: Ms::from_seconds(100),
    };
    assert_eq!(
        sim.apply(Command::EquipItem {
            resident: BOB,
            item
        }),
        Err(CommandError::ResidentIsChild { resident: BOB })
    );
}

#[test]
fn xp_gain_multiplies_the_experience() {
    let mut sim = fixture_sim("test_minimal");
    pet(&mut sim, BOB, PetBonus::XpGain, 1_500);
    let registry = sim.registry().clone();
    let mut events = Vec::new();
    // 10 × 11 500 / 10 000 = 11.5, rounded down.
    progression::grant_xp(sim.state_mut(), &registry, &mut events, BOB, 10);
    assert_eq!(sim.state().resident(BOB).unwrap().xp(), 11);
}

#[test]
fn max_health_multiplies_the_health_of_a_level() {
    let mut sim = fixture_sim("test_minimal");
    let person = sim.state_mut().residents.get_mut(&BOB).unwrap();
    person.aptitudes.insert(id("test:stamina"), 4);
    pet(&mut sim, BOB, PetBonus::MaxHealth, 2_500);
    let registry = sim.registry().clone();
    let mut events = Vec::new();
    // Level 2 at 100 experience; (2 + 0.5 × 4) × 1.25 = 5.
    progression::grant_xp(sim.state_mut(), &registry, &mut events, BOB, 100);
    let person = sim.state().resident(BOB).unwrap();
    assert_eq!((person.level(), person.health_gained), (2, units(5)));
}

#[test]
fn production_speed_divides_the_cycle_by_the_mean_of_the_room() {
    let mut sim = workers();
    // 30 000 × 100 / (100 + 8 × 10 × 0.75) = 18 750.
    assert_eq!(cycle(&sim), Ms::from_millis(18_750));
    // One pet of 10 % for two residents: 5 %; 18 750 / 1.05 = 17 857.1, rounded up.
    pet(&mut sim, BOB, PetBonus::ProductionSpeed, 1_000);
    assert_eq!(cycle(&sim), Ms::from_millis(17_858));
    // The mean is rounded down: (1 000 + 1) / 2 = 500.
    pet(&mut sim, ADA, PetBonus::ProductionSpeed, 1);
    assert_eq!(cycle(&sim), Ms::from_millis(17_858));
    // Never under one second.
    pet(&mut sim, BOB, PetBonus::ProductionSpeed, 1_000_000);
    assert_eq!(cycle(&sim), Ms::from_millis(1_000));
}

#[test]
fn crafting_speed_divides_the_craft_by_the_mean_of_the_room() {
    let mut sim = workers();
    let duration = |sim: &Simulation| {
        let room = sim.state().room(GENERATOR).unwrap();
        let base = Ms::from_seconds(30);
        production::crew_duration(sim.state(), sim.registry(), room, base, 10).unwrap()
    };
    assert_eq!(duration(&sim), Ms::from_millis(18_750));
    pet(&mut sim, BOB, PetBonus::ProductionSpeed, 1_000);
    assert_eq!(duration(&sim), Ms::from_millis(18_750));
    pet(&mut sim, BOB, PetBonus::CraftingSpeed, 1_000);
    assert_eq!(duration(&sim), Ms::from_millis(17_858));
}

#[test]
fn training_speed_divides_the_time_of_a_point() {
    let mut sim = workers();
    let duration = |sim: &Simulation| {
        let person = sim.state().resident(BOB).unwrap();
        training::lesson_duration(Ms::from_seconds(600), 2, person)
    };
    // 600 000 × 2 × 10 000 / 7 500 = 1 600 000.
    assert_eq!(duration(&sim), Ms::from_millis(1_600_000));
    // / 1.25 = 1 280 000.
    pet(&mut sim, BOB, PetBonus::TrainingSpeed, 2_500);
    assert_eq!(duration(&sim), Ms::from_millis(1_280_000));
}

#[test]
fn damage_and_resistance_change_the_fight_against_an_incident() {
    let mut sim = workers();
    pet(&mut sim, BOB, PetBonus::Damage, 1_000);
    pet(&mut sim, ADA, PetBonus::DamageResist, 2_500);
    sim.apply(Command::TestStartIncident {
        room: GENERATOR,
        incident: id("test:fire"),
    })
    .unwrap();
    sim.advance(Ms::from_seconds(1));
    // 1 + 3 × 0.1 = 1.3 each; Bob: 1.43. 60 000 − 2 730 = 57 270.
    let incident = sim.state().incident(GENERATOR).unwrap();
    assert_eq!(incident.health(), Milli::from_millis(57_270));
    // The fire deals 2: Ada takes 2 000 / 1.25 = 1 600.
    let health = |resident| sim.state().resident(resident).unwrap().health();
    assert_eq!(health(BOB), units(98));
    assert_eq!(health(ADA), Milli::from_millis(98_400));
}

#[test]
fn radiation_resist_divides_the_radiation_of_thirst() {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    sim.state_mut().stocks.insert(id("test:water"), Milli::ZERO);
    pet(&mut sim, BOB, PetBonus::RadiationResist, 2_500);
    sim.advance(Ms::from_seconds(3_600));
    // 5 per hour; with the pet 5 / 1.25 = 4.
    let radiation = |resident| sim.state().resident(resident).unwrap().radiation();
    assert_eq!(radiation(ADA), units(5));
    assert_eq!(radiation(BOB), units(4));
}

#[test]
fn values_are_multiplied_and_divided_with_their_rounding() {
    assert_eq!(pets::multiplied_count(22, 5_000), 33);
    assert_eq!(
        pets::multiplied(Milli::from_millis(999), 1),
        Milli::from_millis(999)
    );
    assert_eq!(
        pets::divided(Milli::from_millis(571), 2_500),
        Milli::from_millis(456)
    );
    assert_eq!(
        pets::shortened(Ms::from_millis(30_000), 500),
        Ms::from_millis(28_572)
    );
    assert_eq!(pets::mean(1_000, 2), 500);
}
