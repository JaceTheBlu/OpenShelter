//! The loaded content: an immutable registry of definitions, read by identifier.
//!
//! Built once by the loader from valid packs, then shared by `Arc` (docs/ARCHITECTURE.md
//! § 4.1). Iteration follows the identifier order, so it is stable.

use std::collections::BTreeMap;

use crate::data::convert::PackContent;
use crate::data::defs::{
    AppearanceDef, AptitudeBounds, AptitudeDef, CrateDef, EnemyDef, ExplorationDef, HudGroupDef,
    IncidentDef, ItemData, ItemDef, JournalDef, LegendDef, LocationDef, LootTableDef, ModesDef,
    Modifiers, NamePool, ObjectiveDef, PackDef, QuestDef, RarityDef, RecipeDef, ResourceDef,
    RobotDef, RoomCategory, RoomDef, RulesDef, SeasonDef, ThemeDef,
};
use crate::ids::ContentId;
use crate::systems::loot;

/// Every definition of the loaded packs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    packs: Vec<PackDef>,
    rules: RulesDef,
    resources: BTreeMap<ContentId, ResourceDef>,
    hud_groups: BTreeMap<ContentId, HudGroupDef>,
    aptitudes: BTreeMap<ContentId, AptitudeDef>,
    aptitude_bounds: Option<AptitudeBounds>,
    rooms: BTreeMap<ContentId, RoomDef>,
    incidents: BTreeMap<ContentId, IncidentDef>,
    names: NamePool,
    /// Rarities, by increasing rank.
    rarities: Vec<RarityDef>,
    default_rarity: Option<ContentId>,
    items: BTreeMap<ContentId, ItemDef>,
    recipes: BTreeMap<ContentId, RecipeDef>,
    themes: BTreeMap<ContentId, ThemeDef>,
    enemies: BTreeMap<ContentId, EnemyDef>,
    loot_tables: BTreeMap<ContentId, LootTableDef>,
    exploration: Option<ExplorationDef>,
    journal: Option<JournalDef>,
    appearance: Option<AppearanceDef>,
    locations: BTreeMap<ContentId, LocationDef>,
    quests: BTreeMap<ContentId, QuestDef>,
    residents: BTreeMap<ContentId, LegendDef>,
    robots: BTreeMap<ContentId, RobotDef>,
    crates: BTreeMap<ContentId, CrateDef>,
    objectives: BTreeMap<ContentId, ObjectiveDef>,
    modes: Option<ModesDef>,
    seasons: BTreeMap<ContentId, SeasonDef>,
    texts: BTreeMap<String, BTreeMap<String, String>>,
}

impl Registry {
    /// Assembles validated packs, in load order; `None` if no pack defines `rules`.
    pub(crate) fn from_contents(contents: Vec<PackContent>) -> Option<Self> {
        let rules = contents.iter().find_map(|c| c.rules.clone())?.value;
        let mut registry = Self {
            packs: Vec::new(),
            rules,
            resources: BTreeMap::new(),
            hud_groups: BTreeMap::new(),
            aptitudes: BTreeMap::new(),
            aptitude_bounds: None,
            rooms: BTreeMap::new(),
            incidents: BTreeMap::new(),
            names: NamePool::default(),
            rarities: Vec::new(),
            default_rarity: None,
            items: BTreeMap::new(),
            recipes: BTreeMap::new(),
            themes: BTreeMap::new(),
            enemies: BTreeMap::new(),
            loot_tables: BTreeMap::new(),
            exploration: None,
            journal: None,
            appearance: None,
            locations: BTreeMap::new(),
            quests: BTreeMap::new(),
            residents: BTreeMap::new(),
            robots: BTreeMap::new(),
            crates: BTreeMap::new(),
            objectives: BTreeMap::new(),
            modes: None,
            seasons: BTreeMap::new(),
            texts: BTreeMap::new(),
        };
        for content in contents {
            registry.add(content);
        }
        registry.drop_unknown_hud_groups();
        registry.share_ids();
        registry.rank_loot();
        Some(registry)
    }

    /// Test only: the rules, to turn a mechanic off or set a value the fixtures lack.
    #[cfg(test)]
    pub(crate) fn rules_mut(&mut self) -> &mut RulesDef {
        &mut self.rules
    }

