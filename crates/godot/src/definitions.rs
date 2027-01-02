//! JSON form of the loaded content for the interface (`get_definitions`).
//!
//! Plain Rust (no Godot type), tested by `cargo test`; the format is documented in
//! docs/ARCHITECTURE.md § 6. Quantities are in units (`float`), durations in milliseconds
//! (`int`), chances in basis points (`int`, 10 000 = 100 %). Asset paths stay relative to
//! their pack, whose identifier is given by `pack`. Contains no game rule.

use openshelter_core::data::Registry;
use openshelter_core::data::defs::{
    AptitudeDef, ByLevel, HairStyleDef, HudGroupDef, IncidentDef, IncidentKind, LEVEL_COUNT,
    PackDef, ResourceDef, RoomCategory, RoomDef, RulesDef, WeightedIncident, WorkGesture,
};
use openshelter_core::ids::ContentId;
use openshelter_core::model::{MAX_MODULES, MODULE_COLUMNS};
use openshelter_core::queries;
use openshelter_core::units::{Milli, Ms};
use serde_json::{Map, Value};

use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::optional;

mod equipment;
mod extras;
mod life;
mod outside;

/// Every definition the interface needs: `{"packs", "rules", "resources", "aptitudes",
/// "aptitude_bounds", "items", "recipes", "themes", "enemies", "locations", "quests",
/// "rarities", "hud_groups", "appearance", "legends",
/// "default_rarity", "rooms", "incidents", "languages", "robots", "crates",
/// "objectives", "modes", "default_mode", "seasons"}`.
#[must_use]
pub fn definitions_to_json(registry: &Registry) -> Value {
    let mut out = Map::new();
    out.insert(
        "packs".to_owned(),
        registry.packs().iter().map(pack_to_json).collect(),
    );
    out.insert("rules".to_owned(), rules_to_json(registry.rules()));
    out.insert(
        "resources".to_owned(),
        registry.resources().map(resource_to_json).collect(),
    );
    out.insert(
        "hud_groups".to_owned(),
        registry
            .hud_groups()
            .into_iter()
            .map(hud_group_to_json)
            .collect(),
    );
    out.insert(
        "aptitudes".to_owned(),
        registry.aptitudes().map(aptitude_to_json).collect(),
    );
    out.insert(
        "aptitude_bounds".to_owned(),
        registry.aptitude_bounds().map_or(Value::Null, |bounds| {
            object([
                ("base_min", Value::from(bounds.base_min)),
                ("base_max", Value::from(bounds.base_max)),
                ("bonus_max", Value::from(bounds.bonus_max)),
            ])
        }),
    );
    out.insert("items".to_owned(), equipment::items(registry));
    out.insert("recipes".to_owned(), equipment::recipes(registry));
    out.insert("themes".to_owned(), equipment::themes(registry));
    out.insert("enemies".to_owned(), outside::enemies(registry));
    out.insert("locations".to_owned(), outside::locations(registry));
    out.insert("quests".to_owned(), outside::quests(registry));
    out.insert("exploration".to_owned(), outside::exploration(registry));
    extras::extend(registry, &mut out);
    out.insert("rarities".to_owned(), life::rarities(registry));
    out.insert("appearance".to_owned(), appearance_to_json(registry));
    out.insert("legends".to_owned(), life::legends(registry));
    out.insert(
        "default_rarity".to_owned(),
        optional(registry.default_rarity().map(|rarity| rarity.id.as_str())),
    );
    out.insert(
        "rooms".to_owned(),
        registry
            .rooms()
            .map(|room| room_to_json(registry, room))
            .collect(),
    );
    out.insert(
        "incidents".to_owned(),
        registry.incidents().map(incident_to_json).collect(),
    );
    out.insert(
        "languages".to_owned(),
        registry.languages().map(Value::from).collect(),
    );
    Value::Object(out)
}

