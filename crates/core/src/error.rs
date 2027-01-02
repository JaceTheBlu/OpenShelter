//! Error types of the core, derived with `thiserror` (docs/CONVENTIONS.md § 3.4).

use thiserror::Error;

/// Error while reading a decimal number from its JSON text (GAME_RULES § 0).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DecimalError {
    /// The text is not a plain decimal number (`12`, `-3`, `0.15`).
    #[error("`{text}` is not a plain decimal number")]
    InvalidSyntax {
        /// Text that was read.
        text: String,
    },
    /// The number has more decimal places than the unit allows.
    #[error("`{text}` has more than {max} decimal places")]
    TooManyDecimals {
        /// Text that was read.
        text: String,
        /// Number of decimal places allowed by the unit.
        max: u32,
    },
    /// The number is negative where only non-negative values make sense.
    #[error("`{text}` is negative")]
    Negative {
        /// Text that was read.
        text: String,
    },
    /// The number does not fit in the unit.
    #[error("`{text}` is out of range")]
    OutOfRange {
        /// Text that was read.
        text: String,
    },
}

/// Error while reading a content identifier (docs/CONVENTIONS.md § 2.4).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IdError {
    /// The identifier does not have the `pack_id:thing_id` shape.
    #[error("`{text}` is not of the form `pack_id:thing_id`")]
    InvalidFormat {
        /// Text that was read.
        text: String,
    },
    /// The pack part is not `[a-z][a-z0-9_]*` with 3 to 32 characters.
    #[error("`{text}` is not a valid pack identifier")]
    InvalidPackId {
        /// Pack part that was read.
        text: String,
    },
    /// The thing part is not `snake_case` ASCII (`[a-z][a-z0-9_]*`).
    #[error("`{text}` is not a valid content identifier")]
    InvalidThingId {
        /// Thing part that was read.
        text: String,
    },
}

/// A problem found while loading the packs: where it is, and what it is.
///
/// Loading collects every problem before giving up (docs/ARCHITECTURE.md § 4.1).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{file}: {field}: {kind}")]
pub struct DataError {
    /// File, relative to the packs directory, with `/` separators (`base/rooms/generator.json`).
    pub file: String,
    /// Path of the field in the file (`production.output`); `-` for the whole file.
    pub field: String,
    /// What is wrong.
    pub kind: DataErrorKind,
}

