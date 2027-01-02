//! The values of the `base` pack, as written in `docs/GAME_RULES.md` § 9.12, § 10.11 and § 12.13.

use std::path::Path;
use std::sync::Arc;

use openshelter_core::NewGameOptions;
use openshelter_core::data::defs::{
    CraftKind, ItemData, ObjectiveKind, RoomCategory, RoomDef, WorkGesture,
};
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
        ("weight_room", "vigor", 26),
        ("lookout", "acuity", 34),
        ("cardio_room", "stamina", 43),
        ("library", "knowledge", 53),
        ("games_room", "dexterity", 58),
        ("lounge", "charm", 69),
        ("card_room", "fortune", 84),
    ] {
        let def = room(&registry, name);
        assert_eq!(def.category, RoomCategory::Training);
        assert_eq!(def.aptitude, Some(id(&format!("base:{aptitude}"))));
        check_costs(def, [400, 75], [4_000, 12_000], [3, 4, 5], unlock);
        let time = &def.training.as_ref().unwrap().time_per_point;
        for (level, seconds) in [(1, 600), (2, 520), (3, 450)] {
            assert_eq!(time.get(level), Some(&Ms::from_seconds(seconds)));
        }
    }
    for (name, resource, unlock) in [("infirmary", "medkit", 13), ("laboratory", "antirad", 22)] {
        let def = room(&registry, name);
        check_costs(def, [300, 50], [3_000, 9_000], [4, 5, 6], unlock);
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
    check_costs(radio, [400, 75], [4_000, 12_000], [4, 5, 6], 19);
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
            48,
            [0, 0, 0],
            [24, 30, 36],
            [400, 380, 360],
        ),
        (
            "purifier",
            "water",
            63,
            [5, 6, 7],
            [22, 28, 34],
            [420, 400, 380],
        ),
        (
            "greenhouse",
            "food",
            76,
            [5, 6, 7],
            [22, 28, 34],
            [420, 400, 380],
        ),
    ] {
        let def = room(&registry, name);
        check_costs(def, [1_200, 150], [12_000, 36_000], power, unlock);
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
    let sim = Simulation::new_game(registry(), 1, NewGameOptions::default()).unwrap();
    let text = save::to_json(&sim.to_save()).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["state"]["max_population_reached"] = population.into();
    value["state"]["announced_population"] = population.into();
    let save = save::from_json(&value.to_string()).unwrap();
    Simulation::from_save(registry(), save).unwrap()
}

