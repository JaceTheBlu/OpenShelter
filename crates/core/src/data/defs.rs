//! Validated definitions: the immutable content of the packs, in simulation units.
//!
//! Built by the loader from the `Raw*` structures (docs/ARCHITECTURE.md § 4.1): quantities
//! are in `Milli`, durations in `Ms`, chances in `Bp`, identifiers complete.

use std::collections::BTreeMap;
use std::fmt;

use crate::ids::ContentId;
use crate::units::{Bp, Milli, Ms};

mod equipment;
mod extras;
mod outside;
mod progress;
mod quests;

pub use equipment::{
    CraftKind, CraftingDef, EquipmentRulesDef, Ingredient, ItemData, ItemDef, ItemKind, RecipeDef,
    ThemeDef,
};
pub use extras::{
    CrateDef, CrateRulesDef, Guarantee, PetBonus, RobotDef, RobotExploreDef, RobotRulesDef,
};
pub use outside::{
    EncounterWeights, EnemyDef, EventDef, EventEffect, ExplorationDef, ExplorationEnemy, FindTable,
    JournalDef, JournalKind, LootEntry, LootKind, LootTableDef,
};
pub use progress::{
    ModeDef, ModesDef, Modifiers, MonthDay, ObjectiveDef, ObjectiveKind, ObjectiveRulesDef,
    RewardDef, SeasonDef, VisitorRulesDef,
};
pub use quests::{
    AcceleratorDef, CheckDef, DialogueDef, DialogueOption, EnemyCount, LocationDef,
    OutsideRulesDef, QuestDef, QuestEffect, QuestOfficeDef, QuestRequires, QuestRoomDef,
    QuestRulesDef, Rewards, RiskRulesDef,
};

/// Number of levels of a room (GAME_RULES § 1.5).
pub const LEVEL_COUNT: usize = 3;

/// One value per room level; level 1 is the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByLevel<T>([T; LEVEL_COUNT]);

impl<T> ByLevel<T> {
    /// Builds from the values of levels 1, 2 and 3.
    #[must_use]
    pub const fn new(values: [T; LEVEL_COUNT]) -> Self {
        Self(values)
    }

    /// Value of `level` (1 to 3), or `None` for another level.
    #[must_use]
    pub fn get(&self, level: u8) -> Option<&T> {
        let index = usize::from(level).checked_sub(1)?;
        self.0.get(index)
    }

    /// Values of levels 1, 2 and 3, in order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter()
    }
}

/// Semantic version of a pack (`MAJOR.MINOR.PATCH`), ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PackVersion {
    /// Major version.
    pub major: u64,
    /// Minor version.
    pub minor: u64,
    /// Patch version.
    pub patch: u64,
}

impl PackVersion {
    /// Reads `MAJOR.MINOR.PATCH` (three runs of ASCII digits); `None` otherwise.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|part| {
            let is_digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            if is_digits { part.parse().ok() } else { None }
        });
        let version = Self {
            major: parts.next()??,
            minor: parts.next()??,
            patch: parts.next()??,
        };
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for PackVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// A loaded pack (manifest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackDef {
    /// Identifier.
    pub id: String,
    /// Directory of the pack, relative to the packs directory (its asset paths are relative
    /// to it). By convention it is the identifier, but nothing requires it.
    pub dir: String,
    /// Version.
    pub version: PackVersion,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Authors.
    pub authors: Vec<String>,
    /// SPDX license identifier.
    pub license: String,
    /// Required packs.
    pub depends_on: Vec<PackDependency>,
}

/// A pack required by another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackDependency {
    /// Identifier of the required pack.
    pub id: String,
    /// Minimum version.
    pub min_version: PackVersion,
}

