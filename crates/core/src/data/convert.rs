//! Converts the `Raw*` structures of one pack into definitions (docs/ARCHITECTURE.md § 4.1).
//!
//! Units become `Milli`, seconds become `Ms`, fractions and percentages become `Bp`,
//! identifiers are completed with the pack prefix. Problems are collected.

use crate::data::defs::{
    AptitudeBounds, AptitudeDef, ByLevel, CrateDef, EnemyDef, ExplorationDef, HudGroupDef,
    IncidentDef, IncidentKind, ItemDef, ItemKind, JournalDef, LEVEL_COUNT, LegendDef, LocationDef,
    LootTableDef, ModesDef, NamePool, ObjectiveDef, PackDef, PackDependency, PackVersion, QuestDef,
    RarityDef, RecipeDef, ResourceDef, RobotDef, RoomCategory, RoomDef, SeasonDef, SpawnDef,
    SpawnPlace, ThemeDef,
};
use crate::data::loader::{PackSource, Sourced, file_stem};
use crate::data::raw::{
    RawDecimal, RawIncident, RawIncidentKind, RawItemKind, RawLocalization, RawPack,
    RawRoomCategory, RawSpawn, RawSpawnPlace,
};
use crate::error::{DataError, DataErrorKind, DecimalError};
use crate::ids::{ContentId, is_valid_pack_id};
use crate::units::{Bp, Milli, Ms};

mod appearance;
mod equipment;
mod extras;
mod legends;
mod outside;
mod progress;
mod quests;
mod rarities;
mod rooms;
mod rules;

/// Basis points in one percent.
const BP_PER_PERCENT: u32 = 100;
/// Seconds in one hour.
const SECONDS_PER_HOUR: u64 = 3_600;

/// The converted content of one pack, each definition with its source file.
#[derive(Debug, Clone)]
pub(crate) struct PackContent {
    /// Manifest.
    pub pack: Sourced<PackDef>,
    /// Global parameters, if the pack defines them.
    pub rules: Option<Sourced<crate::data::defs::RulesDef>>,
    /// Resources.
    pub resources: Vec<Sourced<ResourceDef>>,
    /// Groups of the top bar.
    pub hud_groups: Vec<Sourced<HudGroupDef>>,
    /// Aptitudes.
    pub aptitudes: Vec<Sourced<AptitudeDef>>,
    /// Aptitude bounds, if the pack has an aptitudes file.
    pub aptitude_bounds: Option<Sourced<AptitudeBounds>>,
    /// Room types.
    pub rooms: Vec<Sourced<RoomDef>>,
    /// Incident types.
    pub incidents: Vec<Sourced<IncidentDef>>,
    /// Names.
    pub names: NamePool,
    /// Rarities of `rarities.json`, if the pack has the file.
    pub rarities: Option<Sourced<Rarities>>,
    /// Items.
    pub items: Vec<Sourced<ItemDef>>,
    /// Recipes.
    pub recipes: Vec<Sourced<RecipeDef>>,
    /// Room themes.
    pub themes: Vec<Sourced<ThemeDef>>,
    /// Enemies.
    pub enemies: Vec<Sourced<EnemyDef>>,
    /// Loot tables.
    pub loot_tables: Vec<Sourced<LootTableDef>>,
    /// Exploration, if the pack has the file.
    pub exploration: Option<Sourced<ExplorationDef>>,
    /// Journal, if the pack has the file.
    pub journal: Option<Sourced<JournalDef>>,
    /// Locations.
    pub locations: Vec<Sourced<LocationDef>>,
    /// Quests.
    pub quests: Vec<Sourced<QuestDef>>,
    /// Legendary residents.
    pub residents: Vec<Sourced<LegendDef>>,
    /// Service robots.
    pub robots: Vec<Sourced<RobotDef>>,
    /// Crates.
    pub crates: Vec<Sourced<CrateDef>>,
    /// Objectives.
    pub objectives: Vec<Sourced<ObjectiveDef>>,
    /// Modes, if the pack has the file.
    pub modes: Option<Sourced<ModesDef>>,
    /// Seasons.
    pub seasons: Vec<Sourced<SeasonDef>>,
    /// Texts, by language.
    pub localization: Vec<(String, Sourced<RawLocalization>)>,
    pub appearance: Option<Sourced<crate::data::defs::AppearanceDef>>,
}

