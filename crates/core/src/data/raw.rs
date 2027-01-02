//! Raw deserialization structures: the JSON format of the pack files (`docs/DATA_FORMAT.md`).
//!
//! One structure per file type. Unknown fields are refused. Values are kept as written
//! (units, seconds, fractions, identifiers without prefix): the loader converts them.
//! The JSON Schemas of `schemas/` are generated from these structures ([`schemas`]).

use std::collections::BTreeMap;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer};

use super::defs::WorkGesture;

mod equipment;
mod extras;
mod life;
mod outside;
mod progress;
mod quests;
mod rules;

pub use equipment::{
    RawCraftKind, RawCrafting, RawEquipmentRules, RawIngredient, RawItem, RawItemKind, RawOutfit,
    RawRecipe, RawTheme, RawWeapon,
};
pub use extras::{
    RawCrate, RawCratesRules, RawDoor, RawGuarantee, RawPet, RawPetBonus, RawRobot,
    RawRobotExplore, RawRobotsRules,
};
pub use life::{RawRarities, RawRarity, RawRecruitment, RawTraining};
pub use outside::{
    RawEncounterWeights, RawEnemy, RawEventEffect, RawEventEffectType, RawExploration,
    RawExplorationEnemy, RawExplorationEvent, RawFindTable, RawJournal, RawJournalEntries,
    RawLootEntry, RawLootTable, RawLootType,
};
pub use progress::{
    RawGift, RawMode, RawModes, RawObjective, RawObjectiveKind, RawObjectivesRules, RawReward,
    RawSeason, RawVisitor,
};
pub use quests::{
    RawAccelerator, RawCheck, RawDialogue, RawDialogueOption, RawEnemyCount, RawLocation,
    RawOutside, RawQuest, RawQuestEffect, RawQuestEffectType, RawQuestOffice, RawQuestRoom,
    RawQuests, RawRequires, RawRewards,
};
pub use rules::{
    RawFamily, RawHealing, RawInfestation, RawProgression, RawRecruitmentRules, RawRevive, RawRisk,
    RawRiskWeights, RawRules,
};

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
    /// Appearances (R.26).
    #[serde(default)]
    pub appearance: Option<String>,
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
    /// Rarities file (phase 2).
    #[serde(default)]
    pub rarities: Option<String>,
    /// Directory of the item files (phase 3).
    #[serde(default)]
    pub items: Option<String>,
    /// Directory of the recipe files (phase 3).
    #[serde(default)]
    pub recipes: Option<String>,
    /// Directory of the theme files (phase 3).
    #[serde(default)]
    pub themes: Option<String>,
    /// Directory of the enemy files (phase 4).
    #[serde(default)]
    pub enemies: Option<String>,
    /// Directory of the loot tables (phase 4).
    #[serde(default)]
    pub loot_tables: Option<String>,
    /// Exploration file (phase 4).
    #[serde(default)]
    pub exploration: Option<String>,
    /// Journal file (phase 4).
    #[serde(default)]
    pub journal: Option<String>,
    /// Directory of the location files (phase 4).
    #[serde(default)]
    pub locations: Option<String>,
    /// Directory of the quest files (phase 4).
    #[serde(default)]
    pub quests: Option<String>,
    /// Directory of the robot files (phase 5).
    #[serde(default)]
    pub robots: Option<String>,
    /// Directory of the crate files (phase 5).
    #[serde(default)]
    pub crates: Option<String>,
    /// Directory of the objective files (phase 5).
    #[serde(default)]
    pub objectives: Option<String>,
    /// Modes file (phase 5).
    #[serde(default)]
    pub modes: Option<String>,
    /// Directory of the season files (phase 5).
    #[serde(default)]
    pub seasons: Option<String>,
    /// Directory of the files of the legendary residents (§ 16.4).
    #[serde(default)]
    pub residents: Option<String>,
}