fn pack_to_json(pack: &PackDef) -> Value {
    object([
        ("id", Value::from(pack.id.clone())),
        ("dir", Value::from(pack.dir.clone())),
        ("version", Value::from(pack.version.to_string())),
        ("name_key", Value::from(pack.name_key.clone())),
        ("description_key", Value::from(pack.description_key.clone())),
    ])
}

fn rules_to_json(rules: &RulesDef) -> Value {
    let mut out = object([
        ("currency", Value::from(rules.currency.as_str())),
        ("food_resource", Value::from(rules.food_resource.as_str())),
        ("water_resource", Value::from(rules.water_resource.as_str())),
        ("power_resource", Value::from(rules.power_resource.as_str())),
        (
            "fortune_aptitude",
            optional(rules.fortune_aptitude.as_ref().map(ContentId::as_str)),
        ),
        ("base_max_health", units_to_json(rules.base_max_health)),
        ("elevator_cost", units_to_json(rules.elevator_cost)),
        ("door_health", units_to_json(rules.door_health)),
        (
            "max_offline_ms",
            Value::from(ms_to_godot(rules.max_offline)),
        ),
        ("grid_columns", Value::from(rules.grid_columns)),
        ("grid_floors", Value::from(rules.grid_floors)),
        ("module_columns", Value::from(MODULE_COLUMNS)),
        ("max_modules", Value::from(MAX_MODULES)),
        ("max_level", Value::from(LEVEL_COUNT)),
    ]);
    if let Value::Object(entry) = &mut out {
        life::extend_rules(rules, entry);
        entry.insert("equipment".to_owned(), equipment::rules(rules));
        outside::extend_rules(rules, entry);
    }
    out
}

fn resource_to_json(resource: &ResourceDef) -> Value {
    object([
        ("id", Value::from(resource.id.as_str())),
        ("pack", Value::from(resource.id.pack())),
        ("name_key", Value::from(resource.name_key.clone())),
        ("icon", Value::from(resource.icon.clone())),
        (
            "base_capacity",
            resource.base_capacity.map_or(Value::Null, units_to_json),
        ),
        ("shown_in_hud", Value::from(resource.shown_in_hud)),
        (
            "hud_group",
            optional(resource.hud_group.as_ref().map(ContentId::as_str)),
        ),
        ("hud_order", Value::from(resource.hud_order)),
    ])
}

fn hud_group_to_json(group: &HudGroupDef) -> Value {
    object([
        ("id", Value::from(group.id.as_str())),
        ("pack", Value::from(group.id.pack())),
        ("name_key", Value::from(group.name_key.clone())),
        ("order", Value::from(group.order)),
        ("alert_on_empty", Value::from(group.alert_on_empty)),
        ("prominent", Value::from(group.prominent)),
    ])
}

fn aptitude_to_json(aptitude: &AptitudeDef) -> Value {
    object([
        ("id", Value::from(aptitude.id.as_str())),
        ("pack", Value::from(aptitude.id.pack())),
        ("name_key", Value::from(aptitude.name_key.clone())),
        ("short_key", Value::from(aptitude.short_key.clone())),
        ("icon", Value::from(aptitude.icon.clone())),
    ])
}