/// What is wrong in a pack (`docs/DATA_FORMAT.md`).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DataErrorKind {
    /// A file or directory cannot be read.
    #[error("cannot be read: {message}")]
    Unreadable {
        /// Message of the system.
        message: String,
    },
    /// The file is not valid JSON or does not match its format (unknown field, wrong type…).
    #[error("invalid format: {message}")]
    InvalidJson {
        /// Message of the JSON reader, with line and column.
        message: String,
    },
    /// A name of shelter, of a pack or given to a new game, is not valid (§ 14.1).
    #[error("`{name}` is not a valid name of shelter")]
    InvalidShelterName {
        /// The name that was read.
        name: String,
    },
    /// Two hair styles of a list have the same identifier.
    #[error("hair style `{id}` is listed twice")]
    DuplicateStyle {
        /// Identifier of the style.
        id: String,
    },
    /// A directory of the packs directory has no `pack.json`.
    #[error("no pack.json manifest")]
    MissingManifest,
    /// The pack is written for another version of the format.
    #[error("schema_version {found} is not supported (expected {supported})")]
    UnsupportedSchemaVersion {
        /// Version of the pack.
        found: u32,
        /// Version supported by the engine.
        supported: u32,
    },
    /// The pack identifier is not `[a-z][a-z0-9_]{2,31}`.
    #[error("`{id}` is not a valid pack identifier")]
    InvalidPackId {
        /// Identifier read.
        id: String,
    },
    /// A version is not `MAJOR.MINOR.PATCH`.
    #[error("`{version}` is not a MAJOR.MINOR.PATCH version")]
    InvalidVersion {
        /// Version read.
        version: String,
    },
    /// Two packs have the same identifier.
    #[error("pack `{id}` is defined twice")]
    DuplicatePack {
        /// Pack identifier.
        id: String,
    },
    /// A required pack is not loaded.
    #[error("required pack `{id}` is not loaded")]
    MissingDependency {
        /// Identifier of the required pack.
        id: String,
    },
    /// A required pack is older than the minimum version.
    #[error("pack `{id}` {found} is older than the required {required}")]
    DependencyTooOld {
        /// Identifier of the required pack.
        id: String,
        /// Minimum version.
        required: String,
        /// Loaded version.
        found: String,
    },
    /// Packs depend on each other in a cycle.
    #[error("dependency cycle between packs {}", packs.join(", "))]
    DependencyCycle {
        /// Packs of the cycle, sorted.
        packs: Vec<String>,
    },
    /// A content identifier is invalid.
    #[error(transparent)]
    InvalidId(#[from] IdError),
    /// A decimal number is invalid.
    #[error(transparent)]
    InvalidDecimal(#[from] DecimalError),
    /// A "per level" array does not have one value per level.
    #[error("expected {expected} values (one per level), found {found}")]
    WrongLevelCount {
        /// Number of levels.
        expected: usize,
        /// Number of values read.
        found: usize,
    },
    /// A value does not fit in its type.
    #[error("{value} is out of range (maximum {max})")]
    OutOfRange {
        /// Value read.
        value: u64,
        /// Largest accepted value.
        max: u64,
    },
    /// The population limit is below the capacity or the population of a new game.
    #[error("max_population {value} is below the starting shelter ({min})")]
    MaxPopulationTooSmall {
        /// Value read.
        value: u32,
        /// Smallest accepted value.
        min: u32,
    },
    /// The file name is not `<id>.json`.
    #[error("file name `{file_name}` does not match the identifier `{id}`")]
    FileNameMismatch {
        /// Identifier read in the file.
        id: String,
        /// File name.
        file_name: String,
    },
    /// Two definitions of the same kind have the same identifier.
    #[error("`{id}` is defined twice")]
    DuplicateId {
        /// Complete identifier.
        id: String,
    },
    /// A reference names content that no loaded pack defines.
    #[error("unknown {kind} `{id}`")]
    UnknownReference {
        /// Kind of content (`resource`, `aptitude`, `incident`).
        kind: &'static str,
        /// Complete identifier.
        id: String,
    },
    /// The `sprites` of a room do not have the expected levels and widths.
    #[error("expected {expected} sprite(s) for level `{level}`, found {found}")]
    WrongSpriteCount {
        /// Level key (`"1"`, `"2"`, `"3"`).
        level: String,
        /// Number of widths expected.
        expected: usize,
        /// Number of sprites read (0 if the level is missing).
        found: usize,
    },
    /// The `sprites` of a room have a key that is not a level.
    #[error("`{level}` is not a level (expected \"1\", \"2\" or \"3\")")]
    UnknownSpriteLevel {
        /// Key read.
        level: String,
    },
    /// The loaded packs do not define exactly one room of category `entrance`.
    #[error("expected exactly one entrance room type, found {found}")]
    EntranceCount {
        /// Number of entrance room types.
        found: usize,
    },
    /// The grid of `rules` cannot hold the entrance and the first elevator on floor 0.
    #[error(
        "a grid of {columns} × {floors} is too small (at least {min_columns} columns and \
         {min_floors} floor)"
    )]
    GridTooSmall {
        /// Columns read.
        columns: u8,
        /// Floors read.
        floors: u8,
        /// Fewest columns accepted.
        min_columns: u8,
        /// Fewest floors accepted.
        min_floors: u8,
    },
    /// No loaded pack defines `rules`.
    #[error("no loaded pack defines `rules`")]
    MissingRules,
    /// More than one loaded pack defines `rules`.
    #[error("`rules` is defined by several packs: {}", packs.join(", "))]
    MultipleRules {
        /// Packs that define `rules`.
        packs: Vec<String>,
    },
    /// `base_min` is greater than `base_max`.
    #[error("base_min {base_min} is greater than base_max {base_max}")]
    InvalidAptitudeBounds {
        /// Lowest base value.
        base_min: u32,
        /// Highest base value.
        base_max: u32,
    },
    /// Two packs give different aptitude bounds.
    #[error("aptitude bounds differ from those of pack `{pack}`")]
    ConflictingAptitudeBounds {
        /// Pack that defined the bounds first.
        pack: String,
    },
    /// A localization key is missing in English.
    #[error("localization key `{key}` is missing in `en`")]
    MissingEnglishText {
        /// Localization key.
        key: String,
    },
    /// Several packs have a `rarities.json`.
    #[error("rarities are defined by several packs: {}", packs.join(", "))]
    MultipleRarities {
        /// Packs that define rarities.
        packs: Vec<String>,
    },
    /// Two rarities have the same rank.
    #[error("rank {rank} is used twice")]
    DuplicateRank {
        /// The rank.
        rank: u32,
    },
    /// The aptitude range of a rarity is empty or outside the bounds.
    #[error("range [{min}, {max}] is not within [{base_min}, {base_max}]")]
    InvalidAptitudeRange {
        /// Lowest value of the range.
        min: u32,
        /// Highest value of the range.
        max: u32,
        /// Lowest base value of the aptitudes.
        base_min: u32,
        /// Highest base value of the aptitudes.
        base_max: u32,
    },
    /// A weighted table has no positive weight.
    #[error("at least one weight must be above 0")]
    NoWeight,
    /// A color is not `#rrggbb` in lowercase.
    #[error("`{color}` is not a #rrggbb color")]
    InvalidColor {
        /// Text read.
        color: String,
    },
    /// A room has more than one of production, training, recruitment and crafting.
    #[error("a room has at most one of production, training, recruitment and crafting")]
    ConflictingRoomFunctions,
    /// A training, recruitment or crafting room has no main aptitude.
    #[error("training, recruitment and crafting need an aptitude")]
    MissingAptitude,
    /// A duration or a level that must be at least 1 is 0.
    #[error("must be above 0")]
    ZeroValue,
    /// A legendary resident lacks an aptitude.
    #[error("a legendary resident gives every aptitude")]
    MissingAptitudeValue,
    /// A name is empty.
    #[error("must not be empty")]
    EmptyName,
    /// A production names the same resource twice.
    #[error("a production gives each resource once")]
    DuplicateOutput,
    /// A daily quest also has a delay before it can be done again.
    #[error("a daily or weekly quest has no repeat_after_hours")]
    DailyWithDelay,
    /// A quest is both of the day and of the week.
    #[error("a quest cannot be both daily and weekly")]
    DailyAndWeekly,
    /// Raiders have a `spawn` by position.
    #[error("only an incident of kind room may have a spawn")]
    InvaderWithSpawn,
    /// A room without production has a `rush_incidents` table.
    #[error("rush_incidents needs a production")]
    RushWithoutProduction,
    /// `rules.recruitment`, the items, recipes and themes need `rarities.json`.
    #[error("a rarities.json is needed")]
    MissingRarities,
    /// The experience of the highest level does not fit.
    #[error("the experience of level {max_level} is out of range")]
    XpThresholdOverflow {
        /// Highest level asked.
        max_level: u32,
    },
    /// An item of kind `weapon` or `outfit` has no block of its kind.
    #[error("a {block} item needs a `{block}` object")]
    MissingBlock {
        /// Name of the block.
        block: &'static str,
    },
    /// An item has the block of another kind.
    #[error("`{block}` is only allowed for a {block} item")]
    UnexpectedBlock {
        /// Name of the block.
        block: &'static str,
    },
    /// The lowest damage of a weapon is above the highest.
    #[error("damage [{min}, {max}] has a minimum above the maximum")]
    InvalidDamage {
        /// Lowest damage.
        min: u32,
        /// Highest damage.
        max: u32,
    },
    /// An outfit gives no bonus.
    #[error("an outfit needs at least one aptitude bonus")]
    NoBonus,
    /// A bonus of an outfit is not between 1 and `bonus_max`.
    #[error("bonus {value} is not between 1 and {max}")]
    InvalidBonus {
        /// Bonus read.
        value: u32,
        /// `bonus_max` of the aptitudes.
        max: u32,
    },
    /// A workshop makes nothing.
    #[error("`kinds` must not be empty")]
    NoCraftKind,
    /// A workshop names a kind twice.
    #[error("a kind is listed twice")]
    DuplicateCraftKind,
    /// The ranks of a workshop decrease with the level.
    #[error("`max_rank` must not decrease with the level")]
    DecreasingRanks,
    /// No rarity has this rank.
    #[error("no rarity has rank {rank}")]
    UnknownRank {
        /// The rank.
        rank: u32,
    },
    /// The result of a recipe is an item of another kind.
    #[error("the result is not an item of the kind of the recipe")]
    WrongResultKind,
    /// A recipe lists an item twice among its ingredients.
    #[error("ingredient `{id}` is listed twice")]
    DuplicateIngredient {
        /// The item.
        id: String,
    },
    /// A theme applies to no room.
    #[error("a theme needs at least one room")]
    NoThemeRoom,
    /// Items, recipes or themes without `rules.equipment`.
    #[error("items, recipes and themes need `rules.equipment`")]
    MissingEquipmentRules,
    /// Two packs define the same localization key in the same language.
    #[error("localization key `{key}` is defined twice in `{language}`")]
    DuplicateText {
        /// Language.
        language: String,
        /// Localization key.
        key: String,
    },
    /// The lowest value of a range is above the highest.
    #[error("range [{min}, {max}] has a minimum above the maximum")]
    InvalidRange {
        /// Lowest value.
        min: u32,
        /// Highest value.
        max: u32,
    },
    /// A field that the type of an entry needs is absent.
    #[error("`{field}` is needed for this type")]
    MissingField {
        /// Name of the field.
        field: &'static str,
    },
    /// A field does not belong to the type of an entry.
    #[error("`{field}` is not allowed for this type")]
    UnexpectedField {
        /// Name of the field.
        field: &'static str,
    },
    /// No item has the kind and the rarity of an `item_rarity` entry.
    #[error("no item of this kind has rarity `{rarity}`")]
    NoMatchingItem {
        /// Rarity asked for.
        rarity: String,
    },
    /// A loot entry gives the plan of a recipe that needs none.
    #[error("recipe `{recipe}` does not need a plan")]
    NotAPlanRecipe {
        /// The recipe.
        recipe: String,
    },
    /// Loot tables contain each other.
    #[error("cycle between the loot tables {}", tables.join(", "))]
    TableCycle {
        /// Tables of the cycle, sorted.
        tables: Vec<String>,
    },
    /// Loot tables are nested too deeply.
    #[error("loot tables are nested more than {max} deep")]
    TableTooDeep {
        /// Deepest nesting accepted.
        max: u32,
    },
    /// The hours of the find tables do not start at 0 or do not strictly increase.
    #[error("min_hours must start at 0 and strictly increase")]
    InvalidHourSteps,
    /// No enemy can be met from the first hour.
    #[error("at least one enemy must have a positive weight at min_hours 0")]
    NoEarlyEnemy,
    /// A list that needs at least one value is empty.
    #[error("must not be empty")]
    EmptyList,
    /// A text of the journal has a marker that the engine does not know.
    #[error("unknown marker `{marker}` in the `{language}` text")]
    UnknownMarker {
        /// Marker read, with its braces.
        marker: String,
        /// Language of the text.
        language: String,
    },
    /// Several packs have an `exploration.json`.
    #[error("exploration is defined by several packs: {}", packs.join(", "))]
    MultipleExploration {
        /// Packs that define it.
        packs: Vec<String>,
    },
    /// Quests require each other.
    #[error("cycle between the quests {}", quests.join(", "))]
    QuestCycle {
        /// Quests of the cycle and after it, sorted.
        quests: Vec<String>,
    },
    /// A quest room has neither enemy nor dialogue.
    #[error("a quest room needs enemies or a dialogue")]
    EmptyQuestRoom,
    /// A dialogue does not have exactly one default option.
    #[error("expected exactly one default option, found {found}")]
    DefaultOptionCount {
        /// Number of default options.
        found: usize,
    },
    /// Several room types have a `quest_office`.
    #[error("several room types have `quest_office`: {}", rooms.join(", "))]
    MultipleQuestOffices {
        /// The room types.
        rooms: Vec<String>,
    },
    /// A block of `rules` is needed by the content.
    #[error("`rules.{block}` is needed by this content")]
    MissingRulesBlock {
        /// Name of the block.
        block: &'static str,
    },
    /// The perfect window of a critical attack is wider than the cycle.
    #[error("must be at most half of `crit_cycle_seconds`")]
    PerfectWindowTooWide,
    /// A counter name that the engine does not know, or a detail it does not take.
    #[error("unknown counter `{stat}`")]
    InvalidStat {
        /// Text read.
        stat: String,
    },
    /// The span of a target range is not a multiple of its step.
    #[error("the range [{min}, {max}] is not a multiple of the step {step}")]
    UnevenRange {
        /// Lowest target.
        min: u32,
        /// Highest target.
        max: u32,
        /// Step.
        step: u32,
    },
    /// A date that is not a valid `MM-DD` (the 29th of February included).
    #[error("`{date}` is not a MM-DD day of the year")]
    InvalidMonthDay {
        /// Text read.
        date: String,
    },
    /// Several packs have a `modes.json`.
    #[error("modes are defined by several packs: {}", packs.join(", "))]
    MultipleModes {
        /// Packs that define them.
        packs: Vec<String>,
    },
    /// A crate contains itself, possibly through other crates.
    #[error("crates that contain themselves: {}", crates.join(", "))]
    CrateCycle {
        /// Crates of the cycles, sorted.
        crates: Vec<String>,
    },
    /// Several packs have a `journal.json`.
    #[error("the journal is defined by several packs: {}", packs.join(", "))]
    MultipleJournals {
        /// Packs that define it.
        packs: Vec<String>,
    },
}