    /// Makes the references to an aptitude (main aptitude of the rooms, aptitude of the
    /// incidents, fortune aptitude) the copy held by the aptitude itself, so that the
    /// systems find it among the aptitudes of a resident by a pointer comparison
    /// ([`ContentId::is_same`]).
    fn share_ids(&mut self) {
        self.share_resource_ids();
        let aptitudes = &self.aptitudes;
        let shared = |id: &mut ContentId| {
            if let Some(def) = aptitudes.get(id) {
                *id = def.id.clone();
            }
        };
        for room in self.rooms.values_mut() {
            room.aptitude.as_mut().map(shared);
        }
        for incident in self.incidents.values_mut() {
            shared(&mut incident.resolve_aptitude);
        }
        for item in self.items.values_mut() {
            if let ItemData::Outfit { aptitude_bonus, .. } = &mut item.data {
                *aptitude_bonus = std::mem::take(aptitude_bonus)
                    .into_iter()
                    .map(|(mut id, value)| {
                        shared(&mut id);
                        (id, value)
                    })
                    .collect();
            }
        }
        self.rules.fortune_aptitude.as_mut().map(shared);
        if let Some(exploration) = &mut self.exploration {
            shared(&mut exploration.combat_aptitude);
            shared(&mut exploration.rad_aptitude);
            shared(&mut exploration.find_aptitude);
            shared(&mut exploration.cells_aptitude);
        }
        if let Some(quests) = &mut self.rules.quests {
            shared(&mut quests.attack_aptitude);
            shared(&mut quests.damage_aptitude);
            shared(&mut quests.defense_aptitude);
            shared(&mut quests.crit_aptitude);
        }
        for quest in self.quests.values_mut() {
            let dialogues = quest.rooms.iter_mut().filter_map(|r| r.dialogue.as_mut());
            for option in dialogues.flat_map(|d| &mut d.options) {
                if let Some(check) = &mut option.check {
                    shared(&mut check.aptitude);
                }
            }
        }
        if let Some(progression) = &mut self.rules.progression {
            shared(&mut progression.health_aptitude);
        }
        if let Some(family) = &mut self.rules.family {
            shared(&mut family.courtship_aptitude);
        }
    }

    /// The same for the resources the steps look up in the stocks: what the rooms
    /// produce and what the rules name.
    fn share_resource_ids(&mut self) {
        let resources = &self.resources;
        let shared = |id: &mut ContentId| {
            if let Some(def) = resources.get(id) {
                *id = def.id.clone();
            }
        };
        for room in self.rooms.values_mut() {
            if let Some(production) = &mut room.production {
                shared(&mut production.resource);
            }
        }
        shared(&mut self.rules.food_resource);
        shared(&mut self.rules.water_resource);
        shared(&mut self.rules.power_resource);
        shared(&mut self.rules.currency);
    }

    /// A resource naming an undefined group is ungrouped (the loader warns about it).
    fn drop_unknown_hud_groups(&mut self) {
        let groups = &self.hud_groups;
        for resource in self.resources.values_mut() {
            resource.hud_group.take_if(|id| !groups.contains_key(id));
        }
    }

    /// Groups of the top bar, by increasing order, then identifier.
    #[must_use]
    pub fn hud_groups(&self) -> Vec<&HudGroupDef> {
        let mut groups: Vec<&HudGroupDef> = self.hud_groups.values().collect();
        groups.sort_by_key(|group| group.order);
        groups
    }