/// `resources.json` (`docs/DATA_FORMAT.md` § 3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawResourcesFile {
    /// Resources defined by the pack.
    pub resources: Vec<RawResource>,
    /// Groups of the top bar defined by the pack; any pack can add some.
    #[serde(default)]
    pub hud_groups: Vec<RawHudGroup>,
}

/// A group of resources of the top bar.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawHudGroup {
    /// Identifier.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Place in the bar: groups are shown by increasing order, then identifier.
    #[serde(default)]
    pub order: u32,
    /// An empty limited resource of the group is shown as a shortage.
    #[serde(default)]
    pub alert_on_empty: bool,
    /// The group stands out (the currency).
    #[serde(default)]
    pub prominent: bool,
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
    /// Group of the top bar (`hud_groups`); absent or unknown: the last, unnamed group.
    #[serde(default)]
    pub hud_group: Option<String>,
    /// Place inside the group, by increasing order, then identifier.
    #[serde(default)]
    pub hud_order: u32,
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
    /// Training of an aptitude (training rooms).
    #[serde(default)]
    pub training: Option<RawTraining>,
    /// Recruitment of residents (radio).
    #[serde(default)]
    pub recruitment: Option<RawRecruitment>,
    /// Workshop (crafting rooms).
    #[serde(default)]
    pub crafting: Option<RawCrafting>,
    /// Inventory places added per module, per level.
    #[serde(default)]
    pub inventory_bonus: Option<Vec<u32>>,
    /// Weighted table of the random incidents.
    #[serde(default)]
    pub random_incidents: Vec<RawWeightedIncident>,
    /// Weighted table of the incidents of a failed rush; empty means no rush.
    #[serde(default)]
    pub rush_incidents: Vec<RawWeightedIncident>,
    /// Sprites per level (`"1"`, `"2"`, `"3"`), one per width (1, 2, 3 modules).
    pub sprites: BTreeMap<String, Vec<String>>,
    /// Most rooms of this type, a merged room counting once (phase 4).
    #[serde(default)]
    pub max_count: Option<u32>,
    /// Office of the quests (phase 4).
    #[serde(default)]
    pub quest_office: Option<RawQuestOffice>,
    /// Health of the door per level, on the entrance only (phase 5).
    #[serde(default)]
    pub door: Option<RawDoor>,
    /// Hair salon, where the appearance of the residents changes (R.26).
    #[serde(default)]
    pub salon: Option<RawSalon>,
    /// Gesture of those who work there, as shown on screen (R.52); inferred when absent.
    #[serde(default)]
    pub work_gesture: Option<WorkGesture>,
}

/// A hair salon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawSalon {
    /// Price of a change of appearance per level, in currency.
    pub cost: Vec<u32>,
}

/// `appearance.json` (`docs/DATA_FORMAT.md` § 17): what a resident can look like.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawAppearance {
    /// Hair styles, by sex.
    pub hair_styles: RawHairStyles,
    /// Colours of the hair, `#rrggbb`.
    pub hair_colors: Vec<String>,
    /// Colours of the clothes, `#rrggbb`.
    pub outfit_colors: Vec<String>,
}

/// Hair styles, by sex.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawHairStyles {
    /// Styles of the women.
    pub female: Vec<RawHairStyle>,
    /// Styles of the men.
    pub male: Vec<RawHairStyle>,
}

/// One hair style; the display draws the shape of its identifier.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawHairStyle {
    /// Identifier of the shape, `snake_case`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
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
    /// Other resources produced by the same cycle (§ 16.5).
    #[serde(default)]
    pub extra_outputs: Vec<RawExtraOutput>,
}

/// One more resource of a production (`docs/DATA_FORMAT.md` § 16.5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawExtraOutput {
    /// Produced resource.
    pub resource: String,
    /// Quantity per cycle and per module, per level.
    pub output: Vec<u32>,
}