/// Global parameters of the game (`rules` of `pack.json`, GAME_RULES § 5 and § 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulesDef {
    /// Currency at the start of a game.
    pub starting_cells: Milli,
    /// Residents at the start of a game.
    pub starting_population: u32,
    /// Population capacity without any housing room.
    pub starting_population_capacity: u32,
    /// Highest population capacity; `None`: no limit.
    pub max_population: Option<u32>,
    /// Stock of each resource at the start of a game.
    pub starting_stock: BTreeMap<ContentId, Milli>,
    /// Resource used as currency.
    pub currency: ContentId,
    /// Resource eaten by the residents.
    pub food_resource: ContentId,
    /// Resource drunk by the residents.
    pub water_resource: ContentId,
    /// Resource consumed by the rooms.
    pub power_resource: ContentId,
    /// Aptitude of the luck rules (collection bonus, rush); `None`: no luck at all.
    pub fortune_aptitude: Option<ContentId>,
    /// Food eaten by each resident per hour.
    pub food_per_resident_per_hour: Milli,
    /// Water drunk by each resident per hour.
    pub water_per_resident_per_hour: Milli,
    /// Health lost per hour when food is at 0, in milli-points.
    pub starvation_damage_per_hour: Milli,
    /// Radiation gained per hour when water is at 0, in milli-points.
    pub dehydration_rad_per_hour: Milli,
    /// Maximum health of a new resident, in milli-points.
    pub base_max_health: Milli,
    /// Health regained per hour, in milli-points.
    pub regen_per_hour: Milli,
    /// Cost of an elevator.
    pub elevator_cost: Milli,
    /// Share of the build cost refunded on destruction.
    pub refund: Bp,
    /// Cap of the offline progression.
    pub max_offline: Ms,
    /// Experience gained by each resident at a collection.
    pub xp_per_collect: u32,
    /// Experience gained by each resident at a successful rush.
    pub xp_per_rush: u32,
    /// Currency gained per room level at a successful rush.
    pub rush_success_cells: Milli,
    /// Base failure chance of a rush.
    pub rush_base_fail: Bp,
    /// Failure chance added by each recent rush.
    pub rush_heat_fail: Bp,
    /// Failure chance removed by each point of average fortune.
    pub rush_fortune_reduction: Bp,
    /// Window during which a rush counts as recent.
    pub rush_heat_window: Ms,
    /// Interval between two random incident checks.
    pub incident_check_interval: Ms,
    /// Chance of a random incident at each check.
    pub incident_chance: Bp,
    /// Time without random incident at the start of a game.
    pub incident_grace: Ms,
    /// Interval between two raid checks.
    pub raid_check_interval: Ms,
    /// Vermin appearing by position; `None`: none.
    pub infestation: Option<InfestationRules>,
    /// Chance of a raid at each check.
    pub raid_chance: Bp,
    /// Population needed for raids.
    pub raid_min_population: u32,
    /// Health of the entrance door, in milli-points.
    pub door_health: Milli,
    /// Number of columns of the grid.
    pub grid_columns: u8,
    /// Number of floors of the grid.
    pub grid_floors: u8,
    /// Levels (GAME_RULES § 9.1); `None`: no levels.
    pub progression: Option<ProgressionDef>,
    /// Couples and children (§ 9.4); `None`: none.
    pub family: Option<FamilyDef>,
    /// Radio and wanderers (§ 9.5 and § 9.6); `None`: no wanderers.
    pub recruitment: Option<RecruitmentRulesDef>,
    /// Medkits and anti-rad (§ 9.7); `None`: no healing.
    pub healing: Option<HealingDef>,
    /// Revival (§ 9.8); `None`: death is final.
    pub revive: Option<ReviveDef>,
    /// Items and inventory (§ 10); `None`: no items.
    pub equipment: Option<EquipmentRulesDef>,
    /// Exploration (§ 11); `None`: no expedition.
    pub outside: Option<OutsideRulesDef>,
    /// Quests (§ 11.7); `None`: no quest.
    pub quests: Option<QuestRulesDef>,
    /// Accelerator (§ 11.9); `None`: nothing can be accelerated.
    pub accelerator: Option<AcceleratorDef>,
    /// Service robots (§ 12.2); `None`: none.
    pub robots: Option<RobotRulesDef>,
    /// Crates (§ 12.3); `None`: none.
    pub crates: Option<CrateRulesDef>,
    /// Objectives (§ 12.4); `None`: none.
    pub objectives: Option<ObjectiveRulesDef>,
    /// Rare visitor (§ 12.6); `None`: none.
    pub visitor: Option<VisitorRulesDef>,
    /// Warning before a departure (§ 11.13); `None`: none.
    pub risk: Option<RiskRulesDef>,
}