/// The converted `rarities.json` of one pack.
#[derive(Debug, Clone)]
pub(crate) struct Rarities {
    /// Default rarity.
    pub default: ContentId,
    /// Rarities, in file order.
    pub rarities: Vec<RarityDef>,
}

/// Conversion helpers bound to one file of one pack.
pub(crate) struct Ctx<'a> {
    /// Pack that completes the identifiers without prefix.
    pub pack: &'a str,
    /// File being converted.
    pub file: &'a str,
    /// Collected problems.
    pub errors: &'a mut Vec<DataError>,
}

impl Ctx<'_> {
    /// Records a problem on `field`.
    pub fn error(&mut self, field: &str, kind: DataErrorKind) {
        self.errors.push(DataError {
            file: self.file.to_owned(),
            field: field.to_owned(),
            kind,
        });
    }

    /// Reads an identifier, completing a missing prefix with the pack.
    pub fn id(&mut self, field: &str, text: &str) -> Option<ContentId> {
        ContentId::parse_in_pack(text, self.pack)
            .map_err(|error| self.error(field, error.into()))
            .ok()
    }

    /// Converts a "per level" array, which must have exactly one value per level.
    pub fn levels<T: Copy, U>(
        &mut self,
        field: &str,
        values: &[T],
        convert: impl Fn(T) -> U,
    ) -> Option<ByLevel<U>> {
        let converted: Vec<U> = values.iter().copied().map(convert).collect();
        if let Ok(array) = <[U; LEVEL_COUNT]>::try_from(converted) {
            return Some(ByLevel::new(array));
        }
        let found = values.len();
        let expected = LEVEL_COUNT;
        self.error(field, DataErrorKind::WrongLevelCount { expected, found });
        None
    }

    /// Reads a non-negative decimal quantity in units.
    pub fn quantity(&mut self, field: &str, value: &RawDecimal) -> Option<Milli> {
        let text = value.as_text();
        let parsed = Milli::parse_units(text).and_then(|milli| {
            if milli < Milli::ZERO {
                let text = text.to_owned();
                Err(DecimalError::Negative { text })
            } else {
                Ok(milli)
            }
        });
        parsed.map_err(|e| self.error(field, e.into())).ok()
    }

    /// Reads a decimal fraction of 1.
    pub fn fraction(&mut self, field: &str, value: &RawDecimal) -> Option<Bp> {
        Bp::parse_fraction(value.as_text())
            .map_err(|e| self.error(field, e.into()))
            .ok()
    }

    /// Converts a value that must fit in a `u8`.
    pub fn small(&mut self, field: &str, value: u32) -> Option<u8> {
        u8::try_from(value)
            .map_err(|_| {
                let (value, max) = (u64::from(value), u64::from(u8::MAX));
                self.error(field, DataErrorKind::OutOfRange { value, max });
            })
            .ok()
    }

    /// Checks that the file is named after the identifier (`<id>.json`).
    pub fn file_named_after(&mut self, id: &str) {
        let file_name = file_stem(self.file);
        if file_name != id {
            let id = id.to_owned();
            self.error("id", DataErrorKind::FileNameMismatch { id, file_name });
        }
    }
}

/// Whole units to milli-units.
pub(crate) fn units(value: u32) -> Milli {
    Milli::from_units(i64::from(value))
}

/// Seconds to milliseconds.
pub(crate) fn seconds(value: u32) -> Ms {
    Ms::from_seconds(u64::from(value))
}

/// Hours to milliseconds.
pub(crate) fn hours(value: u32) -> Ms {
    Ms::from_seconds(u64::from(value).saturating_mul(SECONDS_PER_HOUR))
}

/// Percentage to basis points.
pub(crate) fn percent(value: u32) -> Bp {
    Bp::from_bp(value.saturating_mul(BP_PER_PERCENT))
}