    /// Adds the content of one pack.
    fn add(&mut self, content: PackContent) {
        self.packs.push(content.pack.value);
        for r in content.resources {
            self.resources.insert(r.value.id.clone(), r.value);
        }
        for g in content.hud_groups {
            self.hud_groups.insert(g.value.id.clone(), g.value);
        }
        for a in content.aptitudes {
            self.aptitudes.insert(a.value.id.clone(), a.value);
        }
        if self.aptitude_bounds.is_none() {
            self.aptitude_bounds = content.aptitude_bounds.map(|b| b.value);
        }
        for r in content.rooms {
            self.rooms.insert(r.value.id.clone(), r.value);
        }
        for i in content.incidents {
            self.incidents.insert(i.value.id.clone(), i.value);
        }
        self.names.female.extend(content.names.female);
        self.names.shelters.extend(content.names.shelters);
        self.names.male.extend(content.names.male);
        self.names.last.extend(content.names.last);
        if let Some(file) = content.rarities {
            self.default_rarity = Some(file.value.default);
            self.rarities = file.value.rarities;
            self.rarities.sort_by_key(|rarity| rarity.rank);
        }
        for i in content.items {
            self.items.insert(i.value.id.clone(), i.value);
        }
        for r in content.recipes {
            self.recipes.insert(r.value.id.clone(), r.value);
        }
        for t in content.themes {
            self.themes.insert(t.value.id.clone(), t.value);
        }
        for e in content.enemies {
            self.enemies.insert(e.value.id.clone(), e.value);
        }
        for t in content.loot_tables {
            self.loot_tables.insert(t.value.id.clone(), t.value);
        }
        if let Some(file) = content.exploration {
            self.exploration = Some(file.value);
        }
        if let Some(file) = content.appearance {
            self.appearance = Some(file.value);
        }
        if let Some(file) = content.journal {
            self.journal = Some(file.value);
        }
        for l in content.locations {
            self.locations.insert(l.value.id.clone(), l.value);
        }
        for q in content.quests {
            self.quests.insert(q.value.id.clone(), q.value);
        }
        for r in content.residents {
            self.residents.insert(r.value.id.clone(), r.value);
        }
        for r in content.robots {
            self.robots.insert(r.value.id.clone(), r.value);
        }
        for c in content.crates {
            self.crates.insert(c.value.id.clone(), c.value);
        }
        for o in content.objectives {
            self.objectives.insert(o.value.id.clone(), o.value);
        }
        if let Some(file) = content.modes {
            self.modes = Some(file.value);
        }
        for s in content.seasons {
            self.seasons.insert(s.value.id.clone(), s.value);
        }
        for (language, file) in content.localization {
            self.texts.entry(language).or_default().extend(file.value);
        }
    }

    /// Writes in each loot entry the rank of what it gives (see [`LootEntry::rank`]).
    fn rank_loot(&mut self) {
        let mut tables = std::mem::take(&mut self.loot_tables);
        for entry in tables.values_mut().flat_map(|table| &mut table.entries) {
            entry.rank = loot::rank_of(self, &entry.result);
        }
        self.loot_tables = tables;
    }

    /// Enemy type `id`.
    #[must_use]
    pub fn enemy(&self, id: &ContentId) -> Option<&EnemyDef> {
        self.enemies.get(id)
    }

    /// Every enemy type, by identifier.
    pub fn enemies(&self) -> impl Iterator<Item = &EnemyDef> {
        self.enemies.values()
    }

    /// Loot table `id`.
    #[must_use]
    pub fn loot_table(&self, id: &ContentId) -> Option<&LootTableDef> {
        self.loot_tables.get(id)
    }

    /// Every loot table, by identifier.
    pub fn loot_tables(&self) -> impl Iterator<Item = &LootTableDef> {
        self.loot_tables.values()
    }

    /// The exploration, if a pack defines it.
    #[must_use]
    pub const fn exploration(&self) -> Option<&ExplorationDef> {
        self.exploration.as_ref()
    }

    /// What a resident can look like, if a pack defines it.
    #[must_use]
    pub const fn appearance(&self) -> Option<&AppearanceDef> {
        self.appearance.as_ref()
    }

    /// The journal texts, if a pack defines them.
    #[must_use]
    pub const fn journal(&self) -> Option<&JournalDef> {
        self.journal.as_ref()
    }

    /// Location `id`.
    #[must_use]
    pub fn location(&self, id: &ContentId) -> Option<&LocationDef> {
        self.locations.get(id)
    }

    /// Every location, by identifier.
    pub fn locations(&self) -> impl Iterator<Item = &LocationDef> {
        self.locations.values()
    }

    /// Quest `id`.
    #[must_use]
    pub fn quest(&self, id: &ContentId) -> Option<&QuestDef> {
        self.quests.get(id)
    }

    /// Every quest, by identifier.
    pub fn quests(&self) -> impl Iterator<Item = &QuestDef> {
        self.quests.values()
    }

    /// Legendary resident `id`.
    #[must_use]
    pub fn legend(&self, id: &ContentId) -> Option<&LegendDef> {
        self.residents.get(id)
    }

