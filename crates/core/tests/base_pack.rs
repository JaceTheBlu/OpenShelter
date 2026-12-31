//! The phase 2 values of the `base` pack, as written in `docs/GAME_RULES.md` § 9.12.

use std::path::Path;
use std::sync::Arc;

use openshelter_core::data::defs::{RoomCategory, RoomDef};
use openshelter_core::data::{Registry, load_packs};
use openshelter_core::save;
use openshelter_core::test_support::{id, units};
use openshelter_core::units::{Bp, Milli, Ms};
use openshelter_core::{Command, Simulation};

fn registry() -> Arc<Registry> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let loaded = load_packs(&root).unwrap_or_else(|errors| panic!("{errors:#?}"));
    assert!(loaded.warnings.is_empty(), "{:#?}", loaded.warnings);
    Arc::new(loaded.registry)
}

fn room<'a>(registry: &'a Registry, name: &str) -> &'a RoomDef {
    registry.room(&id(&format!("base:{name}"))).unwrap()
}

/// Build cost, cost per existing module, upgrade costs, power per level, unlock.
fn check_costs(def: &RoomDef, build: [i64; 2], upgrade: [i64; 2], power: [i64; 3], unlock: u32) {
    assert_eq!(def.build_cost_base, units(build[0]), "{:?}", def.id);
    assert_eq!(def.build_cost_step, units(build[1]), "{:?}", def.id);
    for (level, cost) in [(2, upgrade[0]), (3, upgrade[1])] {
        assert_eq!(
            def.upgrade_cost.get(level),
            Some(&units(cost)),
            "{:?}",
            def.id
        );
    }
    for (level, value) in (1..).zip(power) {
        assert_eq!(
            def.power_per_hour.get(level),
            Some(&units(value)),
            "{:?}",
            def.id
        );
    }
    assert_eq!(def.unlock_population, unlock, "{:?}", def.id);
    assert_eq!(def.residents_per_module, 2, "{:?}", def.id);
    assert!(def.mergeable, "{:?}", def.id);
}

#[test]
fn the_rules_of_phase_two() {
    let registry = registry();
    let rules = registry.rules();
    let progression = rules.progression.as_ref().unwrap();
    assert_eq!(progression.max_level, 50);
    assert_eq!(progression.health_aptitude, id("base:stamina"));
    assert_eq!(progression.health_per_level_base, units(2));
    assert_eq!(
        progression.health_per_level_per_aptitude,
        Milli::from_millis(500)
    );
    // 100 + 60 × (n − 2) + 6 × (n − 2)², summed: seuil(2) = 100, seuil(3) = 100 + 166.
    assert_eq!(progression.threshold(2), Some(100));
    assert_eq!(progression.threshold(3), Some(266));
    let family = rules.family.as_ref().unwrap();
    assert_eq!(family.courtship_aptitude, id("base:charm"));
    assert_eq!(family.courtship_base, Bp::from_bp(20));
    assert_eq!(family.courtship_per_aptitude, Bp::from_bp(6));
    assert_eq!(family.couple_bond, Ms::from_seconds(21_600));
    assert_eq!(family.pregnancy, Ms::from_seconds(9_000));
    assert_eq!(family.childhood, Ms::from_seconds(7_200));
    let recruitment = rules.recruitment.as_ref().unwrap();
    assert_eq!(recruitment.wanderer_check_interval, Ms::from_seconds(2_400));
    assert_eq!(recruitment.wanderer_chance, Bp::from_bp(2_000));
    assert_eq!(recruitment.radio_morale_cap, 10);
    let weights = |map: &std::collections::BTreeMap<_, u32>| {
        ["common", "rare", "legendary"].map(|r| map[&id(&format!("base:{r}"))])
    };
    assert_eq!(weights(&recruitment.radio_rarity), [88, 11, 1]);
    assert_eq!(weights(&recruitment.wanderer_rarity), [93, 6, 1]);
    let healing = rules.healing.as_ref().unwrap();
    assert_eq!(healing.medkit_resource, id("base:medkit"));
    assert_eq!(healing.antirad_resource, id("base:antirad"));
    assert_eq!(healing.medkit_heal, Bp::from_bp(4_000));
    assert_eq!(healing.antirad_remove, Bp::from_bp(3_500));
    let revive = rules.revive.as_ref().unwrap();
    assert_eq!(revive.cost_base, units(150));
    assert_eq!(revive.cost_per_level, units(30));
    for (name, rank, min, max, child) in [
        ("common", 0, 1, 3, [95, 5, 0]),
        ("rare", 1, 3, 6, [70, 27, 3]),
        ("legendary", 2, 5, 9, [50, 38, 12]),
    ] {
        let rarity = registry.rarity(&id(&format!("base:{name}"))).unwrap();
        assert_eq!(rarity.rank, rank);
        assert_eq!((rarity.aptitude_min, rarity.aptitude_max), (min, max));
        assert_eq!(weights(&rarity.child_weights), child);
    }
    assert_eq!(
        registry.default_rarity().map(|r| &r.id),
        Some(&id("base:common"))
    );
}