/// `rules.progression` (GAME_RULES § 9.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressionDef {
    /// Highest level.
    pub max_level: u8,
    /// Aptitude of the health gained per level.
    pub health_aptitude: ContentId,
    /// Health gained per level, in milli-points.
    pub health_per_level_base: Milli,
    /// Health gained per level and per point of the aptitude, in milli-points.
    pub health_per_level_per_aptitude: Milli,
    /// Total experience of each level, `seuil(n)` at index `n - 1` (`max_level` values).
    pub thresholds: Vec<u32>,
}

impl ProgressionDef {
    /// Total experience needed to reach `level` (1 to `max_level`); `None` otherwise.
    #[must_use]
    pub fn threshold(&self, level: u8) -> Option<u32> {
        let index = usize::from(level).checked_sub(1)?;
        self.thresholds.get(index).copied()
    }
}

/// `rules.family` (GAME_RULES § 9.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyDef {
    /// Aptitude of the courtship.
    pub courtship_aptitude: ContentId,
    /// Speed of a courtship per second.
    pub courtship_base: Bp,
    /// Speed added per second and per point of the aptitude of the two.
    pub courtship_per_aptitude: Bp,
    /// Duration of the bond of a couple.
    pub couple_bond: Ms,
    /// Duration of a pregnancy.
    pub pregnancy: Ms,
    /// Duration of the childhood.
    pub childhood: Ms,
}

/// `rules.recruitment` (GAME_RULES § 9.5 and § 9.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecruitmentRulesDef {
    /// Period of the wanderer check.
    pub wanderer_check_interval: Ms,
    /// Chance of a wanderer at each check.
    pub wanderer_chance: Bp,
    /// Weight of each rarity for the radio.
    pub radio_rarity: BTreeMap<ContentId, u32>,
    /// Weight of each rarity for the wanderers.
    pub wanderer_rarity: BTreeMap<ContentId, u32>,
    /// Cap of the morale bonus of the radios.
    pub radio_morale_cap: u32,
}

/// `rules.healing` (GAME_RULES § 9.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealingDef {
    /// Resource consumed by a medkit.
    pub medkit_resource: ContentId,
    /// Resource consumed by an anti-rad.
    pub antirad_resource: ContentId,
    /// Share of the maximum health healed by a medkit.
    pub medkit_heal: Bp,
    /// Share of the maximum health removed from the radiation by an anti-rad.
    pub antirad_remove: Bp,
}

/// `rules.revive` (GAME_RULES § 9.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviveDef {
    /// Cost at level 1.
    pub cost_base: Milli,
    /// Cost added per level above 1.
    pub cost_per_level: Milli,
}

/// A rarity of the residents (`rarities.json`, GAME_RULES § 9.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RarityDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Rank, 0 for the most common.
    pub rank: u32,
    /// Display color `#rrggbb`.
    pub color: String,
    /// Lowest base aptitude drawn.
    pub aptitude_min: u32,
    /// Highest base aptitude drawn.
    pub aptitude_max: u32,
    /// Currency earned by selling an item of this rarity; 0: not sellable (§ 13.1).
    pub sell_value: Milli,
    /// Weights of the rarity of a child whose best parent has this rarity.
    pub child_weights: BTreeMap<ContentId, u32>,
}