#[test]
fn medkits_and_antirad_are_stored_in_their_rooms_and_in_the_storage_room() {
    let mut sim = game_with_population(22);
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

#[test]
fn the_rules_and_the_storage_of_phase_three() {
    let registry = registry();
    let rules = registry.rules().equipment.as_ref().unwrap();
    assert_eq!(rules.scrap_resource, id("base:scrap"));
    assert_eq!(rules.inventory_base_capacity, 12);
    assert_eq!(rules.xp_per_craft, 40);
    assert_eq!(rules.plan_duplicate_scrap, units(15));
    let scrap = registry.resource(&id("base:scrap")).unwrap();
    assert_eq!(scrap.base_capacity, Some(units(200)));
    let storage = room(&registry, "storage");
    let bonus = storage.storage_bonus.as_ref().unwrap();
    assert!(bonus.resources.contains(&id("base:scrap")));
    let places = storage.inventory_bonus.as_ref().unwrap();
    assert_eq!(places.iter().copied().collect::<Vec<_>>(), [10, 14, 18]);
}

#[test]
fn the_workshops() {
    let registry = registry();
    for (name, aptitude, unlock, kind) in [
        ("weapon_workshop", "dexterity", 30, CraftKind::Weapon),
        ("outfit_workshop", "acuity", 38, CraftKind::Outfit),
        ("theme_workshop", "charm", 95, CraftKind::Theme),
    ] {
        let def = room(&registry, name);
        check_costs(def, [600, 100], [6_000, 18_000], [5, 6, 7], unlock);
        assert_eq!(def.category, RoomCategory::Crafting, "{name}");
        assert_eq!(
            def.aptitude,
            Some(id(&format!("base:{aptitude}"))),
            "{name}"
        );
        let crafting = def.crafting.as_ref().unwrap();
        assert_eq!(crafting.kinds, [kind], "{name}");
        let ranks: Vec<u32> = crafting.max_rank.iter().copied().collect();
        assert_eq!((ranks, crafting.aptitude_weight), (vec![0, 1, 2], 10));
        let incidents: Vec<_> = def
            .random_incidents
            .iter()
            .map(|entry| (entry.incident.to_string(), entry.weight))
            .collect();
        assert_eq!(
            incidents,
            [("base:fire".to_owned(), 2), ("base:rats".to_owned(), 2)]
        );
        assert!(def.rush_incidents.is_empty(), "{name}");
    }
}

/// `(rarity rank, scrap value)` of the item `base:name`.
fn item_values(registry: &Registry, name: &str) -> (u32, i64) {
    let item = registry.item(&id(&format!("base:{name}"))).unwrap();
    let rank = registry.rarity(&item.rarity).unwrap().rank;
    (rank, item.scrap_value.as_millis() / 1_000)
}

#[test]
fn the_weapons_and_the_junk() {
    let registry = registry();
    for (name, rank, min, max, scrap) in [
        ("wrench", 0, 1, 3, 4),
        ("crowbar", 0, 2, 4, 5),
        ("slingshot", 0, 2, 5, 5),
        ("nail_gun", 0, 3, 6, 6),
        ("hunting_bow", 1, 4, 8, 14),
        ("revolver", 1, 5, 9, 15),
        ("carbine", 1, 6, 11, 16),
        ("shotgun", 1, 7, 13, 18),
        ("storm_lance", 2, 11, 16, 40),
        ("ember_rifle", 2, 13, 19, 45),
        ("iron_verdict", 2, 15, 21, 50),
    ] {
        assert_eq!(item_values(&registry, name), (rank, scrap), "{name}");
        let item = registry.item(&id(&format!("base:{name}"))).unwrap();
        assert_eq!(item.data, ItemData::Weapon { min, max }, "{name}");
    }
    for (name, rank, scrap) in [
        ("copper_wire", 0, 2),
        ("screws", 0, 1),
        ("adhesive_tape", 0, 2),
        ("glass_jar", 0, 1),
        ("fabric_roll", 0, 2),
        ("spring", 0, 2),
        ("gear", 1, 4),
        ("circuit_board", 1, 5),
    ] {
        assert_eq!(item_values(&registry, name), (rank, scrap), "{name}");
    }
    // Weapons, outfits, junk and the pets of phase 5.
    assert_eq!(registry.items().count(), 11 + 11 + 8 + 13);
}

/// An outfit: its name, rank and bonuses.
type Outfit = (&'static str, u32, &'static [(&'static str, u32)]);

#[test]
fn the_outfits() {
    let registry = registry();
    let outfits: [Outfit; 11] = [
        ("work_overalls", 0, &[("vigor", 1), ("stamina", 1)]),
        ("lab_coat", 0, &[("knowledge", 2)]),
        ("hiking_gear", 0, &[("acuity", 1), ("stamina", 1)]),
        ("apron", 0, &[("dexterity", 2)]),
        ("padded_jacket", 1, &[("vigor", 2), ("stamina", 2)]),
        ("formal_suit", 1, &[("charm", 3), ("fortune", 1)]),
        ("athletic_wear", 1, &[("dexterity", 2), ("stamina", 2)]),
        ("scout_cloak", 1, &[("acuity", 3), ("fortune", 1)]),
        (
            "pioneer_coat",
            2,
            &[("vigor", 3), ("stamina", 3), ("acuity", 2)],
        ),
        ("gambler_vest", 2, &[("fortune", 5), ("charm", 3)]),
        (
            "scholar_robe",
            2,
            &[("knowledge", 5), ("acuity", 2), ("charm", 1)],
        ),
    ];
    for (name, rank, bonus) in outfits {
        let scrap = [4, 14, 40][rank as usize];
        assert_eq!(item_values(&registry, name), (rank, scrap), "{name}");
        let item = registry.item(&id(&format!("base:{name}"))).unwrap();
        let aptitude_bonus = bonus
            .iter()
            .map(|&(aptitude, value)| (id(&format!("base:{aptitude}")), value))
            .collect();
        let expected = ItemData::Outfit {
            aptitude_bonus,
            sprite: None,
        };
        assert_eq!(item.data, expected, "{name}");
    }
}

#[test]
fn the_recipes_and_the_themes() {
    let registry = registry();
    assert_eq!(registry.recipes().count(), 25);
    for recipe in registry.recipes() {
        assert_eq!(recipe.result, recipe.id);
        let rarity = match recipe.kind {
            CraftKind::Theme => &registry.theme(&recipe.result).unwrap().rarity,
            _ => &registry.item(&recipe.result).unwrap().rarity,
        };
        let rank = registry.rarity(rarity).unwrap().rank;
        let (cells, scrap, seconds) =
            [(150, 10, 1_800), (600, 40, 7_200), (2_000, 120, 21_600)][rank as usize];
        assert_eq!(recipe.cost[&id("base:cells")], units(cells), "{recipe:?}");
        assert_eq!(recipe.cost[&id("base:scrap")], units(scrap), "{recipe:?}");
        assert_eq!(recipe.base_time, Ms::from_seconds(seconds), "{recipe:?}");
        assert_eq!(recipe.requires_plan, rank > 0, "{recipe:?}");
        let ingredients: Vec<(&str, u32)> = recipe
            .ingredients
            .iter()
            .map(|i| (i.item.thing(), i.count))
            .collect();
        let expected: &[(&str, u32)] = match (recipe.kind, rank) {
            (CraftKind::Weapon, 0) => &[("copper_wire", 1), ("screws", 1)],
            (CraftKind::Weapon, 1) => &[("spring", 1), ("gear", 1), ("copper_wire", 1)],
            (CraftKind::Outfit, 0) => &[("fabric_roll", 1), ("adhesive_tape", 1)],
            (CraftKind::Outfit, 1) => &[("fabric_roll", 2), ("gear", 1)],
            (CraftKind::Outfit, _) => &[("fabric_roll", 2), ("circuit_board", 2)],
            (CraftKind::Theme, 0) => &[("adhesive_tape", 1), ("glass_jar", 1)],
            (CraftKind::Theme, 1) => &[("adhesive_tape", 2), ("gear", 1)],
            (CraftKind::Weapon | CraftKind::Theme, _) => &[("gear", 2), ("circuit_board", 2)],
        };
        assert_eq!(ingredients, expected, "{recipe:?}");
    }
    let themes: Vec<(String, Vec<String>)> = registry
        .themes()
        .map(|theme| {
            let rooms = theme.rooms.keys().map(|r| r.thing().to_owned()).collect();
            (theme.id.thing().to_owned(), rooms)
        })
        .collect();
    let expected = [
        ("greenery", vec!["dormitory", "greenhouse", "lounge"]),
        ("lanterns", vec!["dormitory", "lounge"]),
        ("neon", vec!["card_room", "dormitory", "lounge"]),
        ("rustic", vec!["dormitory", "kitchen"]),
    ];
    let expected: Vec<(String, Vec<String>)> = expected
        .into_iter()
        .map(|(theme, rooms)| {
            let rooms = rooms.into_iter().map(str::to_owned).collect();
            (theme.to_owned(), rooms)
        })
        .collect();
    assert_eq!(themes, expected);
}

#[test]
fn the_pets_and_the_robot_of_phase_five() {
    let registry = registry();
    let pets = registry.items().filter_map(|item| match item.data {
        ItemData::Pet { min, max, .. } => Some((item, min.as_bp(), max.as_bp())),
        _ => None,
    });
    let mut count = [0, 0, 0];
    for (item, min, max) in pets {
        let rank = registry.rarity(&item.rarity).unwrap().rank;
        let range = [(500, 1_000), (1_000, 2_000), (2_000, 3_500)][rank as usize];
        assert_eq!((min, max), range, "{}", item.id);
        count[rank as usize] += 1;
    }
    assert_eq!(count, [5, 6, 2]);
    let bot = registry.robot(&id("base:service_bot")).unwrap();
    assert_eq!(
        (
            bot.health,
            bot.collect_interval,
            bot.combat_dps,
            bot.repair_cost
        ),
        (units(300), Ms::from_seconds(5), units(4), units(300))
    );
    let explore = bot.explore.unwrap();
    assert_eq!(
        (explore.cells_min, explore.cells_max, explore.max_time),
        (3, 8, Ms::from_seconds(12 * 3_600))
    );
}

#[test]
fn the_objectives_modes_and_seasons_of_phase_five() {
    let registry = registry();
    let daily = registry
        .objectives()
        .filter(|def| matches!(def.kind, ObjectiveKind::Daily { .. }))
        .count();
    assert_eq!((daily, registry.objectives().count() - daily), (17, 12));
    let survival = registry.modifiers(Some(&id("base:survival")));
    assert!(!survival.revive_allowed && survival.accelerator_allowed);
    assert_eq!(
        [
            survival.incident_chance,
            survival.raid_chance,
            survival.incident_damage,
            survival.enemy_damage,
            survival.consumption,
            survival.rush_fail_bonus,
            survival.reward,
        ],
        [15_000, 15_000, 15_000, 12_500, 12_500, 1_000, 15_000].map(Bp::from_bp)
    );
    let seasons: Vec<&str> = registry.seasons().map(|s| s.id.thing()).collect();
    assert_eq!(
        seasons,
        ["harvest_festival", "longest_night", "spring_return"]
    );
    let night = registry.season(&id("base:longest_night")).unwrap();
    assert_eq!(night.themes, [id("base:lanterns")]);
    assert_eq!(night.gift[&id("base:supply_crate")], 2);
}

/// The settings of docs/ROADMAP.md R.12: a population limit, and unlocks spread up to about
/// 100 residents.
#[test]
fn the_balance_of_the_long_game() {
    let registry = registry();
    assert_eq!(registry.rules().max_population, Some(200));
    let basic = [("generator", [300, 280, 260]), ("kitchen", [320, 300, 280])];
    for (name, cycles) in basic.into_iter().chain([("water_plant", [320, 300, 280])]) {
        let production = room(&registry, name).production.as_ref().unwrap();
        for (level, (seconds, bonus)) in (1..).zip(cycles.into_iter().zip([2, 3, 5])) {
            let time = Ms::from_seconds(seconds);
            assert_eq!(production.base_cycle.get(level), Some(&time), "{name}");
            assert_eq!(production.bonus_cells.get(level), Some(&units(bonus)));
        }
    }
    let mut unlocks: Vec<u32> = registry
        .rooms()
        .map(|def| def.unlock_population)
        .filter(|&unlock| unlock > 0)
        .collect();
    unlocks.sort_unstable();
    assert!(
        unlocks
            .last()
            .is_some_and(|&last| (90..=100).contains(&last))
    );
    assert!(unlocks.windows(2).all(|w| w[0] < w[1] && w[1] - w[0] <= 11));
}

#[test]
fn hud_groups_sort_the_resources_of_the_top_bar() {
    let registry = registry();
    let groups: Vec<_> = registry
        .hud_groups()
        .iter()
        .map(|group| {
            let mut members: Vec<_> = registry
                .resources()
                .filter(|resource| resource.hud_group.as_ref() == Some(&group.id))
                .collect();
            members.sort_by_key(|resource| resource.hud_order);
            let names: Vec<_> = members.iter().map(|r| r.id.thing().to_owned()).collect();
            (group.id.thing().to_owned(), group.alert_on_empty, names)
        })
        .collect();
    let expected = [
        ("shelter", true, vec!["power", "water", "food"]),
        ("credits", false, vec!["cells"]),
        ("supplies", false, vec!["medkit", "antirad", "accelerator"]),
        ("materials", false, vec!["scrap"]),
    ]
    .map(|(group, alert, names)| {
        let names: Vec<_> = names.into_iter().map(str::to_owned).collect();
        (group.to_owned(), alert, names)
    });
    assert_eq!(groups, expected);
}

/// R.52: the growing rooms name their gesture; the others leave it to the display.
#[test]
fn the_growing_rooms_name_their_work_gesture() {
    let registry = registry();
    for name in ["greenhouse", "hydroponics"] {
        assert_eq!(
            room(&registry, name).work_gesture,
            Some(WorkGesture::Tend),
            "{name}"
        );
    }
    assert_eq!(room(&registry, "kitchen").work_gesture, None);
    assert_eq!(WorkGesture::Tend.name(), "tend");
}