fn room_to_json(registry: &Registry, room: &RoomDef) -> Value {
    let population = room.population_bonus.as_ref().map_or(Value::Null, |bonus| {
        bonus.iter().map(|value| Value::from(*value)).collect()
    });
    let sprites: Value = room
        .sprites
        .iter()
        .map(|level| {
            level
                .iter()
                .map(|path| Value::from(path.clone()))
                .collect::<Value>()
        })
        .collect();
    object([
        ("id", Value::from(room.id.as_str())),
        ("pack", Value::from(room.id.pack())),
        ("name_key", Value::from(room.name_key.clone())),
        ("description_key", Value::from(room.description_key.clone())),
        ("category", Value::from(category_name(room.category))),
        (
            "buildable",
            optional(queries::is_room_buildable(registry, &room.id)),
        ),
        ("unlock_population", Value::from(room.unlock_population)),
        ("mergeable", Value::from(room.mergeable)),
        (
            "work_gesture",
            optional(room.work_gesture.map(WorkGesture::name)),
        ),
        ("destructible", Value::from(room.destructible)),
        (
            "residents_per_module",
            Value::from(room.residents_per_module),
        ),
        ("build_cost_base", units_to_json(room.build_cost_base)),
        ("build_cost_step", units_to_json(room.build_cost_step)),
        ("upgrade_cost", units_by_level(&room.upgrade_cost)),
        ("power_per_hour", units_by_level(&room.power_per_hour)),
        (
            "aptitude",
            optional(room.aptitude.as_ref().map(ContentId::as_str)),
        ),
        ("production", production_to_json(room)),
        ("storage_bonus", storage_to_json(room)),
        ("training", life::training(room)),
        ("crafting", equipment::crafting(room)),
        (
            "door",
            room.door.as_ref().map_or(Value::Null, units_by_level),
        ),
        ("inventory_bonus", equipment::inventory_bonus(room)),
        ("recruitment", life::recruitment(room)),
        ("population_bonus", population),
        ("random_incidents", weighted(&room.random_incidents)),
        ("rush_incidents", weighted(&room.rush_incidents)),
        ("sprites", sprites),
        ("max_count", optional(room.max_count)),
        ("quest_office", outside::office(room)),
        (
            "salon",
            room.salon.as_ref().map_or(Value::Null, |salon| {
                object([("cost", units_by_level(&salon.cost))])
            }),
        ),
    ])
}

/// What a resident can look like, or `null`.
fn appearance_to_json(registry: &Registry) -> Value {
    let styles = |list: &[HairStyleDef]| -> Value {
        list.iter()
            .map(|style| {
                object([
                    ("id", Value::from(style.id.as_str())),
                    ("name_key", Value::from(style.name_key.as_str())),
                ])
            })
            .collect()
    };
    registry.appearance().map_or(Value::Null, |appearance| {
        object([
            (
                "hair_styles",
                object([
                    ("female", styles(&appearance.female_styles)),
                    ("male", styles(&appearance.male_styles)),
                ]),
            ),
            ("hair_colors", Value::from(appearance.hair_colors.clone())),
            (
                "outfit_colors",
                Value::from(appearance.outfit_colors.clone()),
            ),
        ])
    })
}

fn production_to_json(room: &RoomDef) -> Value {
    room.production.as_ref().map_or(Value::Null, |production| {
        object([
            ("resource", Value::from(production.resource.as_str())),
            (
                "extra_outputs",
                production
                    .extra_outputs
                    .iter()
                    .map(|extra| {
                        object([
                            ("resource", Value::from(extra.resource.as_str())),
                            ("output", units_by_level(&extra.output)),
                        ])
                    })
                    .collect(),
            ),
            ("output", units_by_level(&production.output)),
            ("base_cycle_ms", ms_by_level(&production.base_cycle)),
            ("aptitude_weight", Value::from(production.aptitude_weight)),
            ("bonus_cells", units_by_level(&production.bonus_cells)),
        ])
    })
}

fn storage_to_json(room: &RoomDef) -> Value {
    room.storage_bonus.as_ref().map_or(Value::Null, |storage| {
        let resources = storage.resources.iter().map(|id| Value::from(id.as_str()));
        object([
            ("resources", resources.collect()),
            ("amount", units_by_level(&storage.amount)),
            ("extra_amounts", life::extra_amounts(room)),
        ])
    })
}

fn incident_to_json(incident: &IncidentDef) -> Value {
    let kind = match incident.kind {
        IncidentKind::Room => "room",
        IncidentKind::Invader => "invader",
    };
    object([
        ("id", Value::from(incident.id.as_str())),
        ("pack", Value::from(incident.id.pack())),
        ("name_key", Value::from(incident.name_key.clone())),
        ("kind", Value::from(kind)),
        ("health", units_to_json(incident.health)),
        (
            "damage_per_second",
            units_to_json(incident.damage_per_second),
        ),
        (
            "resolve_aptitude",
            Value::from(incident.resolve_aptitude.as_str()),
        ),
        ("spread_after_ms", optional_ms(incident.spread_after)),
        ("move_after_ms", optional_ms(incident.move_after)),
        ("blocks_production", Value::from(incident.blocks_production)),
        ("min_population", Value::from(incident.min_population)),
        ("xp_reward", Value::from(incident.xp_reward)),
        ("steal_per_second", units_to_json(incident.steal_per_second)),
        ("effect", optional(incident.effect.clone())),
        ("sound", optional(incident.sound.clone())),
    ])
}