/// A resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Icon, relative to its pack.
    pub icon: String,
    /// Capacity without storage room; `None` means unlimited.
    pub base_capacity: Option<Milli>,
    /// Shown in the top bar.
    pub shown_in_hud: bool,
    /// Group of the top bar, always a defined one; `None`: ungrouped.
    pub hud_group: Option<ContentId>,
    /// Place inside the group.
    pub hud_order: u32,
}

/// A group of resources of the top bar. Display data only: no system reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudGroupDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Place in the bar.
    pub order: u32,
    /// An empty limited resource of the group is shown as a shortage.
    pub alert_on_empty: bool,
    /// The group stands out.
    pub prominent: bool,
}

/// An aptitude.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AptitudeDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the full name.
    pub name_key: String,
    /// Localization key of the abbreviation.
    pub short_key: String,
    /// Icon, relative to its pack.
    pub icon: String,
}

/// Bounds of the aptitude values (`aptitudes.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AptitudeBounds {
    /// Lowest base value.
    pub base_min: u32,
    /// Highest base value.
    pub base_max: u32,
    /// Highest equipment bonus.
    pub bonus_max: u32,
}

/// Category of a room type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoomCategory {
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

/// Gesture of those who work in a room, as shown on screen (display only, no rule reads it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkGesture {
    /// Turns a crank.
    Crank,
    /// Turns a valve wheel.
    Valve,
    /// Hammers on an anvil.
    Hammer,
    /// Stirs a pot.
    Stir,
    /// Sews.
    Sew,
    /// Paints.
    Paint,
    /// Reads papers.
    Read,
    /// Speaks into a microphone.
    Broadcast,
    /// Mixes a flask.
    Mix,
    /// Cuts with scissors.
    Snip,
    /// Lifts weights.
    Lift,
    /// Watches with a spyglass.
    Watch,
    /// Throws darts.
    Throw,
    /// Plays cards.
    Cards,
    /// Talks.
    Talk,
    /// Runs on the spot.
    Run,
    /// Waters and tends plants.
    Tend,
}

impl WorkGesture {
    /// Name of the gesture, as written in the packs.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Crank => "crank",
            Self::Valve => "valve",
            Self::Hammer => "hammer",
            Self::Stir => "stir",
            Self::Sew => "sew",
            Self::Paint => "paint",
            Self::Read => "read",
            Self::Broadcast => "broadcast",
            Self::Mix => "mix",
            Self::Snip => "snip",
            Self::Lift => "lift",
            Self::Watch => "watch",
            Self::Throw => "throw",
            Self::Cards => "cards",
            Self::Talk => "talk",
            Self::Run => "run",
            Self::Tend => "tend",
        }
    }
}

/// A room type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Category.
    pub category: RoomCategory,
    /// Highest population reached needed to build it.
    pub unlock_population: u32,
    /// Can merge with an adjacent room of the same type and level.
    pub mergeable: bool,
    /// Gesture shown by those who work there; `None` lets the display infer it.
    pub work_gesture: Option<WorkGesture>,
    /// Can be destroyed.
    pub destructible: bool,
    /// Residents per module.
    pub residents_per_module: u32,
    /// Build cost of the first room of this type.
    pub build_cost_base: Milli,
    /// Build cost added by each existing module of this type.
    pub build_cost_step: Milli,
    /// Cost per module to reach each level.
    pub upgrade_cost: ByLevel<Milli>,
    /// Power consumed per module and per hour.
    pub power_per_hour: ByLevel<Milli>,
    /// Main aptitude.
    pub aptitude: Option<ContentId>,
    /// Production, for production rooms.
    pub production: Option<ProductionDef>,
    /// Storage capacity added per module.
    pub storage_bonus: Option<StorageBonusDef>,
    /// Population capacity added per module.
    pub population_bonus: Option<ByLevel<u32>>,
    /// Training of the main aptitude, for training rooms (GAME_RULES § 9.3).
    pub training: Option<TrainingDef>,
    /// Recruitment of residents, for radios (GAME_RULES § 9.5).
    pub recruitment: Option<RoomRecruitmentDef>,
    /// Workshop, for crafting rooms (GAME_RULES § 10.5).
    pub crafting: Option<CraftingDef>,
    /// Inventory places added per module (§ 10.2).
    pub inventory_bonus: Option<ByLevel<u32>>,
    /// Weighted table of the random incidents.
    pub random_incidents: Vec<WeightedIncident>,
    /// Weighted table of the incidents of a failed rush; empty means no rush.
    pub rush_incidents: Vec<WeightedIncident>,
    /// Sprites, relative to their pack: per level, one per width (1 to 3 modules).
    pub sprites: ByLevel<Vec<String>>,
    /// Most rooms of this type (§ 11.7); `None`: no limit.
    pub max_count: Option<u32>,
    /// Office of the quests.
    pub quest_office: Option<QuestOfficeDef>,
    /// Health of the door per level, for the entrance (GAME_RULES § 12.7).
    pub door: Option<ByLevel<Milli>>,
    /// Hair salon (§ 14.2).
    pub salon: Option<SalonDef>,
}

