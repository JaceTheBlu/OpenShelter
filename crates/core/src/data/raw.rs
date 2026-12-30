//! Raw deserialization structures: the JSON format of the pack files (`docs/DATA_FORMAT.md`).
//!
//! One structure per file type. Unknown fields are refused. Values are kept as written
//! (units, seconds, fractions, identifiers without prefix): the loader converts them.
//! The JSON Schemas of `schemas/` are generated from these structures ([`schemas`]).

use std::collections::BTreeMap;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer};

/// A decimal number kept as its JSON text (`0.15`), never read through a float.
///
/// The loader converts it with `Milli::parse_units` or `Bp::parse_fraction`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawDecimal(String);

impl RawDecimal {
    /// Text of the number, exactly as written in the file.
    #[must_use]
    pub fn as_text(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for RawDecimal {
    /// Reads a JSON number; with `arbitrary_precision`, its text is kept unchanged.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let number = serde_json::Number::deserialize(deserializer)?;
        Ok(Self(number.to_string()))
    }
}

impl JsonSchema for RawDecimal {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Decimal".into()
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "number",
            "description": "Decimal number: at most 3 decimal places for a quantity, 4 for a fraction."
        })
    }
}

/// Default value of the boolean fields that are `true` when absent.
const fn default_true() -> bool {
    true
}

/// `pack.json`: the manifest of a pack (`docs/DATA_FORMAT.md` § 2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawPack {
    /// Version of the pack format; must equal the version supported by the engine.
    pub schema_version: u32,
    /// Identifier of the pack, `[a-z][a-z0-9_]{2,31}`.
    pub id: String,
    /// Semantic version of the pack (`MAJOR.MINOR.PATCH`).
    pub version: String,
    /// Localization key of the pack name.
    pub name_key: String,
    /// Localization key of the pack description.
    pub description_key: String,
    /// Authors.
    #[serde(default)]
    pub authors: Vec<String>,
    /// SPDX license identifier.
    pub license: String,
    /// Required packs, with their minimum version.
    #[serde(default)]
    pub depends_on: Vec<RawDependency>,
    /// Relative paths of the files and directories of the pack.
    pub files: RawPackFiles,
    /// Global parameters (`docs/GAME_RULES.md`). Only one loaded pack may define them.
    #[serde(default)]
    pub rules: Option<RawRules>,
}

/// A pack required by another one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawDependency {
    /// Identifier of the required pack.
    pub id: String,
    /// Minimum version of the required pack.
    pub version: String,
}

/// Relative paths of the content of a pack. An absent entry means the pack has no such file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawPackFiles {
    /// Resources file.
    #[serde(default)]
    pub resources: Option<String>,
    /// Aptitudes file.
    #[serde(default)]
    pub aptitudes: Option<String>,
    /// Directory of the room files.
    #[serde(default)]
    pub rooms: Option<String>,
    /// Directory of the incident files.
    #[serde(default)]
    pub incidents: Option<String>,
    /// Names file.
    #[serde(default)]
    pub names: Option<String>,
    /// Directory of the localization files.
    #[serde(default)]
    pub localization: Option<String>,
}