#[test]
fn the_rooms_of_phase_two() {
    let registry = registry();
    for (name, aptitude, unlock) in [
        ("weight_room", "vigor", 18),
        ("lookout", "acuity", 20),
        ("cardio_room", "stamina", 22),
        ("library", "knowledge", 24),
        ("games_room", "dexterity", 26),
        ("lounge", "charm", 28),
        ("card_room", "fortune", 30),
    ] {
        let def = room(&registry, name);
        assert_eq!(def.category, RoomCategory::Training);
        assert_eq!(def.aptitude, Some(id(&format!("base:{aptitude}"))));
        check_costs(def, [400, 75], [800, 2_400], [3, 4, 5], unlock);
        let time = &def.training.as_ref().unwrap().time_per_point;
        for (level, seconds) in [(1, 600), (2, 520), (3, 450)] {
            assert_eq!(time.get(level), Some(&Ms::from_seconds(seconds)));
        }
    }
    for (name, resource, unlock) in [("infirmary", "medkit", 14), ("laboratory", "antirad", 16)] {
        let def = room(&registry, name);
        check_costs(def, [300, 50], [600, 1_800], [4, 5, 6], unlock);
        assert_eq!(def.aptitude, Some(id("base:knowledge")));
        let production = def.production.as_ref().unwrap();
        assert_eq!(production.resource, id(&format!("base:{resource}")));
        assert_eq!(production.aptitude_weight, 10);
        for (level, cycle, bonus, storage) in [(1, 180, 8, 5), (2, 160, 12, 8), (3, 140, 18, 10)] {
            assert_eq!(production.output.get(level), Some(&units(1)));
            assert_eq!(
                production.base_cycle.get(level),
                Some(&Ms::from_seconds(cycle))
            );
            assert_eq!(production.bonus_cells.get(level), Some(&units(bonus)));
            let added = def.storage_bonus.as_ref().unwrap().amount.get(level);
            assert_eq!(added, Some(&units(storage)));
        }
    }
    let radio = room(&registry, "radio");
    assert_eq!(radio.category, RoomCategory::Special);
    check_costs(radio, [400, 75], [800, 2_400], [4, 5, 6], 20);
    let recruitment = radio.recruitment.as_ref().unwrap();
    assert_eq!(recruitment.aptitude_weight, 10);
    for (level, cycle, morale) in [(1, 600, 2), (2, 540, 3), (3, 480, 4)] {
        assert_eq!(
            recruitment.base_cycle.get(level),
            Some(&Ms::from_seconds(cycle))
        );
        assert_eq!(recruitment.morale_bonus.get(level), Some(&morale));
    }
    for (name, resource, unlock, power, output, cycle) in [
        (
            "power_station",
            "power",
            40,
            [0, 0, 0],
            [24, 30, 36],
            [40, 38, 36],
        ),
        (
            "purifier",
            "water",
            45,
            [5, 6, 7],
            [22, 28, 34],
            [42, 40, 38],
        ),
        (
            "greenhouse",
            "food",
            50,
            [5, 6, 7],
            [22, 28, 34],
            [42, 40, 38],
        ),
    ] {
        let def = room(&registry, name);
        check_costs(def, [1_200, 150], [2_400, 7_200], power, unlock);
        let production = def.production.as_ref().unwrap();
        assert_eq!(production.resource, id(&format!("base:{resource}")));
        for (index, level) in (1..=3).enumerate() {
            assert_eq!(production.output.get(level), Some(&units(output[index])));
            let time = Ms::from_seconds(cycle[index]);
            assert_eq!(production.base_cycle.get(level), Some(&time));
            let bonus = units([15, 22, 30][index]);
            assert_eq!(production.bonus_cells.get(level), Some(&bonus));
        }
    }
}

/// Save of a new game whose highest population reached is `population`.
fn game_with_population(population: u32) -> Simulation {
    let sim = Simulation::new_game(registry(), 1).unwrap();
    let text = save::to_json(&sim.to_save()).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["state"]["max_population_reached"] = population.into();
    value["state"]["announced_population"] = population.into();
    let save = save::from_json(&value.to_string()).unwrap();
    Simulation::from_save(registry(), save).unwrap()
}

#[test]
fn medkits_and_antirad_are_stored_in_their_rooms_and_in_the_storage_room() {
    let mut sim = game_with_population(16);
    sim.apply(Command::TestAdjustStock {
        resource: id("base:cells"),
        amount: units(10_000),
    })
    .unwrap();
    let capacities = |sim: &Simulation| {
        ["medkit", "antirad", "food"].map(|resource| {
            let resource = id(&format!("base:{resource}"));
            sim.state().storage_capacity(&resource)
        })
    };
    assert_eq!(capacities(&sim), [10, 10, 100].map(|v| Some(units(v))));
    for (column, name, expected) in [
        // Storage room: +50 to the three base resources, +5 medkits and anti-rad.
        (4, "storage", [15, 15, 150]),
        // Infirmary: +5 medkits; laboratory: +5 anti-rad.
        (7, "infirmary", [20, 15, 150]),
        (10, "laboratory", [20, 20, 150]),
    ] {
        sim.apply(Command::BuildRoom {
            def: id(&format!("base:{name}")),
            floor: 0,
            column,
        })
        .unwrap();
        assert_eq!(capacities(&sim), expected.map(|v| Some(units(v))), "{name}");
    }
}