/// Name of a room category, as written in the packs (`docs/DATA_FORMAT.md`).
const fn category_name(category: RoomCategory) -> &'static str {
    match category {
        RoomCategory::Entrance => "entrance",
        RoomCategory::Production => "production",
        RoomCategory::Housing => "housing",
        RoomCategory::Storage => "storage",
        RoomCategory::Training => "training",
        RoomCategory::Crafting => "crafting",
        RoomCategory::Special => "special",
    }
}

fn weighted(table: &[WeightedIncident]) -> Value {
    table
        .iter()
        .map(|entry| {
            object([
                ("incident", Value::from(entry.incident.as_str())),
                ("weight", Value::from(entry.weight)),
            ])
        })
        .collect()
}

fn units_by_level(values: &ByLevel<Milli>) -> Value {
    values.iter().map(|value| units_to_json(*value)).collect()
}

fn ms_by_level(values: &ByLevel<Ms>) -> Value {
    values
        .iter()
        .map(|value| Value::from(ms_to_godot(*value)))
        .collect()
}

fn optional_ms(value: Option<Ms>) -> Value {
    value.map_or(Value::Null, |ms| Value::from(ms_to_godot(ms)))
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use openshelter_core::test_support::fixture_registry;
    use serde_json::json;

    use super::*;

    #[test]
    fn definitions_list_the_content_of_the_packs() {
        let definitions = definitions_to_json(&fixture_registry("test_minimal"));
        assert_eq!(
            definitions["packs"],
            json!([{"id": "test", "dir": "test", "version": "0.1.0", "name_key": "pack.test.name",
                    "description_key": "pack.test.description"}])
        );
        assert_eq!(definitions["languages"], json!(["en"]));
        let rooms = definitions["rooms"].as_array().unwrap();
        assert_eq!(rooms.len(), 12);
        assert_eq!(definitions["resources"].as_array().unwrap().len(), 8);
        assert_eq!(definitions["aptitudes"].as_array().unwrap().len(), 7);
        assert_eq!(definitions["incidents"].as_array().unwrap().len(), 3);
        assert_eq!(
            definitions["aptitude_bounds"],
            json!({"base_min": 1, "base_max": 10, "bonus_max": 5})
        );
    }

    #[test]
    fn rules_give_the_grid_and_the_special_resources() {
        let definitions = definitions_to_json(&fixture_registry("test_minimal"));
        assert_eq!(
            definitions["rules"],
            json!({
                "currency": "test:cells", "food_resource": "test:food",
                "water_resource": "test:water", "power_resource": "test:power",
                "fortune_aptitude": "test:fortune", "base_max_health": 100.0,
                "elevator_cost": 50.0, "door_health": 300.0, "max_offline_ms": 86_400_000,
                "grid_columns": 27, "grid_floors": 24, "module_columns": 3, "max_modules": 3,
                "max_level": 3, "max_name_chars": 24,
                "progression": {"max_level": 50, "health_aptitude": "test:stamina"},
                "equipment": {"scrap_resource": "test:scrap", "inventory_base_capacity": 4,
                              "xp_per_craft": 40, "plan_duplicate_scrap": 15.0},
                "family": {"courtship_aptitude": "test:charm", "pregnancy_ms": 9_000_000,
                           "childhood_ms": 7_200_000},
                "recruitment": {"radio_morale_cap": 10},
                "healing": {"medkit_resource": "test:medkit",
                            "antirad_resource": "test:antirad", "medkit_heal_bp": 4000,
                            "antirad_remove_bp": 3500},
                "revive": {"cost_base": 150.0, "cost_per_level": 30.0},
                "outside": {"max_explorers": 20, "max_carried": 15},
                "quests": {"max_carried": 15, "dialogue_timeout_ms": 30_000,
                           "crit_cycle_ms": 1200},
                "accelerator": {"resource": "test:accelerator", "per_unit_ms": 1_800_000}
            })
        );
    }

    #[test]
    fn rarities_training_and_radio_are_described() {
        let definitions = definitions_to_json(&fixture_registry("test_minimal"));
        assert_eq!(definitions["default_rarity"], json!("test:common"));
        assert_eq!(
            definitions["rarities"][2],
            json!({"id": "test:legendary", "pack": "test", "name_key": "rarity.legendary.name",
                   "rank": 2, "color": "#e0a526", "aptitude_min": 5, "aptitude_max": 9})
        );
        let room = |id: &str| {
            definitions["rooms"]
                .as_array()
                .unwrap()
                .iter()
                .find(|room| room["id"] == json!(id))
                .unwrap()
                .clone()
        };
        assert_eq!(
            room("test:gym")["training"],
            json!({"time_per_point_ms": [600_000, 520_000, 450_000]})
        );
        assert_eq!(
            room("test:radio")["recruitment"],
            json!({"base_cycle_ms": [600_000, 540_000, 480_000], "aptitude_weight": 10,
                   "morale_bonus": [2, 3, 4]})
        );
        assert_eq!(room("test:generator")["training"], json!(null));
    }

    #[test]
    fn room_type_is_converted_for_the_display() {
        let definitions = definitions_to_json(&fixture_registry("test_minimal"));
        let generator = definitions["rooms"]
            .as_array()
            .unwrap()
            .iter()
            .find(|room| room["id"] == json!("test:generator"))
            .unwrap();
        assert_eq!(generator["pack"], json!("test"));
        assert_eq!(generator["category"], json!("production"));
        assert_eq!(generator["buildable"], json!(true));
        assert_eq!(generator["build_cost_base"], json!(100.0));
        assert_eq!(generator["upgrade_cost"], json!([0.0, 400.0, 1200.0]));
        assert_eq!(generator["aptitude"], json!("test:vigor"));
        assert_eq!(
            generator["production"],
            json!({"resource": "test:power", "extra_outputs": [], "output": [10.0, 13.0, 16.0],
                   "base_cycle_ms": [30_000, 28_000, 26_000], "aptitude_weight": 10,
                   "bonus_cells": [5.0, 8.0, 12.0]})
        );
        assert_eq!(
            generator["rush_incidents"],
            json!([{"incident": "test:fire", "weight": 1}])
        );
        assert_eq!(
            generator["sprites"][0][2],
            json!("assets/rooms/generator_l1_w3.png")
        );
        assert_eq!(generator["storage_bonus"], json!(null));
    }

    #[test]
    fn resource_and_incident_are_converted() {
        let definitions = definitions_to_json(&fixture_registry("test_minimal"));
        let cells = &definitions["resources"]
            .as_array()
            .unwrap()
            .iter()
            .find(|resource| resource["id"] == json!("test:cells"))
            .unwrap();
        assert_eq!(cells["base_capacity"], json!(null));
        assert_eq!(cells["icon"], json!("assets/ui/icon_cells.png"));
        let fire = definitions["incidents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|incident| incident["id"] == json!("test:fire"))
            .unwrap();
        // test_minimal: fire of 60 points per module, 2 damage per second, spreads after
        // 20 s, never moves.
        assert_eq!(fire["kind"], json!("room"));
        assert_eq!(fire["health"], json!(60.0));
        assert_eq!(fire["damage_per_second"], json!(2.0));
        assert_eq!(fire["spread_after_ms"], json!(20_000));
        assert_eq!(fire["move_after_ms"], json!(null));
        assert_eq!(fire["blocks_production"], json!(true));
    }
}