    /// Legendary residents, by identifier.
    pub fn legends(&self) -> impl Iterator<Item = &LegendDef> {
        self.residents.values()
    }

    /// Robot type `id`.
    #[must_use]
    pub fn robot(&self, id: &ContentId) -> Option<&RobotDef> {
        self.robots.get(id)
    }

    /// Every service robot, by identifier.
    pub fn robots(&self) -> impl Iterator<Item = &RobotDef> {
        self.robots.values()
    }

    /// Crate `id`.
    #[must_use]
    pub fn supply_crate(&self, id: &ContentId) -> Option<&CrateDef> {
        self.crates.get(id)
    }

    /// Every crate, by identifier.
    pub fn crates(&self) -> impl Iterator<Item = &CrateDef> {
        self.crates.values()
    }

    /// Objective or achievement `id`.
    #[must_use]
    pub fn objective(&self, id: &ContentId) -> Option<&ObjectiveDef> {
        self.objectives.get(id)
    }

    /// Every objective and achievement, by identifier.
    pub fn objectives(&self) -> impl Iterator<Item = &ObjectiveDef> {
        self.objectives.values()
    }

    /// True if a pack defines an objective: the counters are only kept then.
    pub(crate) fn has_objectives(&self) -> bool {
        !self.objectives.is_empty()
    }

    /// The game modes, if a pack defines them.
    #[must_use]
    pub const fn modes(&self) -> Option<&ModesDef> {
        self.modes.as_ref()
    }

    /// Modifiers of the mode `id` (`None`: the default mode); neutral without modes.
    #[must_use]
    pub fn modifiers(&self, id: Option<&ContentId>) -> Modifiers {
        let Some(modes) = &self.modes else {
            return Modifiers::NEUTRAL;
        };
        let id = id.unwrap_or(&modes.default);
        modes
            .modes
            .iter()
            .find(|mode| &mode.id == id)
            .map_or(Modifiers::NEUTRAL, |mode| mode.modifiers)
    }

    /// Season `id`.
    #[must_use]
    pub fn season(&self, id: &ContentId) -> Option<&SeasonDef> {
        self.seasons.get(id)
    }

    /// Every season, by identifier.
    pub fn seasons(&self) -> impl Iterator<Item = &SeasonDef> {
        self.seasons.values()
    }

    #[cfg(test)]
    pub(crate) fn incident_mut(&mut self, id: &ContentId) -> &mut IncidentDef {
        self.incidents.get_mut(id).expect("incident")
    }

    #[cfg(test)]
    pub(crate) fn room_mut(&mut self, id: &ContentId) -> &mut RoomDef {
        self.rooms.get_mut(id).expect("room")
    }

    #[cfg(test)]
    pub(crate) fn loot_table_mut(&mut self, id: &ContentId) -> Option<&mut LootTableDef> {
        self.loot_tables.get_mut(id)
    }

    #[cfg(test)]
    pub(crate) fn objective_mut(&mut self, id: &ContentId) -> Option<&mut ObjectiveDef> {
        self.objectives.get_mut(id)
    }

    #[cfg(test)]
    pub(crate) fn modifiers_mut(&mut self, id: &ContentId) -> &mut Modifiers {
        let modes = self.modes.as_mut().expect("modes");
        let mode = modes.modes.iter_mut().find(|mode| &mode.id == id);
        &mut mode.expect("mode").modifiers
    }

    #[cfg(test)]
    pub(crate) fn season_mut(&mut self, id: &ContentId) -> Option<&mut SeasonDef> {
        self.seasons.get_mut(id)
    }

    #[cfg(test)]
    pub(crate) fn crate_mut(&mut self, id: &ContentId) -> Option<&mut CrateDef> {
        self.crates.get_mut(id)
    }

    /// Loaded packs, in load order (dependencies first).
    #[must_use]
    pub fn packs(&self) -> &[PackDef] {
        &self.packs
    }

    /// Global parameters.
    #[must_use]
    pub const fn rules(&self) -> &RulesDef {
        &self.rules
    }

    /// Resource `id`.
    #[must_use]
    pub fn resource(&self, id: &ContentId) -> Option<&ResourceDef> {
        self.resources.get(id)
    }

