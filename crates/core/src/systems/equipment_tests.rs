//! Tests of the equipment (GAME_RULES § 10.3): commands, aptitudes, combat, departures.

use crate::Command;
use crate::data::defs::AptitudeBounds;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ItemId, ResidentId, RoomId};
use crate::model::{EquipSlot, RoomState, Stage};
use crate::queries;
use crate::simulation::Simulation;
use crate::test_support::{fixture_registry, fixture_sim, id, units};
use crate::units::{Milli, Ms};

const BOB: ResidentId = ResidentId(3);
const ADA: ResidentId = ResidentId(4);

fn sim() -> Simulation {
    fixture_sim("test_equipment")
}

/// Gives an item of type `test:<thing>` and returns it.
fn give(sim: &mut Simulation, thing: &str) -> ItemId {
    let def = id(&format!("test:{thing}"));
    sim.apply(Command::TestGiveItem { def }).unwrap();
    match sim.drain_events().last() {
        Some(SimEvent::ItemReceived { item, .. }) => *item,
        other => panic!("{other:?}"),
    }
}

fn equip(sim: &mut Simulation, resident: ResidentId, item: ItemId) -> Result<(), CommandError> {
    sim.apply(Command::EquipItem { resident, item })
}

fn stored(sim: &Simulation) -> Vec<ItemId> {
    queries::inventory(sim.state())
        .iter()
        .map(|item| item.id())
        .collect()
}

fn set_aptitude(sim: &mut Simulation, resident: ResidentId, aptitude: &str, value: u32) {
    let person = sim.state_mut().residents.get_mut(&resident).unwrap();
    person.aptitudes.insert(id(aptitude), value);
}

fn aptitude(sim: &Simulation, resident: ResidentId, aptitude: &str) -> u32 {
    queries::effective_aptitude(sim.state(), sim.registry(), resident, &id(aptitude)).unwrap()
}

#[test]
fn equipping_swaps_and_unequipping_gives_back() {
    let mut sim = sim();
    let first = give(&mut sim, "blade");
    let second = give(&mut sim, "blade");
    equip(&mut sim, BOB, first).unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::ItemEquipped {
            resident: BOB,
            item: first,
            replaced: None
        }]
    );
    assert_eq!(stored(&sim), [second]);
    equip(&mut sim, BOB, second).unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::ItemEquipped {
            resident: BOB,
            item: second,
            replaced: Some(first)
        }]
    );
    assert_eq!(stored(&sim), [first]);
    let person = sim.state().resident(BOB).unwrap();
    assert_eq!(person.equipped(EquipSlot::Weapon), Some(second));
    assert_eq!(person.equipped(EquipSlot::Outfit), None);
    let slot = EquipSlot::Weapon;
    sim.apply(Command::UnequipItem {
        resident: BOB,
        slot,
    })
    .unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::ItemUnequipped {
            resident: BOB,
            item: second
        }]
    );
    assert_eq!(stored(&sim), [first, second]);
}

#[test]
fn an_equipped_item_leaves_its_place_and_returns_above_the_capacity() {
    let mut sim = sim();
    let blade = give(&mut sim, "blade");
    equip(&mut sim, BOB, blade).unwrap();
    for _ in 0..4 {
        give(&mut sim, "wire");
    }
    sim.apply(Command::UnequipItem {
        resident: BOB,
        slot: EquipSlot::Weapon,
    })
    .unwrap();
    assert_eq!(stored(&sim).len(), 5);
}

#[test]
fn equipping_is_refused_in_the_order_of_the_table() {
    let mut sim = sim();
    let wire = give(&mut sim, "wire");
    let blade = give(&mut sim, "blade");
    let nobody = ResidentId(99);
    let nothing = ItemId(999);
    assert_eq!(
        equip(&mut sim, nobody, nothing),
        Err(CommandError::UnknownResident { resident: nobody })
    );
    assert_eq!(
        equip(&mut sim, BOB, nothing),
        Err(CommandError::UnknownItem { item: nothing })
    );
    sim.state_mut().residents.get_mut(&ADA).unwrap().stage = Stage::Child {
        grows_at: Ms::from_seconds(100),
    };
    assert_eq!(
        equip(&mut sim, ADA, wire),
        Err(CommandError::ResidentIsChild { resident: ADA })
    );
    assert_eq!(
        equip(&mut sim, BOB, wire),
        Err(CommandError::NotEquippable { item: wire })
    );
    equip(&mut sim, BOB, blade).unwrap();
    for resident in [BOB, ResidentId(5)] {
        let refused = equip(&mut sim, resident, blade);
        assert_eq!(refused, Err(CommandError::ItemInUse { item: blade }));
    }
    let unequip =
        |sim: &mut Simulation, resident, slot| sim.apply(Command::UnequipItem { resident, slot });
    assert_eq!(
        unequip(&mut sim, nobody, EquipSlot::Weapon),
        Err(CommandError::UnknownResident { resident: nobody })
    );
    let slot = EquipSlot::Outfit;
    assert_eq!(
        unequip(&mut sim, BOB, slot),
        Err(CommandError::SlotEmpty {
            resident: BOB,
            slot
        })
    );
}