/// Storage capacity added by a room.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawStorageBonus {
    /// Resources whose capacity grows.
    pub resources: Vec<String>,
    /// Capacity added per module, per level.
    pub amount: Vec<u32>,
    /// Resources whose capacity grows by amounts of their own: resource to capacity added
    /// per module, per level. Added to `amount` for a resource also listed in `resources`.
    #[serde(default)]
    pub extra_amounts: BTreeMap<String, Vec<u32>>,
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
    /// Quantity stolen per second (`invader`).
    #[serde(default)]
    pub steal_per_second: u32,
    /// Resource stolen (`invader`); absent or `null`: the currency.
    #[serde(default)]
    pub steal_resource: Option<String>,
    /// Vermin that appear by position (`room`; GAME_RULES § 13.3).
    #[serde(default)]
    pub spawn: Option<RawSpawn>,
    /// Visual effect asset.
    #[serde(default)]
    pub effect: Option<String>,
    /// Sound asset.
    #[serde(default)]
    pub sound: Option<String>,
}

/// `spawn` of an incident (`docs/DATA_FORMAT.md` § 16.3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawSpawn {
    /// Rooms preferred.
    #[serde(rename = "where")]
    pub place: RawSpawnPlace,
    /// Weight of a preferred room, against 1 for the others.
    pub weight: u32,
}

/// Rooms preferred by vermin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawSpawnPlace {
    /// The outermost rooms of a floor.
    Edge,
    /// The rooms of the deepest floor.
    Deep,
}

/// `residents/<id>.json`: a legendary resident (`docs/DATA_FORMAT.md` § 16.4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawLegend {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// First name, a proper noun.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
    /// Sex.
    pub sex: RawSex,
    /// Localization key of the biography.
    pub description_key: String,
    /// Base value of every aptitude.
    pub aptitudes: BTreeMap<String, u32>,
}

/// Sex of a legendary resident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawSex {
    /// Woman.
    Female,
    /// Man.
    Male,
}

/// `names.json` (`docs/DATA_FORMAT.md` § 7).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawNames {
    /// First names, by sex.
    pub first_names: RawFirstNames,
    /// Last names.
    pub last_names: Vec<String>,
    /// Names proposed for a new shelter (GAME_RULES § 14.1).
    #[serde(default)]
    pub shelter_names: Vec<String>,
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
            "appearance.schema.json",
            schemars::schema_for!(RawAppearance),
        ),
        ("rarities.schema.json", schemars::schema_for!(RawRarities)),
        ("resident.schema.json", schemars::schema_for!(RawLegend)),
        ("item.schema.json", schemars::schema_for!(RawItem)),
        ("recipe.schema.json", schemars::schema_for!(RawRecipe)),
        ("theme.schema.json", schemars::schema_for!(RawTheme)),
        ("enemy.schema.json", schemars::schema_for!(RawEnemy)),
        (
            "loot_table.schema.json",
            schemars::schema_for!(RawLootTable),
        ),
        (
            "exploration.schema.json",
            schemars::schema_for!(RawExploration),
        ),
        ("journal.schema.json", schemars::schema_for!(RawJournal)),
        ("location.schema.json", schemars::schema_for!(RawLocation)),
        ("quest.schema.json", schemars::schema_for!(RawQuest)),
        ("robot.schema.json", schemars::schema_for!(RawRobot)),
        ("crate.schema.json", schemars::schema_for!(RawCrate)),
        ("objective.schema.json", schemars::schema_for!(RawObjective)),
        ("modes.schema.json", schemars::schema_for!(RawModes)),
        ("season.schema.json", schemars::schema_for!(RawSeason)),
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
        assert_eq!(file.resources[0].hud_group, None);
        assert_eq!(file.resources[0].hud_order, 0);
        assert_eq!(file.hud_groups, Vec::new());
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
                "appearance.schema.json",
                "rarities.schema.json",
                "resident.schema.json",
                "item.schema.json",
                "recipe.schema.json",
                "theme.schema.json",
                "enemy.schema.json",
                "loot_table.schema.json",
                "exploration.schema.json",
                "journal.schema.json",
                "location.schema.json",
                "quest.schema.json",
                "robot.schema.json",
                "crate.schema.json",
                "objective.schema.json",
                "modes.schema.json",
                "season.schema.json",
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