/// A problem that does not prevent the game from starting, reported at load time.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{file}: {field}: {kind}")]
pub struct DataWarning {
    /// File, relative to the packs directory.
    pub file: String,
    /// Path of the field in the file.
    pub field: String,
    /// What is wrong.
    pub kind: DataWarningKind,
}

/// Kind of a [`DataWarning`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DataWarningKind {
    /// `rules.family` without any housing room: no couple can ever form.
    #[error("no room of category `housing`: no couple can form")]
    FamilyWithoutHousing,
    /// A resource names a group of the top bar that no pack defines; it is shown ungrouped.
    #[error("unknown hud group `{id}`: the resource is shown ungrouped")]
    UnknownHudGroup {
        /// Identifier of the group.
        id: String,
    },
    /// A localization key is missing in a language other than English; English is used.
    #[error("localization key `{key}` is missing in `{language}`")]
    MissingText {
        /// Language.
        language: String,
        /// Localization key.
        key: String,
    },
}

/// A save that cannot be read or resumed (docs/ARCHITECTURE.md § 5).
///
/// Each variant has a stable code ([`SaveError::code`]) translated by the interface.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SaveError {
    /// The text is not a save (invalid JSON, missing or unknown field, wrong type…).
    #[error("invalid save: {message}")]
    InvalidFormat {
        /// What is wrong.
        message: String,
    },
    /// The save was written by a newer engine.
    #[error("save_version {found} is newer than the supported {supported}")]
    FutureVersion {
        /// Version of the save.
        found: u32,
        /// Version written by this engine.
        supported: u32,
    },
    /// No migration leads from the version of the save to the current one.
    #[error("save_version {found} is not supported")]
    UnsupportedVersion {
        /// Version of the save.
        found: u32,
    },
    /// A pack the game was played with is not loaded.
    #[error("pack `{id}` of the save is not loaded")]
    MissingPack {
        /// Identifier of the pack.
        id: String,
    },
    /// A pack the game was played with is loaded in another version.
    #[error("pack `{id}` was {saved} in the save, {loaded} is loaded")]
    PackVersionMismatch {
        /// Identifier of the pack.
        id: String,
        /// Version in the save.
        saved: String,
        /// Version loaded.
        loaded: String,
    },
}