/// `rules` of `pack.json`: global parameters (`docs/GAME_RULES.md` § 5 and § 6).
///
/// Quantities are in units, durations in seconds, chances in fractions of 1.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRules {
    /// Currency at the start of a game.
    pub starting_cells: u32,
    /// Residents at the start of a game.
    pub starting_population: u32,
    /// Population capacity without any housing room.
    pub starting_population_capacity: u32,
    /// Stock of each resource at the start of a game.
    #[serde(default)]
    pub starting_stock: BTreeMap<String, u32>,
    /// Resource used as currency.
    pub currency: String,
    /// Resource eaten by the residents.
    pub food_resource: String,
    /// Resource drunk by the residents.
    pub water_resource: String,
    /// Resource consumed by the rooms.
    pub power_resource: String,
    /// Food eaten by each resident per hour.
    pub food_per_resident_per_hour: u32,
    /// Water drunk by each resident per hour.
    pub water_per_resident_per_hour: u32,
    /// Health lost per hour when food is at 0.
    pub starvation_damage_per_hour: u32,
    /// Radiation gained per hour when water is at 0.
    pub dehydration_rad_per_hour: u32,
    /// Maximum health of a new resident.
    pub base_max_health: u32,
    /// Health regained per hour.
    pub regen_per_hour: u32,
    /// Cost of an elevator, in currency.
    pub elevator_cost: u32,
    /// Percentage of the build cost refunded on destruction.
    pub refund_percent: u32,
    /// Cap of the offline progression, in hours.
    pub max_offline_hours: u32,
    /// Experience gained by each resident at a collection.
    pub xp_per_collect: u32,
    /// Experience gained by each resident at a successful rush.
    pub xp_per_rush: u32,
    /// Currency gained per room level at a successful rush.
    pub rush_success_cells: u32,
    /// Base failure chance of a rush.
    pub rush_base_fail: RawDecimal,
    /// Failure chance added by each recent rush of the room.
    pub rush_heat_fail: RawDecimal,
    /// Failure chance removed by each point of average fortune.
    pub rush_fortune_reduction: RawDecimal,
    /// Window, in seconds, during which a rush counts as recent.
    pub rush_heat_window_seconds: u32,
    /// Interval, in seconds, between two random incident checks.
    pub incident_check_interval_seconds: u32,
    /// Chance of a random incident at each check.
    pub incident_chance: RawDecimal,
    /// Time, in seconds, without random incident at the start of a game.
    pub incident_grace_seconds: u32,
    /// Interval, in seconds, between two raid checks.
    pub raid_check_interval_seconds: u32,
    /// Chance of a raid at each check.
    pub raid_chance: RawDecimal,
    /// Population needed for raids.
    pub raid_min_population: u32,
    /// Health of the entrance door.
    pub door_health: u32,
    /// Currency stolen per second by raiders in a production room.
    pub raid_steal_per_second: u32,
    /// Number of columns of the grid.
    pub grid_columns: u32,
    /// Number of floors of the grid.
    pub grid_floors: u32,
}

/// `resources.json` (`docs/DATA_FORMAT.md` § 3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawResourcesFile {
    /// Resources defined by the pack.
    pub resources: Vec<RawResource>,
}

/// A resource.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawResource {
    /// Identifier.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Icon, relative to the pack.
    pub icon: String,
    /// Capacity without storage room, in units; `null` means unlimited.
    #[serde(default)]
    pub base_capacity: Option<u32>,
    /// Shown in the top bar.
    #[serde(default = "default_true")]
    pub shown_in_hud: bool,
}

/// `aptitudes.json` (`docs/DATA_FORMAT.md` § 4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawAptitudesFile {
    /// Aptitudes defined by the pack.
    pub aptitudes: Vec<RawAptitude>,
    /// Lowest base value.
    pub base_min: u32,
    /// Highest base value.
    pub base_max: u32,
    /// Highest equipment bonus.
    pub bonus_max: u32,
}

/// An aptitude.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawAptitude {
    /// Identifier.
    pub id: String,
    /// Localization key of the full name.
    pub name_key: String,
    /// Localization key of the abbreviation (3 letters at most).
    pub short_key: String,
    /// Icon, relative to the pack.
    pub icon: String,
}

/// Category of a room type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawRoomCategory {
    /// Entrance of the shelter.
    Entrance,
    /// Produces a resource.
    Production,
    /// Adds population capacity.
    Housing,
    /// Adds storage capacity.
    Storage,
    /// Trains an aptitude.
    Training,
    /// Crafts items.
    Crafting,
    /// Any other room.
    Special,
}