/// Converts the manifest; `None` if the pack identifier is invalid (its content is skipped).
pub(crate) fn convert_manifest(
    manifest: &Sourced<RawPack>,
    errors: &mut Vec<DataError>,
) -> Option<Sourced<PackDef>> {
    let raw = &manifest.value;
    let mut ctx = Ctx {
        pack: &raw.id,
        file: &manifest.file,
        errors,
    };
    if !is_valid_pack_id(&raw.id) {
        let id = raw.id.clone();
        ctx.error("id", DataErrorKind::InvalidPackId { id });
        return None;
    }
    let pack_version = parse_version(&mut ctx, "version", &raw.version);
    let mut depends_on = Vec::new();
    for (index, dependency) in raw.depends_on.iter().enumerate() {
        let field = format!("depends_on[{index}].version");
        if let Some(min_version) = parse_version(&mut ctx, &field, &dependency.version) {
            let id = dependency.id.clone();
            depends_on.push(PackDependency { id, min_version });
        }
    }
    let dir = manifest
        .file
        .rsplit_once('/')
        .map_or_else(String::new, |(dir, _)| dir.to_owned());
    let pack = PackDef {
        id: raw.id.clone(),
        dir,
        version: pack_version?,
        name_key: raw.name_key.clone(),
        description_key: raw.description_key.clone(),
        authors: raw.authors.clone(),
        license: raw.license.clone(),
        depends_on,
    };
    let file = manifest.file.clone();
    Some(Sourced { file, value: pack })
}

/// Reads a `MAJOR.MINOR.PATCH` version.
fn parse_version(ctx: &mut Ctx<'_>, field: &str, text: &str) -> Option<PackVersion> {
    let version = PackVersion::parse(text);
    if version.is_none() {
        let version = text.to_owned();
        ctx.error(field, DataErrorKind::InvalidVersion { version });
    }
    version
}

/// Converts the content files of pack `pack`.
pub(crate) fn convert_content(
    pack: Sourced<PackDef>,
    source: &PackSource,
    errors: &mut Vec<DataError>,
) -> PackContent {
    let id = pack.value.id.clone();
    let rules = source.manifest.value.rules.as_ref().and_then(|raw| {
        let file = &source.manifest.file;
        let mut ctx = Ctx {
            pack: &id,
            file,
            errors: &mut *errors,
        };
        let value = rules::convert(&mut ctx, raw)?;
        Some(Sourced {
            file: file.clone(),
            value,
        })
    });
    let (aptitudes, aptitude_bounds) = convert_aptitudes(&id, source, errors);
    check_shelter_names(source, errors);
    PackContent {
        rules,
        resources: convert_resources(&id, source, errors),
        hud_groups: convert_hud_groups(&id, source, errors),
        aptitudes,
        aptitude_bounds,
        rooms: rooms::convert_all(&id, &source.rooms, errors),
        incidents: convert_incidents(&id, &source.incidents, errors),
        names: source
            .names
            .as_ref()
            .map_or_else(NamePool::default, |names| NamePool {
                female: names.value.first_names.female.clone(),
                male: names.value.first_names.male.clone(),
                last: names.value.last_names.clone(),
                shelters: names.value.shelter_names.clone(),
            }),
        localization: source.localization.clone(),
        appearance: source
            .appearance
            .as_ref()
            .map(|file| appearance::convert(file, errors)),
        rarities: source
            .rarities
            .as_ref()
            .and_then(|file| rarities::convert(&id, file, errors)),
        items: equipment::convert_all(&id, &source.items, errors, equipment::item),
        recipes: equipment::convert_all(&id, &source.recipes, errors, equipment::recipe),
        themes: equipment::convert_all(&id, &source.themes, errors, equipment::theme),
        enemies: equipment::convert_all(&id, &source.enemies, errors, outside::enemy),
        loot_tables: equipment::convert_all(&id, &source.loot_tables, errors, outside::loot_table),
        exploration: convert_one(
            &id,
            source.exploration.as_ref(),
            errors,
            outside::exploration,
        ),
        journal: convert_one(&id, source.journal.as_ref(), errors, |ctx, raw| {
            Some(outside::journal(ctx, raw))
        }),
        locations: equipment::convert_all(&id, &source.locations, errors, quests::location),
        quests: equipment::convert_all(&id, &source.quests, errors, quests::quest),
        residents: equipment::convert_all(&id, &source.residents, errors, legends::legend),
        robots: equipment::convert_all(&id, &source.robots, errors, extras::robot),
        crates: equipment::convert_all(&id, &source.crates, errors, extras::supply_crate),
        objectives: equipment::convert_all(&id, &source.objectives, errors, progress::objective),
        modes: convert_one(&id, source.modes.as_ref(), errors, progress::modes),
        seasons: equipment::convert_all(&id, &source.seasons, errors, progress::season),
        pack,
    }
}