    /// Every resource, by identifier.
    pub fn resources(&self) -> impl Iterator<Item = &ResourceDef> {
        self.resources.values()
    }

    /// Aptitude `id`.
    #[must_use]
    pub fn aptitude(&self, id: &ContentId) -> Option<&AptitudeDef> {
        self.aptitudes.get(id)
    }

    /// Every aptitude, by identifier.
    pub fn aptitudes(&self) -> impl Iterator<Item = &AptitudeDef> {
        self.aptitudes.values()
    }

    /// Bounds of the aptitude values, if a pack defines aptitudes.
    #[must_use]
    pub const fn aptitude_bounds(&self) -> Option<&AptitudeBounds> {
        self.aptitude_bounds.as_ref()
    }

    /// Room type `id`.
    #[must_use]
    pub fn room(&self, id: &ContentId) -> Option<&RoomDef> {
        self.rooms.get(id)
    }

    /// Every room type, by identifier.
    pub fn rooms(&self) -> impl Iterator<Item = &RoomDef> {
        self.rooms.values()
    }

    /// The room type of category `entrance`. The loader guarantees exactly one.
    #[must_use]
    pub fn entrance(&self) -> Option<&RoomDef> {
        self.rooms
            .values()
            .find(|room| room.category == RoomCategory::Entrance)
    }

    /// Incident type `id`.
    #[must_use]
    pub fn incident(&self, id: &ContentId) -> Option<&IncidentDef> {
        self.incidents.get(id)
    }

    /// Every incident type, by identifier.
    pub fn incidents(&self) -> impl Iterator<Item = &IncidentDef> {
        self.incidents.values()
    }

    /// Names of the residents.
    #[must_use]
    pub const fn names(&self) -> &NamePool {
        &self.names
    }

    /// Every rarity, by increasing rank; none without `rarities.json`.
    pub fn rarities(&self) -> impl Iterator<Item = &RarityDef> {
        self.rarities.iter()
    }

    /// Rarity `id`.
    #[must_use]
    pub fn rarity(&self, id: &ContentId) -> Option<&RarityDef> {
        self.rarities.iter().find(|rarity| &rarity.id == id)
    }

    /// Rarity of the residents that have none; `None` without `rarities.json`.
    #[must_use]
    pub fn default_rarity(&self) -> Option<&RarityDef> {
        self.rarity(self.default_rarity.as_ref()?)
    }

    /// Item `id`.
    #[must_use]
    pub fn item(&self, id: &ContentId) -> Option<&ItemDef> {
        self.items.get(id)
    }

    /// Every item, by identifier.
    pub fn items(&self) -> impl Iterator<Item = &ItemDef> {
        self.items.values()
    }

    /// Recipe `id`.
    #[must_use]
    pub fn recipe(&self, id: &ContentId) -> Option<&RecipeDef> {
        self.recipes.get(id)
    }

    /// Every recipe, by identifier.
    pub fn recipes(&self) -> impl Iterator<Item = &RecipeDef> {
        self.recipes.values()
    }

    /// Room theme `id`.
    #[must_use]
    pub fn theme(&self, id: &ContentId) -> Option<&ThemeDef> {
        self.themes.get(id)
    }

    /// Every room theme, by identifier.
    pub fn themes(&self) -> impl Iterator<Item = &ThemeDef> {
        self.themes.values()
    }

    /// Text of `key` in `language`, or in English if the language lacks it.
    #[must_use]
    pub fn text(&self, language: &str, key: &str) -> Option<&str> {
        let in_language = self.texts.get(language).and_then(|keys| keys.get(key));
        let reference = crate::data::validate::REFERENCE_LANGUAGE;
        in_language
            .or_else(|| self.texts.get(reference).and_then(|keys| keys.get(key)))
            .map(String::as_str)
    }

    /// Every text of `language` (without the English fallback), sorted by key: the keys a
    /// display can translate in this language.
    pub fn texts(&self, language: &str) -> impl Iterator<Item = (&str, &str)> {
        self.texts
            .get(language)
            .into_iter()
            .flatten()
            .map(|(key, text)| (key.as_str(), text.as_str()))
    }

    /// Languages that have at least one text, sorted.
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.texts.keys().map(String::as_str)
    }
}