/// `rooms/<id>.json`: a room type (`docs/DATA_FORMAT.md` § 5).
///
/// "Per level" arrays hold one value per level (index 0 is level 1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRoom {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Category.
    pub category: RawRoomCategory,
    /// Highest population reached needed to build it.
    #[serde(default)]
    pub unlock_population: u32,
    /// Can merge with an adjacent room of the same type and level.
    #[serde(default = "default_true")]
    pub mergeable: bool,
    /// Can be destroyed.
    #[serde(default = "default_true")]
    pub destructible: bool,
    /// Residents per module.
    pub residents_per_module: u32,
    /// Build cost, in currency, of the first room of this type.
    #[serde(default)]
    pub build_cost_base: u32,
    /// Build cost added by each existing module of this type.
    #[serde(default)]
    pub build_cost_step: u32,
    /// Cost per module to reach each level (index 0 is level 1, always 0).
    #[serde(default = "default_per_level")]
    pub upgrade_cost: Vec<u32>,
    /// Power consumed per module and per hour, per level.
    #[serde(default = "default_per_level")]
    pub power_per_hour: Vec<u32>,
    /// Main aptitude.
    #[serde(default)]
    pub aptitude: Option<String>,
    /// Production, for production rooms.
    #[serde(default)]
    pub production: Option<RawProduction>,
    /// Storage capacity added per module.
    #[serde(default)]
    pub storage_bonus: Option<RawStorageBonus>,
    /// Population capacity added per module, per level.
    #[serde(default)]
    pub population_bonus: Option<Vec<u32>>,
    /// Weighted table of the random incidents.
    #[serde(default)]
    pub random_incidents: Vec<RawWeightedIncident>,
    /// Weighted table of the incidents of a failed rush; empty means no rush.
    #[serde(default)]
    pub rush_incidents: Vec<RawWeightedIncident>,
    /// Sprites per level (`"1"`, `"2"`, `"3"`), one per width (1, 2, 3 modules).
    pub sprites: BTreeMap<String, Vec<String>>,
}

/// Default value of the "per level" arrays: `[0, 0, 0]`.
fn default_per_level() -> Vec<u32> {
    vec![0, 0, 0]
}

/// Production of a room.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawProduction {
    /// Produced resource.
    pub resource: String,
    /// Quantity per cycle and per module, per level.
    pub output: Vec<u32>,
    /// Base duration of a cycle in seconds, per level.
    pub base_cycle_seconds: Vec<u32>,
    /// Weight of the aptitude in the cycle formula.
    pub aptitude_weight: u32,
    /// Bonus currency possibly won at a collection, per level.
    #[serde(default = "default_per_level")]
    pub bonus_cells: Vec<u32>,
}

/// Storage capacity added by a room.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawStorageBonus {
    /// Resources whose capacity grows.
    pub resources: Vec<String>,
    /// Capacity added per module, per level.
    pub amount: Vec<u32>,
}

/// An entry of a weighted incident table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawWeightedIncident {
    /// Incident type.
    pub incident: String,
    /// Weight in the table.
    pub weight: u32,
}

/// Kind of an incident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawIncidentKind {
    /// Stays in its room and spreads.
    Room,
    /// Enters through the entrance and moves.
    Invader,
}

/// `incidents/<id>.json`: an incident type (`docs/DATA_FORMAT.md` § 6).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawIncident {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Kind.
    pub kind: RawIncidentKind,
    /// Health per room module.
    pub health: u32,
    /// Damage per second to each resident present.
    pub damage_per_second: RawDecimal,
    /// Aptitude that raises the damage dealt to the incident.
    pub resolve_aptitude: String,
    /// Delay in seconds before spreading (`room`); `null` means no spreading.
    #[serde(default)]
    pub spread_after_seconds: Option<u32>,
    /// Delay in seconds before moving to the next room (`invader`).
    #[serde(default)]
    pub move_after_seconds: Option<u32>,
    /// Pauses the production of the room.
    #[serde(default = "default_true")]
    pub blocks_production: bool,
    /// Population needed to appear at random.
    #[serde(default)]
    pub min_population: u32,
    /// Experience gained by each resident present at the resolution.
    #[serde(default)]
    pub xp_reward: u32,
    /// Currency stolen per second (`invader`).
    #[serde(default)]
    pub steal_per_second: u32,
    /// Visual effect asset.
    #[serde(default)]
    pub effect: Option<String>,
    /// Sound asset.
    #[serde(default)]
    pub sound: Option<String>,
}

/// `names.json` (`docs/DATA_FORMAT.md` § 7).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawNames {
    /// First names, by sex.
    pub first_names: RawFirstNames,
    /// Last names.
    pub last_names: Vec<String>,
}

/// First names, by sex.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawFirstNames {
    /// Female first names.
    pub female: Vec<String>,
    /// Male first names.
    pub male: Vec<String>,
}

/// `localization/<language>.json`: texts by localization key (`docs/DATA_FORMAT.md` § 8).
pub type RawLocalization = BTreeMap<String, String>;

/// A generated JSON Schema: file name in `schemas/` and pretty-printed content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaFile {
    /// File name (`room.schema.json`).
    pub name: &'static str,
    /// Content, pretty-printed JSON ending with a newline.
    pub content: String,
}