/// Production of a room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionDef {
    /// Produced resource.
    pub resource: ContentId,
    /// Quantity per cycle and per module.
    pub output: ByLevel<Milli>,
    /// Base duration of a cycle.
    pub base_cycle: ByLevel<Ms>,
    /// Weight of the aptitude in the cycle formula.
    pub aptitude_weight: u32,
    /// Bonus currency possibly won at a collection.
    pub bonus_cells: ByLevel<Milli>,
    /// Other resources produced by the same cycle, each different from `resource`.
    pub extra_outputs: Vec<ExtraOutput>,
}

/// One more resource of a production.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraOutput {
    /// Produced resource.
    pub resource: ContentId,
    /// Quantity per cycle and per module.
    pub output: ByLevel<Milli>,
}

impl ProductionDef {
    /// Quantity per cycle and per module of `resource`, if the room produces it.
    #[must_use]
    pub fn output_of(&self, resource: &ContentId) -> Option<&ByLevel<Milli>> {
        if &self.resource == resource {
            return Some(&self.output);
        }
        let extra = self.extra_outputs.iter().find(|e| &e.resource == resource);
        extra.map(|extra| &extra.output)
    }
}

/// Training of a room (GAME_RULES § 9.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainingDef {
    /// Time per point of aptitude and per point of the current value.
    pub time_per_point: ByLevel<Ms>,
}

/// Recruitment of a room (GAME_RULES § 9.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomRecruitmentDef {
    /// Base duration of a recruitment cycle.
    pub base_cycle: ByLevel<Ms>,
    /// Weight of the aptitude in the cycle formula.
    pub aptitude_weight: u32,
    /// Target morale added per module.
    pub morale_bonus: ByLevel<u32>,
}

/// Storage capacity added by a room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageBonusDef {
    /// Resources whose capacity grows.
    pub resources: Vec<ContentId>,
    /// Capacity added per module.
    pub amount: ByLevel<Milli>,
    /// Resources with amounts of their own, added per module.
    pub extra_amounts: BTreeMap<ContentId, ByLevel<Milli>>,
}

/// An entry of a weighted incident table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeightedIncident {
    /// Incident type.
    pub incident: ContentId,
    /// Weight in the table.
    pub weight: u32,
}

/// Kind of an incident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IncidentKind {
    /// Stays in its room and spreads.
    Room,
    /// Enters through the entrance and moves.
    Invader,
}