#[test]
fn an_outfit_raises_the_effective_aptitude_and_the_bonus_is_capped() {
    let mut sim = sim();
    set_aptitude(&mut sim, BOB, "test:vigor", 9);
    let coverall = give(&mut sim, "coverall");
    equip(&mut sim, BOB, coverall).unwrap();
    // Base 9 plus 3: the equipment bonus is not bounded by base_max.
    assert_eq!(aptitude(&sim, BOB, "test:vigor"), 12);
    // Two bonuses of 3 and 4 on one aptitude give 5 (bonus_max), not 7.
    let bounds = AptitudeBounds {
        base_min: 1,
        base_max: 10,
        bonus_max: 5,
    };
    let mut person = sim.state().resident(BOB).unwrap().clone();
    person.gear.add_bonus(&id("test:vigor"), 4);
    assert_eq!(person.effective_aptitude(&id("test:vigor"), &bounds), 14);
    sim.apply(Command::UnequipItem {
        resident: BOB,
        slot: EquipSlot::Outfit,
    })
    .unwrap();
    assert_eq!(aptitude(&sim, BOB, "test:vigor"), 9);
}

#[test]
fn an_outfit_shortens_the_cycle_at_once() {
    let mut sim = sim();
    sim.apply(Command::BuildRoom {
        def: id("test:generator"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    set_aptitude(&mut sim, BOB, "test:vigor", 2);
    sim.apply(Command::AssignResident {
        resident: BOB,
        room: Some(RoomId(9)),
    })
    .unwrap();
    sim.state_mut().residents.get_mut(&BOB).unwrap().morale = 100;
    sim.advance(Ms::from_millis(100));
    let cycle = |sim: &Simulation| match sim.state().room(RoomId(9)).unwrap().state() {
        RoomState::Producing { cycle, .. } => cycle,
        other => panic!("{other:?}"),
    };
    // 30 000 × 100 / (100 + 2 × 10 × 1.0) = 25 000 ms.
    assert_eq!(cycle(&sim), Ms::from_seconds(25));
    let coverall = give(&mut sim, "coverall");
    equip(&mut sim, BOB, coverall).unwrap();
    sim.advance(Ms::from_millis(100));
    // 30 000 × 100 / (100 + 5 × 10) = 20 000 ms.
    assert_eq!(cycle(&sim), Ms::from_seconds(20));
}

#[test]
fn a_level_gained_counts_the_bonus_of_the_outfit() {
    let mut sim = sim();
    set_aptitude(&mut sim, BOB, "test:stamina", 4);
    let coverall = give(&mut sim, "coverall");
    equip(&mut sim, BOB, coverall).unwrap();
    let person = sim.state_mut().residents.get_mut(&BOB).unwrap();
    person.gear.add_bonus(&id("test:stamina"), 2);
    let registry = fixture_registry("test_equipment");
    let mut events = Vec::new();
    crate::systems::progression::grant_xp(sim.state_mut(), &registry, &mut events, BOB, 100);
    // health_per_level: 2 + (4 + 2) × 0.5 = 5.
    assert_eq!(sim.state().resident(BOB).unwrap().health_gained(), units(5));
}

#[test]
fn equipment_returns_on_eviction_and_follows_the_fallen() {
    let mut sim = sim();
    let blade = give(&mut sim, "blade");
    let coverall = give(&mut sim, "coverall");
    equip(&mut sim, BOB, blade).unwrap();
    equip(&mut sim, ADA, coverall).unwrap();
    sim.apply(Command::EvictResident { resident: BOB }).unwrap();
    assert_eq!(stored(&sim), [blade]);
    // A fallen resident keeps its equipment, and has it again once revived.
    sim.state_mut().fall(ADA);
    assert_eq!(stored(&sim), [blade]);
    assert_eq!(
        sim.apply(Command::ScrapItem { item: coverall }),
        Err(CommandError::ItemInUse { item: coverall })
    );
    sim.apply(Command::ReviveResident { resident: ADA })
        .unwrap();
    let person = sim.state().resident(ADA).unwrap();
    assert_eq!(person.equipped(EquipSlot::Outfit), Some(coverall));
    assert_eq!(aptitude(&sim, ADA, "test:vigor"), {
        let base = person.base_aptitude(&id("test:vigor"));
        base + 3
    });
    sim.state_mut().fall(ADA);
    sim.apply(Command::DismissFallen { resident: ADA }).unwrap();
    assert_eq!(stored(&sim), [blade, coverall]);
}

#[test]
fn a_loaded_game_counts_the_equipment() {
    let mut sim = sim();
    let coverall = give(&mut sim, "coverall");
    equip(&mut sim, BOB, coverall).unwrap();
    let registry = fixture_registry("test_equipment");
    let loaded = Simulation::from_save(registry, sim.to_save()).unwrap();
    assert_eq!(loaded.state(), sim.state());
    assert_eq!(
        aptitude(&loaded, BOB, "test:vigor"),
        aptitude(&sim, BOB, "test:vigor")
    );
}

#[test]
fn a_weapon_adds_its_mean_damage_to_the_fight() {
    let mut sim = sim();
    sim.apply(Command::BuildRoom {
        def: id("test:generator"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    set_aptitude(&mut sim, BOB, "test:stamina", 3);
    sim.apply(Command::AssignResident {
        resident: BOB,
        room: Some(RoomId(9)),
    })
    .unwrap();
    let blade = give(&mut sim, "blade");
    equip(&mut sim, BOB, blade).unwrap();
    sim.apply(Command::TestStartIncident {
        room: RoomId(9),
        incident: id("test:fire"),
    })
    .unwrap();
    let before = sim.state().incident(RoomId(9)).unwrap().health();
    sim.advance(Ms::from_seconds(1));
    let after = sim.state().incident(RoomId(9)).unwrap().health();
    // 1 000 + 100 × 3 + (5 + 9) × 500 = 8 300 milli-points.
    assert_eq!(before - after, Milli::from_millis(8_300));
}