/// Converts the single file `file`, if the pack has it.
fn convert_one<R, T>(
    pack: &str,
    file: Option<&Sourced<R>>,
    errors: &mut Vec<DataError>,
    convert: impl Fn(&mut Ctx<'_>, &R) -> Option<T>,
) -> Option<Sourced<T>> {
    let file = file?;
    let mut ctx = Ctx {
        pack,
        file: &file.file,
        errors,
    };
    let value = convert(&mut ctx, &file.value)?;
    Some(Sourced {
        file: file.file.clone(),
        value,
    })
}

/// Kind of the items of the definitions from the raw kind.
pub(crate) const fn item_kind(raw: RawItemKind) -> ItemKind {
    match raw {
        RawItemKind::Weapon => ItemKind::Weapon,
        RawItemKind::Outfit => ItemKind::Outfit,
        RawItemKind::Junk => ItemKind::Junk,
        RawItemKind::Pet => ItemKind::Pet,
    }
}

/// Converts `resources.json`.
fn convert_resources(
    pack: &str,
    source: &PackSource,
    errors: &mut Vec<DataError>,
) -> Vec<Sourced<ResourceDef>> {
    let Some(file) = &source.resources else {
        return Vec::new();
    };
    let mut ctx = Ctx {
        pack,
        file: &file.file,
        errors,
    };
    let mut resources = Vec::new();
    for (index, raw) in file.value.resources.iter().enumerate() {
        let Some(id) = ctx.id(&format!("resources[{index}].id"), &raw.id) else {
            continue;
        };
        let hud_group = raw
            .hud_group
            .as_ref()
            .and_then(|group| ctx.id(&format!("resources[{index}].hud_group"), group));
        let value = ResourceDef {
            id,
            name_key: raw.name_key.clone(),
            icon: raw.icon.clone(),
            base_capacity: raw.base_capacity.map(units),
            shown_in_hud: raw.shown_in_hud,
            hud_group,
            hud_order: raw.hud_order,
        };
        resources.push(Sourced {
            file: file.file.clone(),
            value,
        });
    }
    resources
}

/// Converts the `hud_groups` of `resources.json`.
fn convert_hud_groups(
    pack: &str,
    source: &PackSource,
    errors: &mut Vec<DataError>,
) -> Vec<Sourced<HudGroupDef>> {
    let Some(file) = &source.resources else {
        return Vec::new();
    };
    let mut ctx = Ctx {
        pack,
        file: &file.file,
        errors,
    };
    let mut groups = Vec::new();
    for (index, raw) in file.value.hud_groups.iter().enumerate() {
        let Some(id) = ctx.id(&format!("hud_groups[{index}].id"), &raw.id) else {
            continue;
        };
        let value = HudGroupDef {
            id,
            name_key: raw.name_key.clone(),
            order: raw.order,
            alert_on_empty: raw.alert_on_empty,
            prominent: raw.prominent,
        };
        groups.push(Sourced {
            file: file.file.clone(),
            value,
        });
    }
    groups
}

/// The names of shelter of a pack follow the rule of the names (GAME_RULES § 14.1).
fn check_shelter_names(source: &PackSource, errors: &mut Vec<DataError>) {
    let Some(names) = &source.names else {
        return;
    };
    for name in &names.value.shelter_names {
        if !crate::queries::is_valid_shelter_name(name) {
            errors.push(DataError {
                file: names.file.clone(),
                field: "shelter_names".to_owned(),
                kind: DataErrorKind::InvalidShelterName { name: name.clone() },
            });
        }
    }
}

/// Converts `aptitudes.json`: the aptitudes and the bounds.
fn convert_aptitudes(
    pack: &str,
    source: &PackSource,
    errors: &mut Vec<DataError>,
) -> (Vec<Sourced<AptitudeDef>>, Option<Sourced<AptitudeBounds>>) {
    let Some(file) = &source.aptitudes else {
        return (Vec::new(), None);
    };
    let raw = &file.value;
    let mut ctx = Ctx {
        pack,
        file: &file.file,
        errors,
    };
    let mut aptitudes = Vec::new();
    for (index, aptitude) in raw.aptitudes.iter().enumerate() {
        let Some(id) = ctx.id(&format!("aptitudes[{index}].id"), &aptitude.id) else {
            continue;
        };
        let value = AptitudeDef {
            id,
            name_key: aptitude.name_key.clone(),
            short_key: aptitude.short_key.clone(),
            icon: aptitude.icon.clone(),
        };
        aptitudes.push(Sourced {
            file: file.file.clone(),
            value,
        });
    }
    if raw.base_min > raw.base_max {
        let (base_min, base_max) = (raw.base_min, raw.base_max);
        ctx.error(
            "base_min",
            DataErrorKind::InvalidAptitudeBounds { base_min, base_max },
        );
    }
    let bounds = AptitudeBounds {
        base_min: raw.base_min,
        base_max: raw.base_max,
        bonus_max: raw.bonus_max,
    };
    (
        aptitudes,
        Some(Sourced {
            file: file.file.clone(),
            value: bounds,
        }),
    )
}

/// Converts the files of `incidents/`.
fn convert_incidents(
    pack: &str,
    files: &[Sourced<RawIncident>],
    errors: &mut Vec<DataError>,
) -> Vec<Sourced<IncidentDef>> {
    files
        .iter()
        .filter_map(|file| {
            let mut ctx = Ctx {
                pack,
                file: &file.file,
                errors: &mut *errors,
            };
            let value = convert_incident(&mut ctx, &file.value)?;
            Some(Sourced {
                file: file.file.clone(),
                value,
            })
        })
        .collect()
}

/// Converts one incident type.
fn convert_incident(ctx: &mut Ctx<'_>, raw: &RawIncident) -> Option<IncidentDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let damage_per_second = ctx.quantity("damage_per_second", &raw.damage_per_second);
    let resolve_aptitude = ctx.id("resolve_aptitude", &raw.resolve_aptitude);
    Some(IncidentDef {
        id: id?,
        name_key: raw.name_key.clone(),
        kind: match raw.kind {
            RawIncidentKind::Room => IncidentKind::Room,
            RawIncidentKind::Invader => IncidentKind::Invader,
        },
        health: units(raw.health),
        damage_per_second: damage_per_second?,
        resolve_aptitude: resolve_aptitude?,
        spread_after: raw.spread_after_seconds.map(seconds),
        move_after: raw.move_after_seconds.map(seconds),
        blocks_production: raw.blocks_production,
        min_population: raw.min_population,
        xp_reward: raw.xp_reward,
        steal_per_second: units(raw.steal_per_second),
        steal_resource: match &raw.steal_resource {
            Some(resource) => Some(ctx.id("steal_resource", resource)?),
            None => None,
        },
        spawn: raw.spawn.as_ref().map(|spawn| spawn_def(ctx, raw, spawn)),
        effect: raw.effect.clone(),
        sound: raw.sound.clone(),
    })
}

/// Converts the `spawn` of an incident, only for one of kind `room`.
fn spawn_def(ctx: &mut Ctx<'_>, incident: &RawIncident, raw: &RawSpawn) -> SpawnDef {
    if incident.kind == RawIncidentKind::Invader {
        ctx.error("spawn", DataErrorKind::InvaderWithSpawn);
    }
    if raw.weight == 0 {
        ctx.error("spawn.weight", DataErrorKind::ZeroValue);
    }
    SpawnDef {
        place: match raw.place {
            RawSpawnPlace::Edge => SpawnPlace::Edge,
            RawSpawnPlace::Deep => SpawnPlace::Deep,
        },
        weight: raw.weight,
    }
}

/// Category of the definitions from the raw category.
pub(crate) const fn category(raw: RawRoomCategory) -> RoomCategory {
    match raw {
        RawRoomCategory::Entrance => RoomCategory::Entrance,
        RawRoomCategory::Production => RoomCategory::Production,
        RawRoomCategory::Housing => RoomCategory::Housing,
        RawRoomCategory::Storage => RoomCategory::Storage,
        RawRoomCategory::Training => RoomCategory::Training,
        RawRoomCategory::Crafting => RoomCategory::Crafting,
        RawRoomCategory::Special => RoomCategory::Special,
    }
}