/// Generates the JSON Schema of every pack file type, in a fixed order.
///
/// # Errors
/// Returns a `serde_json` error if a schema cannot be printed.
pub fn schemas() -> Result<Vec<SchemaFile>, serde_json::Error> {
    let schemas = [
        ("pack.schema.json", schemars::schema_for!(RawPack)),
        (
            "resources.schema.json",
            schemars::schema_for!(RawResourcesFile),
        ),
        (
            "aptitudes.schema.json",
            schemars::schema_for!(RawAptitudesFile),
        ),
        ("room.schema.json", schemars::schema_for!(RawRoom)),
        ("incident.schema.json", schemars::schema_for!(RawIncident)),
        ("names.schema.json", schemars::schema_for!(RawNames)),
        (
            "localization.schema.json",
            schemars::schema_for!(RawLocalization),
        ),
    ];
    schemas
        .into_iter()
        .map(|(name, schema)| {
            let mut content = serde_json::to_string_pretty(&schema)?;
            content.push('\n');
            Ok(SchemaFile { name, content })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL_ROOM: &str = r#"{
        "id": "hall", "name_key": "room.hall.name", "description_key": "room.hall.description",
        "category": "special", "residents_per_module": 2,
        "sprites": { "1": ["a.png"], "2": ["b.png"], "3": ["c.png"] }
    }"#;

    #[test]
    fn decimal_keeps_its_text() {
        let value: RawDecimal = serde_json::from_str("0.40").unwrap();
        assert_eq!(value.as_text(), "0.40");
        let value: RawDecimal = serde_json::from_str("1.5").unwrap();
        assert_eq!(value.as_text(), "1.5");
    }

    #[test]
    fn decimal_refuses_a_string() {
        assert!(serde_json::from_str::<RawDecimal>("\"0.4\"").is_err());
    }

    #[test]
    fn room_defaults_are_applied() {
        let room: RawRoom = serde_json::from_str(MINIMAL_ROOM).unwrap();
        assert_eq!(room.unlock_population, 0);
        assert!(room.mergeable);
        assert!(room.destructible);
        assert_eq!(room.build_cost_base, 0);
        assert_eq!(room.upgrade_cost, vec![0, 0, 0]);
        assert_eq!(room.power_per_hour, vec![0, 0, 0]);
        assert_eq!(room.aptitude, None);
        assert_eq!(room.production, None);
        assert_eq!(room.rush_incidents, Vec::new());
    }

    #[test]
    fn unknown_field_is_refused() {
        let text = MINIMAL_ROOM.replacen("\"id\"", "\"colour\": 1, \"id\"", 1);
        let error = serde_json::from_str::<RawRoom>(&text).unwrap_err();
        assert!(
            error.to_string().contains("unknown field `colour`"),
            "{error}"
        );
    }

    #[test]
    fn unknown_category_is_refused() {
        let text = MINIMAL_ROOM.replace("\"special\"", "\"garden\"");
        assert!(serde_json::from_str::<RawRoom>(&text).is_err());
    }

    #[test]
    fn resource_defaults_are_applied() {
        let text = r#"{ "resources": [ { "id": "ore", "name_key": "k", "icon": "i.png" } ] }"#;
        let file: RawResourcesFile = serde_json::from_str(text).unwrap();
        assert_eq!(file.resources[0].base_capacity, None);
        assert!(file.resources[0].shown_in_hud);
    }

    #[test]
    fn every_file_type_has_a_schema() {
        let names: Vec<_> = schemas().unwrap().iter().map(|s| s.name).collect();
        assert_eq!(
            names,
            [
                "pack.schema.json",
                "resources.schema.json",
                "aptitudes.schema.json",
                "room.schema.json",
                "incident.schema.json",
                "names.schema.json",
                "localization.schema.json",
            ]
        );
    }

    #[test]
    fn schema_refuses_unknown_fields() {
        let room = schemas()
            .unwrap()
            .into_iter()
            .find(|s| s.name == "room.schema.json");
        let value: serde_json::Value = serde_json::from_str(&room.unwrap().content).unwrap();
        assert_eq!(
            value["additionalProperties"],
            serde_json::Value::Bool(false)
        );
    }
}