/// An incident type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncidentDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Kind.
    pub kind: IncidentKind,
    /// Health per room module, in milli-points.
    pub health: Milli,
    /// Damage per second to each resident present, in milli-points.
    pub damage_per_second: Milli,
    /// Aptitude that raises the damage dealt to the incident.
    pub resolve_aptitude: ContentId,
    /// Delay before spreading; `None` means no spreading.
    pub spread_after: Option<Ms>,
    /// Delay before moving to the next room.
    pub move_after: Option<Ms>,
    /// Pauses the production of the room.
    pub blocks_production: bool,
    /// Population needed to appear at random.
    pub min_population: u32,
    /// Experience gained by each resident present at the resolution.
    pub xp_reward: u32,
    /// Quantity stolen per second.
    pub steal_per_second: Milli,
    /// Resource stolen; `None`: the currency.
    pub steal_resource: Option<ContentId>,
    /// Vermin: the rooms preferred (§ 13.3).
    pub spawn: Option<SpawnDef>,
    /// Visual effect asset, relative to its pack.
    pub effect: Option<String>,
    /// Sound asset, relative to its pack.
    pub sound: Option<String>,
}

/// Where vermin prefer to appear (GAME_RULES § 13.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpawnDef {
    /// Rooms preferred.
    pub place: SpawnPlace,
    /// Weight of a preferred room, against 1 for the others.
    pub weight: u32,
}

/// Rooms preferred by vermin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnPlace {
    /// The outermost rooms of a floor.
    Edge,
    /// The rooms of the deepest floor.
    Deep,
}

/// The check of the vermin (GAME_RULES § 13.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfestationRules {
    /// Time between two checks.
    pub check_interval: Ms,
    /// Chance of vermin at each check.
    pub chance: Bp,
}

/// A legendary resident (GAME_RULES § 13.4): unique, of the highest rarity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegendDef {
    /// Identifier.
    pub id: ContentId,
    /// First name.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
    /// Sex.
    pub sex: crate::model::Sex,
    /// Localization key of the biography.
    pub description_key: String,
    /// Base value of every aptitude.
    pub aptitudes: std::collections::BTreeMap<ContentId, u32>,
}

/// A hair salon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalonDef {
    /// Price of a change of appearance per level.
    pub cost: ByLevel<Milli>,
}

/// What a resident can look like (GAME_RULES § 14.2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppearanceDef {
    /// Hair styles of the women.
    pub female_styles: Vec<HairStyleDef>,
    /// Hair styles of the men.
    pub male_styles: Vec<HairStyleDef>,
    /// Colours of the hair, `#rrggbb`.
    pub hair_colors: Vec<String>,
    /// Colours of the clothes, `#rrggbb`.
    pub outfit_colors: Vec<String>,
}

impl AppearanceDef {
    /// Hair styles of `sex`.
    #[must_use]
    pub fn hair_styles(&self, sex: crate::model::Sex) -> &[HairStyleDef] {
        match sex {
            crate::model::Sex::Female => &self.female_styles,
            crate::model::Sex::Male => &self.male_styles,
        }
    }
}

/// One hair style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HairStyleDef {
    /// Identifier of the shape drawn.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
}

/// Names of the residents, from every loaded pack in load order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NamePool {
    /// Female first names.
    pub female: Vec<String>,
    /// Male first names.
    pub male: Vec<String>,
    /// Last names.
    pub last: Vec<String>,
    /// Names proposed for a new shelter.
    pub shelters: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_level_is_read_from_level_one() {
        let values = ByLevel::new([10, 13, 16]);
        assert_eq!(values.get(1), Some(&10));
        assert_eq!(values.get(3), Some(&16));
        assert_eq!(values.get(0), None);
        assert_eq!(values.get(4), None);
        assert_eq!(values.iter().copied().collect::<Vec<_>>(), [10, 13, 16]);
    }

    #[test]
    fn version_is_parsed_and_ordered() {
        let v010 = PackVersion::parse("0.1.0").unwrap();
        let v0100 = PackVersion::parse("0.10.0").unwrap();
        assert!(v010 < v0100);
        assert_eq!(v0100.to_string(), "0.10.0");
    }

    #[test]
    fn invalid_versions_are_refused() {
        for text in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.x.3",
            "1..3",
            "1.2.3-beta",
            "+1.2.3",
        ] {
            assert_eq!(PackVersion::parse(text), None, "{text}");
        }
    }
}