impl SaveError {
    /// Stable `snake_case` code of the error, used for the `error.<code>` texts.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match *self {
            Self::InvalidFormat { .. } => "invalid_save",
            Self::FutureVersion { .. } => "save_from_future_version",
            Self::UnsupportedVersion { .. } => "unsupported_save_version",
            Self::MissingPack { .. } => "save_pack_missing",
            Self::PackVersionMismatch { .. } => "save_pack_version_mismatch",
        }
    }
}

/// A command refused by the simulation (docs/ARCHITECTURE.md § 3.4). A refused command
/// changes nothing.
///
/// Each variant has a stable code ([`CommandError::code`]) translated by the interface
/// (`error.<code>`). The gameplay variants arrive with their commands (phase 1).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CommandError {
    /// The tutorial of this game is over, or its resident already came (GAME_RULES § 14.5).
    #[error("the tutorial is over")]
    TutorialOver,
    /// There is no place for a newcomer.
    #[error("the shelter is full")]
    ShelterFull,
    /// No loaded pack defines this room type.
    #[error("unknown room type `{def}`")]
    UnknownRoomType {
        /// Identifier of the room type.
        def: crate::ids::ContentId,
    },
    /// This room type cannot be built by the player (the entrance).
    #[error("room type `{def}` cannot be built")]
    NotBuildable {
        /// Identifier of the room type.
        def: crate::ids::ContentId,
    },
    /// The room type needs a higher population (GAME_RULES § 7).
    #[error("room type `{def}` needs a population of {unlock_population}")]
    RoomLocked {
        /// Identifier of the room type.
        def: crate::ids::ContentId,
        /// Highest population needed.
        unlock_population: u32,
    },
    /// The shelter already has as many rooms of this type as allowed (§ 11.7).
    #[error("no more than {max} rooms of type `{def}`")]
    RoomLimitReached {
        /// Identifier of the room type.
        def: crate::ids::ContentId,
        /// Most rooms of this type.
        max: u32,
    },
    /// A cell of the placement is outside the grid.
    #[error("column {column} of floor {floor} is outside the grid")]
    OutOfGrid {
        /// Column asked.
        column: u8,
        /// Floor asked.
        floor: u8,
    },
    /// A cell of the placement is already occupied.
    #[error("column {column} of floor {floor} is occupied")]
    CellOccupied {
        /// Column asked.
        column: u8,
        /// Floor asked.
        floor: u8,
    },
    /// The placement touches nothing it can be attached to (GAME_RULES § 1.2).
    #[error("column {column} of floor {floor} touches nothing")]
    NotAdjacent {
        /// Column asked.
        column: u8,
        /// Floor asked.
        floor: u8,
    },
    /// No room of the shelter has this identifier.
    #[error("unknown room {room:?}")]
    UnknownRoom {
        /// Identifier asked.
        room: crate::ids::RoomId,
    },
    /// A radio recruits by itself: there is nothing to collect (GAME_RULES § 9.5).
    #[error("room {room:?} is not collected")]
    NotCollectable {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room cannot be upgraded (the entrance in phase 1, GAME_RULES § 5.x).
    #[error("room {room:?} cannot be upgraded")]
    NotUpgradable {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room is already at the last level (GAME_RULES § 1.5).
    #[error("room {room:?} is at the last level")]
    MaxLevel {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room type cannot be destroyed (`destructible: false`).
    #[error("room {room:?} cannot be destroyed")]
    NotDestructible {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room still holds residents (GAME_RULES § 1.4).
    #[error("room {room:?} still holds residents")]
    RoomNotEmpty {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// Without the room, part of the shelter would be cut off from the entrance.
    #[error("destroying room {room:?} would cut the shelter in two")]
    WouldDisconnect {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// No resident of the shelter has this identifier.
    #[error("unknown resident {resident:?}")]
    UnknownResident {
        /// Identifier asked.
        resident: crate::ids::ResidentId,
    },
    /// A child cannot work (GAME_RULES § 9.4).
    #[error("resident {resident:?} is a child")]
    ResidentIsChild {
        /// The child.
        resident: crate::ids::ResidentId,
    },
    /// A pregnant woman does not leave the shelter.
    #[error("resident {} is pregnant", resident.0)]
    ResidentPregnant {
        /// Resident.
        resident: crate::ids::ResidentId,
    },
    /// The resident is out of the shelter.
    #[error("resident {} is out of the shelter", resident.0)]
    ResidentAway {
        /// Resident.
        resident: crate::ids::ResidentId,
    },
    /// No quest of this identifier in the packs.
    #[error("unknown quest `{quest}`")]
    UnknownQuest {
        /// Identifier of the quest.
        quest: crate::ids::ContentId,
    },
    /// The shelter has no office of the quests.
    #[error("no quest office in the shelter")]
    NoQuestOffice,
    /// The quest cannot be started now.
    #[error("quest `{quest}` is not available")]
    QuestUnavailable {
        /// Identifier of the quest.
        quest: crate::ids::ContentId,
    },
    /// Every slot of the office has a team.
    #[error("every quest team slot is used ({max})")]
    QuestSlotsFull {
        /// Number of slots.
        max: u32,
    },
    /// The team is empty, too large, or has a resident twice.
    #[error("the team must hold 1 to {max} different residents")]
    InvalidTeam {
        /// Largest team.
        max: u32,
    },
    /// No quest team of this identifier.
    #[error("unknown quest team {}", team.0)]
    UnknownTeam {
        /// Team asked.
        team: crate::ids::TeamId,
    },
    /// The team is not waiting for a choice.
    #[error("quest team {} has no dialogue in progress", team.0)]
    NoDialogue {
        /// Team.
        team: crate::ids::TeamId,
    },
    /// The dialogue has no option of this index.
    #[error("no option {option}")]
    UnknownOption {
        /// Index asked.
        option: u32,
    },
    /// The team is already coming home.
    #[error("quest team {} is already coming home", team.0)]
    QuestReturning {
        /// Team.
        team: crate::ids::TeamId,
    },
    /// The resident is not a living member of the team.
    #[error("resident {} is not in this team", resident.0)]
    NotInTeam {
        /// Resident.
        resident: crate::ids::ResidentId,
    },
    /// The team has no medkit left.
    #[error("the team has no medkit left")]
    NoMedkitLeft,
    /// The team is not fighting.
    #[error("quest team {} is not fighting", team.0)]
    NotInCombat {
        /// Team.
        team: crate::ids::TeamId,
    },
    /// The fight has no living enemy of this index.
    #[error("no living enemy {enemy}")]
    UnknownEnemy {
        /// Index asked.
        enemy: u32,
    },
    /// The critical gauge is not full, or a critical attack is already armed.
    #[error("resident {} has no critical attack ready", resident.0)]
    CriticalNotReady {
        /// Member.
        resident: crate::ids::ResidentId,
    },
    /// The accelerator names no expedition, team or room.
    #[error("unknown accelerator target")]
    UnknownTarget,
    /// The accelerator cannot be used.
    #[error("the accelerator is disabled")]
    AcceleratorDisabled,
    /// The target has nothing to wait for.
    #[error("nothing to accelerate")]
    NothingToAccelerate,
    /// The resident is not exploring.
    #[error("resident {} is not exploring", resident.0)]
    NotExploring {
        /// Resident.
        resident: crate::ids::ResidentId,
    },
    /// The explorer is already on its way back.
    #[error("resident {} is already coming back", resident.0)]
    AlreadyReturning {
        /// Resident.
        resident: crate::ids::ResidentId,
    },
    /// No report of a finished exploration to erase.
    #[error("no exploration report of resident {}", resident.0)]
    NoReport {
        /// Resident.
        resident: crate::ids::ResidentId,
    },
    /// The packs have no exploration.
    #[error("no exploration in the loaded packs")]
    ExplorationDisabled,
    /// Too many explorers already.
    #[error("no more than {max} explorers")]
    ExplorationLimit {
        /// Most explorers.
        max: u32,
    },
    /// More medkits or anti-rads than one can carry.
    #[error("no more than {max} of each")]
    CarryLimit {
        /// Most of each.
        max: u32,
    },
    /// The room has no free place (GAME_RULES § 3.3).
    #[error("room {room:?} is full")]
    RoomFull {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The resident is already in the room it should be swapped into (GAME_RULES § 3.3).
    #[error("the resident is already in room {room:?}")]
    SameRoom {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room has a free place, or an incident lets residents in: a plain assignment is
    /// enough, there is nothing to swap (GAME_RULES § 3.3).
    #[error("room {room:?} is not full")]
    RoomNotFull {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room has no production waiting for the collection (GAME_RULES § 4.3).
    #[error("room {room:?} has nothing to collect")]
    NotReady {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room type cannot be rushed: no production or an empty `rush_incidents` table
    /// (GAME_RULES § 4.4 and § 5.x).
    #[error("room {room:?} cannot be rushed")]
    NotRushable {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The room has no production cycle in progress: idle, ready or disabled by a power
    /// shortage (GAME_RULES § 4.4).
    #[error("room {room:?} is not producing")]
    NotProducing {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// An incident is in progress in the room: it cannot be destroyed nor rushed
    /// (GAME_RULES § 1.4 and § 4.4).
    #[error("an incident is in progress in room {room:?}")]
    IncidentInProgress {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// The player does not have enough currency.
    #[error("{needed:?} needed, {available:?} available")]
    NotEnoughCurrency {
        /// Cost.
        needed: crate::units::Milli,
        /// Currency held.
        available: crate::units::Milli,
    },
    /// The resident is at full health (GAME_RULES § 9.7).
    #[error("resident {resident:?} is not injured")]
    NotInjured {
        /// The resident.
        resident: crate::ids::ResidentId,
    },
    /// The resident has no radiation (GAME_RULES § 9.7).
    #[error("resident {resident:?} is not irradiated")]
    NotIrradiated {
        /// The resident.
        resident: crate::ids::ResidentId,
    },
    /// The stock does not hold the unit to use (GAME_RULES § 9.7).
    #[error("not enough `{resource}`: {needed:?} needed, {available:?} available")]
    NotEnoughResource {
        /// Resource.
        resource: crate::ids::ContentId,
        /// Quantity needed.
        needed: crate::units::Milli,
        /// Stock.
        available: crate::units::Milli,
    },
    /// The packs have no `rules.healing`: no medkit nor anti-rad (GAME_RULES § 9.7).
    /// Its code is `unknown_resource`.
    #[error("the packs define no medkit nor anti-rad resource")]
    HealingUnavailable,
    /// No fallen resident has this identifier (GAME_RULES § 9.8).
    #[error("resident {resident:?} is not fallen")]
    NotFallen {
        /// Identifier asked.
        resident: crate::ids::ResidentId,
    },
    /// The shelter has no free place.
    #[error("the shelter is full")]
    PopulationFull,
    /// The population is at the limit of the rules: no housing room can add a place.
    #[error("the shelter is at its population limit")]
    PopulationLimit,
    /// A child or a pregnant woman cannot be evicted (GAME_RULES § 9.9).
    #[error("resident {resident:?} cannot be evicted")]
    CannotEvict {
        /// The resident.
        resident: crate::ids::ResidentId,
    },
    /// A name is empty, too long or holds a control character (GAME_RULES § 9.9).
    #[error("invalid name")]
    InvalidName,
    /// The name of the shelter is empty, too long or holds a control character
    /// (GAME_RULES § 14.1).
    #[error("invalid shelter name")]
    InvalidShelterName,
    /// The shelter has no hair salon at work (GAME_RULES § 14.2).
    #[error("no hair salon at work")]
    NoSalon,
    /// An appearance that the packs do not offer to this resident.
    #[error("invalid appearance")]
    InvalidAppearance,
    /// The appearance asked is the one the resident has.
    #[error("the appearance is unchanged")]
    AppearanceUnchanged,
    /// The resource is not defined by any loaded pack (test-only command).
    #[cfg(any(test, feature = "test-support"))]
    #[error("unknown resource `{resource}`")]
    UnknownResource {
        /// Identifier of the resource.
        resource: crate::ids::ContentId,
    },
    /// No item of the shelter has this identifier.
    #[error("unknown item {item:?}")]
    UnknownItem {
        /// Identifier asked.
        item: crate::ids::ItemId,
    },
    /// Junk cannot be equipped (GAME_RULES § 10.3).
    #[error("item {item:?} cannot be equipped")]
    NotEquippable {
        /// The item.
        item: crate::ids::ItemId,
    },
    /// The item is equipped by a resident (GAME_RULES § 10.3).
    #[error("item {item:?} is in use")]
    ItemInUse {
        /// The item.
        item: crate::ids::ItemId,
    },
    /// The rarity of the item has no sale value (GAME_RULES § 13.1).
    #[error("item {item:?} cannot be sold")]
    ItemNotSellable {
        /// The item.
        item: crate::ids::ItemId,
    },
    /// Nothing is equipped in this slot (GAME_RULES § 10.3).
    #[error("resident {resident:?} has nothing in the {slot:?} slot")]
    SlotEmpty {
        /// The resident.
        resident: crate::ids::ResidentId,
        /// The slot.
        slot: crate::model::EquipSlot,
    },
    /// The room is not a workshop (GAME_RULES § 10.5).
    #[error("room {room:?} is not a workshop")]
    NotAWorkshop {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// No loaded pack defines this recipe.
    #[error("unknown recipe `{recipe}`")]
    UnknownRecipe {
        /// Identifier asked.
        recipe: crate::ids::ContentId,
    },
    /// The workshop does not make the kind of the recipe (§ 10.5).
    #[error("room {room:?} does not make `{recipe}`")]
    RecipeNotAllowed {
        /// The workshop.
        room: crate::ids::RoomId,
        /// The recipe.
        recipe: crate::ids::ContentId,
    },
    /// The result is too rare for the level of the workshop (§ 10.5).
    #[error("room {room:?} needs a higher level for `{recipe}`")]
    RarityTooHigh {
        /// The workshop.
        room: crate::ids::RoomId,
        /// The recipe.
        recipe: crate::ids::ContentId,
    },
    /// The recipe needs a plan the shelter does not have (§ 10.6).
    #[error("the plan of `{recipe}` is unknown")]
    PlanUnknown {
        /// The recipe.
        recipe: crate::ids::ContentId,
    },
    /// The workshop already has a craft (§ 10.5).
    #[error("room {room:?} has a craft in progress")]
    CraftInProgress {
        /// The workshop.
        room: crate::ids::RoomId,
    },
    /// Not enough stored items for the recipe (§ 10.5).
    #[error("needs {needed} of `{item}`, {available} stored")]
    MissingIngredients {
        /// Item type.
        item: crate::ids::ContentId,
        /// How many the recipe needs.
        needed: u32,
        /// How many are stored.
        available: u32,
    },
    /// The room has no craft to cancel (§ 10.5).
    #[error("room {room:?} has no craft")]
    NoCraft {
        /// The room.
        room: crate::ids::RoomId,
    },
    /// No place for the item made (§ 10.2).
    #[error("the inventory is full")]
    InventoryFull,
    /// No loaded pack defines this room theme.
    #[error("unknown theme `{theme}`")]
    UnknownTheme {
        /// Identifier asked.
        theme: crate::ids::ContentId,
    },
    /// The shelter does not own the theme (GAME_RULES § 10.7).
    #[error("theme `{theme}` is not owned")]
    ThemeNotOwned {
        /// The theme.
        theme: crate::ids::ContentId,
    },
    /// The theme is not made for the type of the room (§ 10.7).
    #[error("theme `{theme}` does not fit room {room:?}")]
    ThemeNotApplicable {
        /// The room.
        room: crate::ids::RoomId,
        /// The theme.
        theme: crate::ids::ContentId,
    },
    /// The item type is not defined by any loaded pack (test-only command).
    #[cfg(any(test, feature = "test-support"))]
    #[error("unknown item type `{item}`")]
    UnknownItemType {
        /// Identifier of the item type.
        item: crate::ids::ContentId,
    },
    /// The robot type is not defined by any loaded pack (test-only command).
    #[cfg(any(test, feature = "test-support"))]
    #[error("unknown robot type `{def}`")]
    UnknownRobotType {
        /// Identifier of the robot type.
        def: crate::ids::ContentId,
    },
    /// No robot with this identifier (GAME_RULES § 12.2).
    #[error("unknown robot {robot:?}")]
    UnknownRobot {
        /// Identifier asked.
        robot: crate::ids::RobotId,
    },
    /// The robot is broken.
    #[error("robot {robot:?} is broken")]
    RobotBroken {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// The robot is outside.
    #[error("robot {robot:?} is outside")]
    RobotAway {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// Another robot serves this floor.
    #[error("floor {floor} already has a robot")]
    FloorTaken {
        /// Floor asked.
        floor: u8,
    },
    /// Only an exploring robot is recalled.
    #[error("robot {robot:?} is not exploring")]
    RobotNotExploring {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// The robot is already on its way back.
    #[error("robot {robot:?} is already coming back")]
    RobotAlreadyReturning {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// No loaded pack defines this crate type (GAME_RULES § 12.3).
    #[error("unknown crate `{supply}`")]
    UnknownCrate {
        /// Crate type.
        supply: crate::ids::ContentId,
    },
    /// The shelter has no crate of this type.
    #[error("no crate `{supply}`")]
    NoCrate {
        /// Crate type.
        supply: crate::ids::ContentId,
    },
    /// No such slot of daily objective (GAME_RULES § 12.4).
    #[error("no objective slot {slot}")]
    UnknownSlot {
        /// Slot asked.
        slot: u32,
    },
    /// The objective of the slot has not reached its target.
    #[error("objective of slot {slot} not reached")]
    ObjectiveNotComplete {
        /// The slot.
        slot: u32,
    },
    /// A new objective cannot be asked yet.
    #[error("new objective only from {ready_at:?}")]
    RerollNotReady {
        /// Game time from which it can.
        ready_at: crate::units::Ms,
    },
    /// The mode of the game forbids revivals (GAME_RULES § 12.5).
    #[error("the mode of the game forbids revivals")]
    ReviveDisabled,
    /// No rare visitor is there (GAME_RULES § 12.6).
    #[error("no visitor")]
    NoVisitor,
    /// The visitor is not in this room.
    #[error("the visitor is not in room {room:?}")]
    WrongRoom {
        /// Room asked.
        room: crate::ids::RoomId,
    },
    /// The date does not exist (GAME_RULES § 12.8).
    #[error("invalid date")]
    InvalidDate,
    /// Only a broken robot is repaired.
    #[error("robot {robot:?} is not broken")]
    NotBroken {
        /// The robot.
        robot: crate::ids::RobotId,
    },
    /// The incident type is not defined by any loaded pack (test-only command).
    #[cfg(any(test, feature = "test-support"))]
    #[error("unknown incident `{incident}`")]
    UnknownIncident {
        /// Identifier of the incident type.
        incident: crate::ids::ContentId,
    },
    /// Test only: no loot table of this identifier.
    #[cfg(any(test, feature = "test-support"))]
    #[error("unknown loot table `{table}`")]
    UnknownLootTable {
        /// Table asked.
        table: crate::ids::ContentId,
    },
}

impl CommandError {
    /// Stable `snake_case` code of the error, used for the `error.<code>` texts.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "one arm per variant")]
    pub const fn code(&self) -> &'static str {
        match *self {
            Self::TutorialOver => "tutorial_over",
            Self::ShelterFull => "shelter_full",
            Self::UnknownRoomType { .. } => "unknown_room_type",
            Self::NotBuildable { .. } => "not_buildable",
            Self::RoomLocked { .. } => "room_locked",
            Self::RoomLimitReached { .. } => "room_limit_reached",
            Self::OutOfGrid { .. } => "out_of_grid",
            Self::CellOccupied { .. } => "cell_occupied",
            Self::NotAdjacent { .. } => "not_adjacent",
            Self::NotEnoughCurrency { .. } => "not_enough_currency",
            Self::UnknownRoom { .. } => "unknown_room",
            Self::UnknownResident { .. } => "unknown_resident",
            Self::UnknownRobot { .. } => "unknown_robot",
            Self::RobotBroken { .. } => "robot_broken",
            Self::RobotAway { .. } => "robot_away",
            Self::FloorTaken { .. } => "floor_taken",
            Self::UnknownCrate { .. } => "unknown_crate",
            Self::NoCrate { .. } => "no_crate",
            Self::UnknownSlot { .. } => "unknown_slot",
            Self::ObjectiveNotComplete { .. } => "objective_not_complete",
            Self::RerollNotReady { .. } => "reroll_not_ready",
            Self::NoVisitor => "no_visitor",
            Self::WrongRoom { .. } => "wrong_room",
            Self::InvalidDate => "invalid_date",
            Self::NotBroken { .. } => "not_broken",
            Self::ResidentIsChild { .. } => "resident_is_child",
            Self::ResidentPregnant { .. } => "resident_pregnant",
            Self::ResidentAway { .. } => "resident_away",
            Self::UnknownQuest { .. } => "unknown_quest",
            Self::NoQuestOffice => "no_quest_office",
            Self::QuestUnavailable { .. } => "quest_unavailable",
            Self::QuestSlotsFull { .. } => "quest_slots_full",
            Self::InvalidTeam { .. } => "invalid_team",
            Self::UnknownTeam { .. } => "unknown_team",
            Self::NoDialogue { .. } => "no_dialogue",
            Self::UnknownOption { .. } => "unknown_option",
            Self::QuestReturning { .. } => "quest_returning",
            Self::NotInTeam { .. } => "not_in_team",
            Self::NoMedkitLeft => "no_medkit_left",
            Self::NotInCombat { .. } => "not_in_combat",
            Self::UnknownEnemy { .. } => "unknown_enemy",
            Self::CriticalNotReady { .. } => "critical_not_ready",
            Self::UnknownTarget => "unknown_target",
            Self::ReviveDisabled => "revive_disabled",
            Self::AcceleratorDisabled => "accelerator_disabled",
            Self::NothingToAccelerate => "nothing_to_accelerate",
            Self::NotExploring { .. } | Self::RobotNotExploring { .. } => "not_exploring",
            Self::AlreadyReturning { .. } | Self::RobotAlreadyReturning { .. } => {
                "already_returning"
            }
            Self::NoReport { .. } => "no_report",
            Self::ExplorationDisabled => "exploration_disabled",
            Self::ExplorationLimit { .. } => "exploration_limit",
            Self::CarryLimit { .. } => "carry_limit",
            Self::RoomFull { .. } => "room_full",
            Self::SameRoom { .. } => "same_room",
            Self::RoomNotFull { .. } => "room_not_full",
            Self::NotUpgradable { .. } => "not_upgradable",
            Self::MaxLevel { .. } => "max_level",
            Self::NotDestructible { .. } => "not_destructible",
            Self::RoomNotEmpty { .. } => "room_not_empty",
            Self::WouldDisconnect { .. } => "would_disconnect",
            Self::NotReady { .. } => "not_ready",
            Self::UnknownItem { .. } => "unknown_item",
            Self::NotEquippable { .. } => "not_equippable",
            Self::ItemInUse { .. } => "item_in_use",
            Self::ItemNotSellable { .. } => "item_not_sellable",
            Self::SlotEmpty { .. } => "slot_empty",
            Self::NotAWorkshop { .. } => "not_a_workshop",
            Self::UnknownRecipe { .. } => "unknown_recipe",
            Self::RecipeNotAllowed { .. } => "recipe_not_allowed",
            Self::RarityTooHigh { .. } => "rarity_too_high",
            Self::PlanUnknown { .. } => "plan_unknown",
            Self::CraftInProgress { .. } => "craft_in_progress",
            Self::MissingIngredients { .. } => "missing_ingredients",
            Self::NoCraft { .. } => "no_craft",
            Self::InventoryFull => "inventory_full",
            Self::UnknownTheme { .. } => "unknown_theme",
            Self::ThemeNotOwned { .. } => "theme_not_owned",
            Self::ThemeNotApplicable { .. } => "theme_not_applicable",
            Self::NotCollectable { .. } => "not_collectable",
            Self::NotInjured { .. } => "not_injured",
            Self::NotIrradiated { .. } => "not_irradiated",
            Self::NotEnoughResource { .. } => "not_enough_resource",
            Self::HealingUnavailable => "unknown_resource",
            Self::NotFallen { .. } => "not_fallen",
            Self::PopulationFull => "population_full",
            Self::PopulationLimit => "population_limit",
            Self::CannotEvict { .. } => "cannot_evict",
            Self::InvalidName => "invalid_name",
            Self::InvalidShelterName => "invalid_shelter_name",
            Self::NoSalon => "no_salon",
            Self::InvalidAppearance => "invalid_appearance",
            Self::AppearanceUnchanged => "appearance_unchanged",
            Self::NotRushable { .. } => "not_rushable",
            Self::NotProducing { .. } => "not_producing",
            Self::IncidentInProgress { .. } => "incident_in_progress",
            #[cfg(any(test, feature = "test-support"))]
            Self::UnknownResource { .. } => "unknown_resource",
            #[cfg(any(test, feature = "test-support"))]
            Self::UnknownRobotType { .. } => "unknown_robot",
            #[cfg(any(test, feature = "test-support"))]
            Self::UnknownItemType { .. } => "unknown_item",
            #[cfg(any(test, feature = "test-support"))]
            Self::UnknownIncident { .. } => "unknown_incident",
            #[cfg(any(test, feature = "test-support"))]
            Self::UnknownLootTable { .. } => "unknown_loot_table",
        }
    }
}
