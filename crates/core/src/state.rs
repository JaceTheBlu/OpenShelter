//! `GameState`: everything a saved game holds (docs/ARCHITECTURE.md § 3 and § 5).
//!
//! Collections are ordered (`BTreeMap`), so the JSON serialization is canonical and
//! [`GameState::hash`] is stable across runs and platforms.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use serde::{Deserialize, Serialize};

use crate::data::Registry;
use crate::data::defs::ItemData;
use crate::error::{DataError, DataErrorKind};
use crate::ids::{ContentId, ElevatorId, ItemId, ResidentId, RobotId, RoomId, TeamId};
use crate::model::{
    CalendarDate, Cell, Courtship, Craft, Elevator, EquipSlot, Expedition, ExpeditionPhase, Fallen,
    FallenPlace, Gear, Grid, Incident, Item, ObjectiveSlot, Occupant, QuestRecord, QuestTeam,
    Resident, Robot, Room, StatKey, Visitor,
};
use crate::units::{Milli, Ms};

pub(crate) mod cache;

pub(crate) use cache::Cache;

/// Floor of the entrance (GAME_RULES § 1.1).
const ENTRANCE_FLOOR: u8 = 0;
/// Leftmost column of the entrance (GAME_RULES § 1.1).
const ENTRANCE_COLUMN: u8 = 0;
/// Column of the elevator placed at the start of a game (GAME_RULES § 1.1).
const FIRST_ELEVATOR_COLUMN: u8 = 3;

/// FNV-1a 64-bit offset basis.
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// The whole state of a game. Instances never copy the values of their definitions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameState {
    /// Game time elapsed since the start of the game.
    pub(crate) time: Ms,
    /// Next instance identifier to hand out ([`GameState::next_id`]).
    pub(crate) next_id: u32,
    /// Stock of each resource; a resource absent from the map has a stock of 0.
    pub(crate) stocks: BTreeMap<ContentId, Milli>,
    /// Rooms, the entrance included.
    pub(crate) rooms: BTreeMap<RoomId, Room>,
    /// Elevators.
    pub(crate) elevators: BTreeMap<ElevatorId, Elevator>,
    /// Residents.
    pub(crate) residents: BTreeMap<ResidentId, Resident>,
    /// Highest population the shelter has had (GAME_RULES § 7).
    pub(crate) max_population_reached: u32,
    /// Highest population whose room unlocks were announced (`RoomUnlocked`, GAME_RULES
    /// § 7): the unlocks of the starting population are not announced.
    pub(crate) announced_population: u32,
    /// Incidents in progress, by room: at most one per room (GAME_RULES § 6).
    pub(crate) incidents: BTreeMap<RoomId, Incident>,
    /// Courtships in progress, by housing room (GAME_RULES § 9.4).
    pub(crate) courtships: BTreeMap<RoomId, Courtship>,
    /// Residents who fell and can be revived (GAME_RULES § 9.8).
    pub(crate) fallen: BTreeMap<ResidentId, Fallen>,
    /// Every item of the shelter, stored or equipped (GAME_RULES § 10.1).
    pub(crate) items: BTreeMap<ItemId, Item>,
    /// Crafts in progress, by workshop (GAME_RULES § 10.5).
    pub(crate) crafts: BTreeMap<RoomId, Craft>,
    /// Recipes whose plan the shelter has (§ 10.6).
    pub(crate) known_plans: BTreeSet<ContentId>,
    /// Room themes the shelter owns, for good (§ 10.7).
    pub(crate) themes_owned: BTreeSet<ContentId>,
    /// Explorations, by explorer (§ 11.3).
    pub(crate) expeditions: BTreeMap<ResidentId, Expedition>,
    /// Successes of the quests done (§ 11.7).
    pub(crate) quests_done: BTreeMap<ContentId, QuestRecord>,
    /// Legendary residents ever met (§ 13.4): never twice.
    pub(crate) legends_met: std::collections::BTreeSet<ContentId>,
    /// Teams on a quest (§ 11.7).
    pub(crate) quest_teams: BTreeMap<TeamId, QuestTeam>,
    /// Service robots (§ 12.2).
    pub(crate) robots: BTreeMap<RobotId, Robot>,
    /// Crates held, by type (§ 12.3).
    pub(crate) crates: BTreeMap<ContentId, u32>,
    /// Counters of what the objectives measure (§ 12.4).
    pub(crate) stats: BTreeMap<StatKey, u64>,
    /// Slots of the daily objectives.
    pub(crate) objectives: Vec<ObjectiveSlot>,
    /// Game time from which a new draw can be asked.
    pub(crate) objective_reroll_ready_at: Ms,
    /// Achievements obtained.
    pub(crate) achievements: BTreeSet<ContentId>,
    /// Mode of the game (§ 12.5); `None`: the default mode. Never changes.
    pub(crate) mode: Option<ContentId>,
    /// The rare visitor (§ 12.6).
    pub(crate) visitor: Option<Visitor>,
    /// Last date sent by the host (§ 12.8).
    pub(crate) calendar: Option<CalendarDate>,
    /// Occurrences of seasons whose gift was given, by season and starting year.
    pub(crate) season_gifts: BTreeSet<(ContentId, u16)>,
    /// Seasons of the current date (§ 12.8).
    pub(crate) active_seasons: BTreeSet<ContentId>,
    /// Name of the shelter chosen by the player (§ 14.1); empty: never named.
    pub(crate) shelter_name: String,
    /// The welcome tutorial of this game is over or its resident came (§ 14.5).
    pub(crate) tutorial_over: bool,
    /// Values derived from the rest of the state, never saved (docs/PERFORMANCE.md § 4).
    #[serde(skip)]
    pub(crate) cache: Cache,
}

impl GameState {
    /// Name of the shelter (GAME_RULES § 14.1); empty if it was never named.
    #[must_use]
    pub fn shelter_name(&self) -> &str {
        &self.shelter_name
    }

    /// State at the start of a game (GAME_RULES § 1.1 and § 5): starting stocks and
    /// currency, the entrance on columns 0 to 2 of floor 0 and an elevator in column 3.
    ///
    /// # Errors
    /// Returns a [`DataError`] if `registry` has no entrance room type (the loader refuses
    /// such packs, so this does not happen with loaded content).
    pub(crate) fn new(registry: &Registry) -> Result<Self, DataError> {
        let rules = registry.rules();
        let mut stocks = rules.starting_stock.clone();
        stocks.insert(rules.currency.clone(), rules.starting_cells);
        let Some(entrance) = registry.entrance() else {
            return Err(DataError {
                file: crate::data::PACKS_DIR.to_owned(),
                field: crate::data::WHOLE_FILE.to_owned(),
                kind: DataErrorKind::EntranceCount { found: 0 },
            });
        };
        let mut state = Self {
            time: Ms::ZERO,
            next_id: 1,
            stocks,
            rooms: BTreeMap::new(),
            elevators: BTreeMap::new(),
            residents: BTreeMap::new(),
            max_population_reached: 0,
            announced_population: 0,
            incidents: BTreeMap::new(),
            courtships: BTreeMap::new(),
            fallen: BTreeMap::new(),
            items: BTreeMap::new(),
            crafts: BTreeMap::new(),
            known_plans: BTreeSet::new(),
            themes_owned: BTreeSet::new(),
            expeditions: BTreeMap::new(),
            quests_done: BTreeMap::new(),
            legends_met: std::collections::BTreeSet::new(),
            quest_teams: BTreeMap::new(),
            robots: BTreeMap::new(),
            crates: BTreeMap::new(),
            stats: BTreeMap::new(),
            objectives: Vec::new(),
            objective_reroll_ready_at: Ms::ZERO,
            achievements: BTreeSet::new(),
            mode: None,
            visitor: None,
            calendar: None,
            season_gifts: BTreeSet::new(),
            active_seasons: BTreeSet::new(),
            shelter_name: String::new(),
            tutorial_over: false,
            cache: Cache::default(),
        };
        let room = RoomId(state.next_id());
        let entrance = Room::new(room, entrance.id.clone(), ENTRANCE_COLUMN, ENTRANCE_FLOOR);
        state.rooms.insert(room, entrance);
        let elevator = ElevatorId(state.next_id());
        state.elevators.insert(
            elevator,
            Elevator {
                id: elevator,
                floor: ENTRANCE_FLOOR,
                column: FIRST_ELEVATOR_COLUMN,
            },
        );
        state.rebuild_cache(registry);
        Ok(state)
    }

    /// Moves `resident` to `room` (`None`: the entrance), keeping `Resident::room` and
    /// `Room::residents` in step. The caller checked the resident and the room.
    pub(crate) fn assign(&mut self, resident: ResidentId, room: Option<RoomId>) {
        let Some(instance) = self.residents.get_mut(&resident) else {
            return;
        };
        let previous = std::mem::replace(&mut instance.room, room);
        if previous != room {
            // Leaving a room loses the advance of its training (GAME_RULES § 9.3).
            instance.training_elapsed = Ms::ZERO;
            // And ends its courtship (§ 9.4).
            if let Some(old) = previous
                && self
                    .courtships
                    .get(&old)
                    .is_some_and(|courtship| courtship.involves(resident))
            {
                self.courtships.remove(&old);
            }
        }
        if let Some(old) = previous.and_then(|id| self.rooms.get_mut(&id)) {
            old.residents.remove(&resident);
        }
        if let Some(new) = room.and_then(|id| self.rooms.get_mut(&id)) {
            new.residents.insert(resident);
        }
    }

    /// Removes `resident` from the shelter and from its room, for good.
    pub(crate) fn remove_resident(&mut self, resident: ResidentId) {
        self.assign(resident, None);
        self.residents.remove(&resident);
        self.expeditions.remove(&resident);
        self.end_bonds_with(resident);
    }

    /// Ends the bond of every resident, fallen ones included, whose partner is `gone`.
    pub(crate) fn end_bonds_with(&mut self, gone: ResidentId) {
        let fallen = self.fallen.values_mut().map(|fallen| &mut fallen.resident);
        for other in self.residents.values_mut().chain(fallen) {
            if other.bond.is_some_and(|bond| bond.partner == gone) {
                other.bond = None;
            }
        }
    }

    /// Moves `resident`, at 0 health, to the fallen (GAME_RULES § 9.8). Its bond and that
    /// of its partner are kept: it may be revived (docs/QUESTIONS.md Q-081).
    pub(crate) fn fall(&mut self, resident: ResidentId) {
        let room = self.residents.get(&resident).and_then(|person| person.room);
        // The report of an exploration already over goes with its explorer.
        if let Some(expedition) = self.expeditions.get(&resident)
            && expedition.phase == ExpeditionPhase::Returned
        {
            self.expeditions.remove(&resident);
        }
        self.fall_at(resident, room.map(FallenPlace::Room));
    }

    /// Moves `resident`, at 0 health outside, to the fallen (§ 11.0).
    pub(crate) fn fall_outside(&mut self, resident: ResidentId) {
        self.fall_at(resident, Some(FallenPlace::Outside));
    }

    pub(crate) fn fall_at(&mut self, resident: ResidentId, place: Option<FallenPlace>) {
        self.assign(resident, None);
        if let Some(mut person) = self.residents.remove(&resident) {
            person.away = None;
            let fallen = Fallen {
                resident: person,
                fell_at: self.time,
                place,
            };
            self.fallen.insert(resident, fallen);
        }
    }

    /// Adds `resident` and raises the highest population reached if needed.
    pub(crate) fn add_resident(&mut self, resident: Resident) {
        self.residents.insert(resident.id, resident);
        self.max_population_reached = self.max_population_reached.max(self.population());
    }

    /// Makes the identifiers of the state (aptitudes of the residents, types of the rooms
    /// and of the incidents, resources of the stocks) the copies held by `registry` after
    /// loading a save, as for a new game: the systems then find them by a pointer
    /// comparison (`ContentId::is_same`, docs/PERFORMANCE.md § 4.2, measured by
    /// `bench_offline`).
    pub(crate) fn share_ids(&mut self, registry: &Registry) {
        let fallen = self.fallen.values_mut().map(|fallen| &mut fallen.resident);
        for resident in self.residents.values_mut().chain(fallen) {
            resident
                .aptitudes
                .share_ids(|id| registry.aptitude(id).map(|def| &def.id));
            if let Some(def) = resident.rarity.as_ref().and_then(|id| registry.rarity(id)) {
                resident.rarity = Some(def.id.clone());
            }
        }
        for room in self.rooms.values_mut() {
            if let Some(def) = registry.room(&room.def) {
                room.def = def.id.clone();
            }
        }
        for incident in self.incidents.values_mut() {
            if let Some(def) = registry.incident(&incident.def) {
                incident.def = def.id.clone();
            }
        }
        for item in self.items.values_mut() {
            if let Some(def) = registry.item(&item.def) {
                item.def = def.id.clone();
            }
        }
        self.stocks = std::mem::take(&mut self.stocks)
            .into_iter()
            .map(|(id, stock)| match registry.resource(&id) {
                Some(def) => (def.id.clone(), stock),
                None => (id, stock),
            })
            .collect();
    }

    /// Game time elapsed since the start of the game.
    #[must_use]
    pub const fn time(&self) -> Ms {
        self.time
    }

    /// Stock of `resource` (0 if the shelter never had any).
    #[must_use]
    pub fn stock(&self, resource: &ContentId) -> Milli {
        self.stocks.get(resource).copied().unwrap_or(Milli::ZERO)
    }

    /// Every stock held, by resource identifier.
    pub fn stocks(&self) -> impl Iterator<Item = (&ContentId, Milli)> {
        self.stocks.iter().map(|(id, stock)| (id, *stock))
    }

    /// Every room, the entrance included, by identifier.
    pub fn rooms(&self) -> impl Iterator<Item = &Room> {
        self.rooms.values()
    }

    /// Room `id`.
    #[must_use]
    pub fn room(&self, id: RoomId) -> Option<&Room> {
        self.rooms.get(&id)
    }

    /// Every elevator, by identifier.
    pub fn elevators(&self) -> impl Iterator<Item = &Elevator> {
        self.elevators.values()
    }

    /// Elevator `id`.
    #[must_use]
    pub fn elevator(&self, id: ElevatorId) -> Option<&Elevator> {
        self.elevators.get(&id)
    }

    /// The grid and the occupant of each cell.
    #[must_use]
    pub const fn grid(&self) -> &Grid {
        &self.cache.grid
    }

    /// True if the cell of `column` on `floor` is inside the grid and free.
    #[must_use]
    pub fn is_cell_free(&self, column: u8, floor: u8) -> bool {
        self.cache.grid.is_cell_free(Cell::new(column, floor))
    }

    /// Room that covers the cell of `column` on `floor`, if any.
    #[must_use]
    pub fn room_at(&self, column: u8, floor: u8) -> Option<&Room> {
        match self.cache.grid.occupant(Cell::new(column, floor))? {
            Occupant::Room(id) => self.rooms.get(&id),
            Occupant::Elevator(_) => None,
        }
    }

    /// What touches room `room` on its floor: the occupant of the cell just left of it,
    /// then of the cell just right of it. Empty for an unknown room.
    #[must_use]
    pub fn neighbors(&self, room: RoomId) -> Vec<Occupant> {
        let Some(room) = self.rooms.get(&room) else {
            return Vec::new();
        };
        let left = room.column.checked_sub(1);
        let right = room.column.checked_add(room.width());
        [left, right]
            .into_iter()
            .flatten()
            .filter_map(|column| self.cache.grid.occupant(Cell::new(column, room.floor)))
            .collect()
    }

    /// Every resident, by identifier.
    pub fn residents(&self) -> impl Iterator<Item = &Resident> {
        self.residents.values()
    }

    /// Resident `id`.
    #[must_use]
    pub fn resident(&self, id: ResidentId) -> Option<&Resident> {
        self.residents.get(&id)
    }

    /// Number of residents of the shelter.
    #[must_use]
    pub fn population(&self) -> u32 {
        u32::try_from(self.residents.len()).unwrap_or(u32::MAX)
    }

    /// Residents out of the shelter: they count in the population but do not consume
    /// (§ 11.0).
    #[must_use]
    pub fn away_count(&self) -> u32 {
        let explorers = self.expeditions.values().filter(|e| e.is_outside()).count();
        let questing = self
            .quest_teams
            .values()
            .flat_map(|team| &team.members)
            .filter(|member| self.residents.contains_key(member))
            .count();
        u32::try_from(explorers.saturating_add(questing)).unwrap_or(u32::MAX)
    }

    /// Every service robot, by identifier.
    pub fn robots(&self) -> impl Iterator<Item = &Robot> {
        self.robots.values()
    }

    /// Robot `id`.
    #[must_use]
    pub fn robot(&self, id: RobotId) -> Option<&Robot> {
        self.robots.get(&id)
    }

    /// Crates of type `supply` held.
    #[must_use]
    pub fn crate_count(&self, supply: &ContentId) -> u32 {
        self.crates.get(supply).copied().unwrap_or(0)
    }

    /// Crates held, by type.
    #[must_use]
    pub const fn crates(&self) -> &BTreeMap<ContentId, u32> {
        &self.crates
    }

    /// Value of the counter `key` (GAME_RULES § 12.4).
    #[must_use]
    pub fn stat(&self, key: &str) -> u64 {
        self.stats.get(key).copied().unwrap_or(0)
    }

    /// Slots of the daily objectives.
    #[must_use]
    pub fn objectives(&self) -> &[ObjectiveSlot] {
        &self.objectives
    }

    /// Game time from which a new objective can be asked.
    #[must_use]
    pub const fn objective_reroll_ready_at(&self) -> Ms {
        self.objective_reroll_ready_at
    }

    /// Achievements obtained (GAME_RULES § 12.4).
    #[must_use]
    pub const fn achievements(&self) -> &BTreeSet<ContentId> {
        &self.achievements
    }

    /// Mode chosen at the start of the game; `None`: the default mode.
    #[must_use]
    pub const fn mode(&self) -> Option<&ContentId> {
        self.mode.as_ref()
    }

    /// The rare visitor, if one is there.
    #[must_use]
    pub const fn visitor(&self) -> Option<Visitor> {
        self.visitor
    }

    /// Last date sent by the host; `None` before the first one.
    #[must_use]
    pub const fn calendar(&self) -> Option<CalendarDate> {
        self.calendar
    }

    /// Seasons of that date.
    #[must_use]
    pub const fn active_seasons(&self) -> &BTreeSet<ContentId> {
        &self.active_seasons
    }

    /// Every team on a quest, by identifier.
    pub fn quest_teams(&self) -> impl Iterator<Item = &QuestTeam> {
        self.quest_teams.values()
    }

    /// Team `id`.
    #[must_use]
    pub fn quest_team(&self, id: TeamId) -> Option<&QuestTeam> {
        self.quest_teams.get(&id)
    }

    /// Every exploration, over or not, by explorer.
    pub fn expeditions(&self) -> impl Iterator<Item = &Expedition> {
        self.expeditions.values()
    }

    /// Exploration of `resident`, over or not.
    #[must_use]
    pub fn expedition(&self, resident: ResidentId) -> Option<&Expedition> {
        self.expeditions.get(&resident)
    }

    /// Population capacity (cached, GAME_RULES § 3.3).
    #[must_use]
    pub const fn population_capacity(&self) -> u32 {
        self.cache.population_capacity
    }

    /// Distance of `room` to the nearest room producing power, in cells walked (cached,
    /// GAME_RULES § 2.4); `None` if it cannot reach any.
    #[must_use]
    pub fn generator_distance(&self, room: RoomId) -> Option<u32> {
        self.cache.generator_distance.get(&room).copied()
    }

    /// Storage capacity of `resource` (cached, GAME_RULES § 2.2); `None`: unlimited.
    #[must_use]
    pub fn storage_capacity(&self, resource: &ContentId) -> Option<Milli> {
        self.cache.storage_capacity.get(resource).copied()
    }

    /// Item `id`, stored or equipped.
    #[must_use]
    pub fn item(&self, id: ItemId) -> Option<&Item> {
        self.items.get(&id)
    }

    /// Every item, stored or equipped, by identifier.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.items.values()
    }

    /// Items equipped by the residents, fallen ones included.
    fn equipped_items(&self) -> impl Iterator<Item = ItemId> {
        let fallen = self.fallen.values().map(|fallen| &fallen.resident);
        self.residents
            .values()
            .chain(fallen)
            .flat_map(|resident| [resident.weapon, resident.outfit, resident.pet])
            .flatten()
    }

    /// True if a resident, fallen ones included, has `item` equipped.
    #[must_use]
    pub fn is_equipped(&self, item: ItemId) -> bool {
        self.equipped_items().any(|equipped| equipped == item)
    }

    /// Items in the inventory, not equipped, by identifier (GAME_RULES § 10.2).
    pub(crate) fn stored_items(&self) -> impl Iterator<Item = &Item> {
        let equipped: BTreeSet<ItemId> = self.equipped_items().collect();
        self.items
            .values()
            .filter(move |item| !equipped.contains(&item.id))
    }

    /// Puts `item` in the `slot` of `resident` (`None`: empties it); returns what it held.
    /// The caller checked the resident and the item.
    pub(crate) fn set_slot(
        &mut self,
        registry: &Registry,
        resident: ResidentId,
        slot: EquipSlot,
        item: Option<ItemId>,
    ) -> Option<ItemId> {
        let person = self.residents.get_mut(&resident)?;
        let held = match slot {
            EquipSlot::Weapon => &mut person.weapon,
            EquipSlot::Outfit => &mut person.outfit,
            EquipSlot::Pet => &mut person.pet,
        };
        let previous = std::mem::replace(held, item);
        refresh_gear(&self.items, registry, person);
        previous
    }

    /// Recomputes what the equipment of every resident gives.
    pub(crate) fn refresh_all_gear(&mut self, registry: &Registry) {
        let fallen = self.fallen.values_mut().map(|fallen| &mut fallen.resident);
        for resident in self.residents.values_mut().chain(fallen) {
            refresh_gear(&self.items, registry, resident);
        }
    }

    /// Places of the inventory (cached, GAME_RULES § 10.2).
    #[must_use]
    pub const fn inventory_capacity(&self) -> u32 {
        self.cache.inventory_capacity
    }

    /// True if no item can be received (GAME_RULES § 10.2).
    #[must_use]
    pub fn is_inventory_full(&self) -> bool {
        let stored = u32::try_from(self.stored_items().count()).unwrap_or(u32::MAX);
        stored >= self.inventory_capacity()
    }

    /// Craft in progress in `room` (GAME_RULES § 10.5).
    #[must_use]
    pub fn craft(&self, room: RoomId) -> Option<&Craft> {
        self.crafts.get(&room)
    }

    /// Every craft in progress, by workshop.
    pub fn crafts(&self) -> impl Iterator<Item = (RoomId, &Craft)> {
        self.crafts.iter().map(|(room, craft)| (*room, craft))
    }

    /// Recipes whose plan the shelter has, by identifier (§ 10.6).
    pub fn known_plans(&self) -> impl Iterator<Item = &ContentId> {
        self.known_plans.iter()
    }

    /// Room themes the shelter owns, by identifier (§ 10.7).
    pub fn themes_owned(&self) -> impl Iterator<Item = &ContentId> {
        self.themes_owned.iter()
    }

    /// True if the shelter owns the room theme `theme` (§ 10.7).
    #[must_use]
    pub fn owns_theme(&self, theme: &ContentId) -> bool {
        self.themes_owned.contains(theme)
    }

    /// Fallen residents, by identifier.
    pub fn fallen(&self) -> impl Iterator<Item = &Fallen> {
        self.fallen.values()
    }

    /// The fallen resident `id`.
    #[must_use]
    pub fn fallen_resident(&self, id: ResidentId) -> Option<&Fallen> {
        self.fallen.get(&id)
    }

    /// Courtship in progress in `room` (GAME_RULES § 9.4).
    #[must_use]
    pub fn courtship(&self, room: RoomId) -> Option<&Courtship> {
        self.courtships.get(&room)
    }

    /// Population plus the pregnancies in progress (GAME_RULES § 9.0).
    #[must_use]
    pub fn occupancy(&self) -> u32 {
        let pregnancies = self.residents().filter(|r| r.pregnancy().is_some()).count();
        self.population()
            .saturating_add(u32::try_from(pregnancies).unwrap_or(u32::MAX))
    }

    /// Highest population the shelter has had (GAME_RULES § 7).
    #[must_use]
    pub const fn max_population_reached(&self) -> u32 {
        self.max_population_reached
    }

    /// Highest population whose room unlocks were announced (GAME_RULES § 7).
    #[must_use]
    pub const fn announced_population(&self) -> u32 {
        self.announced_population
    }

    /// Every incident in progress, by room.
    pub fn incidents(&self) -> impl Iterator<Item = (RoomId, &Incident)> {
        self.incidents
            .iter()
            .map(|(room, incident)| (*room, incident))
    }

    /// Incident in progress in `room`, if any.
    #[must_use]
    pub fn incident(&self, room: RoomId) -> Option<&Incident> {
        self.incidents.get(&room)
    }

    /// True if an incident is in progress in `room`.
    #[must_use]
    pub fn has_incident(&self, room: RoomId) -> bool {
        self.incidents.contains_key(&room)
    }

    /// Removes `amount` from the stock of `resource`, never below 0. The caller checked the
    /// stock.
    pub(crate) fn take(&mut self, resource: &ContentId, amount: Milli) {
        if let Some(stock) = self.stocks.get_mut(resource) {
            *stock = (*stock - amount).max(Milli::ZERO);
        }
    }

    /// Removes `cost` from the currency; the caller checked that the player can pay.
    pub(crate) fn pay(&mut self, registry: &Registry, cost: Milli) {
        let currency = &registry.rules().currency;
        let stock = self.stocks.entry(currency.clone()).or_insert(Milli::ZERO);
        *stock -= cost;
    }

    /// Adds `amount` to the stock of `resource`, up to its storage capacity (GAME_RULES
    /// § 2.2); returns what was added (the rest is lost). Never lowers a stock.
    pub(crate) fn store(&mut self, resource: &ContentId, amount: Milli) -> Milli {
        let capacity = self.storage_capacity(resource);
        let room = |stock: Milli| {
            capacity.map_or(amount, |capacity| {
                (capacity - stock).max(Milli::ZERO).min(amount)
            })
        };
        // One search of the stock, the identifier copied only for a new one
        // (docs/PERFORMANCE.md § 4.1, measured by `bench_offline`).
        if let Some(stock) = self.stocks.get_mut(resource) {
            let added = room(*stock);
            *stock += added;
            added
        } else {
            let added = room(Milli::ZERO);
            self.stocks.insert(resource.clone(), added);
            added
        }
    }

    /// Adds `amount` to the stock of `resource`, created if the shelter never had any. The
    /// identifier is copied only then, not at each collection (docs/PERFORMANCE.md § 4.1,
    /// measured by `bench_offline`).
    fn add_stock(&mut self, resource: &ContentId, amount: Milli) {
        if let Some(stock) = self.stocks.get_mut(resource) {
            *stock += amount;
        } else {
            self.stocks.insert(resource.clone(), amount);
        }
    }

    /// Adds `amount` to the currency.
    pub(crate) fn earn(&mut self, registry: &Registry, amount: Milli) {
        self.add_stock(&registry.rules().currency, amount);
    }

    /// Hands out a new instance identifier: strictly increasing, never reused.
    pub(crate) fn next_id(&mut self) -> u32 {
        let id = self.next_id;
        // INVARIANT: 4 billion instances are never created in one game; saturating keeps
        // the function total without a panic.
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    /// Stable hash of the state: FNV-1a 64 of its JSON serialization.
    ///
    /// Same state, same hash, on every platform. Used by the determinism tests.
    #[must_use]
    pub fn hash(&self) -> u64 {
        let mut hasher = Fnv1a(FNV_OFFSET_BASIS);
        // INVARIANT: the state only holds integers, strings and maps with string keys,
        // which `serde_json` always serializes; the writer never fails either.
        if serde_json::to_writer(&mut hasher, self).is_err() {
            return 0;
        }
        hasher.0
    }
}

/// FNV-1a 64-bit hash of `bytes`, the function of [`GameState::hash`].
#[cfg(test)]
pub(crate) fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hasher = Fnv1a(FNV_OFFSET_BASIS);
    let _ = io::Write::write_all(&mut hasher, bytes);
    hasher.0
}

/// FNV-1a 64-bit hash, fed as an [`io::Write`] sink.
struct Fnv1a(u64);

impl io::Write for Fnv1a {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Recomputes the [`Gear`] of `resident` from the items it has equipped.
pub(crate) fn refresh_gear(
    items: &BTreeMap<ItemId, Item>,
    registry: &Registry,
    resident: &mut Resident,
) {
    let mut gear = Gear::default();
    for item in [resident.weapon, resident.outfit].into_iter().flatten() {
        let Some(def) = items.get(&item).and_then(|item| registry.item(&item.def)) else {
            continue;
        };
        match &def.data {
            ItemData::Weapon { min, max } => gear.damage = min.saturating_add(*max),
            ItemData::Outfit { aptitude_bonus, .. } => {
                for (aptitude, value) in aptitude_bonus {
                    gear.add_bonus(aptitude, *value);
                }
            }
            ItemData::Junk | ItemData::Pet { .. } => {}
        }
    }
    if let Some(item) = resident.pet.and_then(|item| items.get(&item))
        && let Some(value) = item.bonus
        && let Some(def) = registry.item(&item.def)
        && let ItemData::Pet { bonus, .. } = def.data
    {
        gear.pet = Some((bonus, value));
    }
    resident.gear = gear;
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;
    use crate::model::RoomState;
    use crate::test_support::{fixture_registry, id, units};

    fn new_state(fixture: &str) -> GameState {
        GameState::new(&fixture_registry(fixture)).unwrap()
    }

    fn fnv(bytes: &[u8]) -> u64 {
        let mut hasher = Fnv1a(FNV_OFFSET_BASIS);
        hasher.write_all(bytes).unwrap();
        hasher.0
    }

    #[test]
    fn fnv1a_matches_the_reference_values() {
        // Reference values of the FNV-1a 64-bit specification.
        assert_eq!(fnv(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn new_state_holds_the_starting_stocks_and_currency() {
        let state = new_state("valid_single");
        assert_eq!(state.time(), Ms::ZERO);
        assert_eq!(state.stock(&id("test:food")), units(20));
        assert_eq!(state.stock(&id("test:cells")), units(500));
        assert_eq!(state.stock(&id("test:unknown")), Milli::ZERO);
    }

    #[test]
    fn next_id_is_strictly_increasing() {
        let mut state = new_state("valid_single");
        // 1 and 2 are the entrance and the first elevator.
        let ids: Vec<u32> = (0..5).map(|_| state.next_id()).collect();
        assert_eq!(ids, [3, 4, 5, 6, 7]);
    }

    #[test]
    fn hash_is_the_fnv1a_of_the_json_serialization() {
        let state = new_state("valid_single");
        let json = serde_json::to_vec(&state).unwrap();
        assert_eq!(state.hash(), fnv(&json));
        assert_eq!(state.clone().hash(), state.hash());
    }

    #[test]
    fn hash_changes_with_the_state() {
        let state = new_state("valid_single");
        let mut other = state.clone();
        other.time = Ms::from_millis(100);
        assert_ne!(state.hash(), other.hash());
    }

    #[test]
    fn serialization_is_canonical_json() {
        let mut state = new_state("valid_single");
        state.stocks.clear();
        state.stocks.insert(id("test:water"), units(2));
        state.stocks.insert(id("test:food"), units(1));
        let json = serde_json::to_string(&state).unwrap();
        assert_eq!(
            json,
            concat!(
                r#"{"time":0,"next_id":3,"stocks":{"test:food":1000,"test:water":2000},"#,
                r#""rooms":{"1":{"id":1,"def":"test:entrance","floor":0,"column":0,"#,
                r#""modules":1,"level":1,"state":"idle","powered":true,"residents":[],"rushes":[],"theme":null}},"#,
                r#""elevators":{"2":{"id":2,"floor":0,"column":3}},"residents":{},"#,
                r#""max_population_reached":0,"announced_population":0,"incidents":{},"courtships":{},"fallen":{},"#,
                r#""items":{},"crafts":{},"known_plans":[],"themes_owned":[],"expeditions":{},"quests_done":{},"#,
                r#""legends_met":[],"quest_teams":{},"#,
                r#""robots":{},"crates":{},"stats":{},"objectives":[],"objective_reroll_ready_at":0,"#,
                r#""achievements":[],"mode":null,"visitor":null,"calendar":null,"#,
                r#""season_gifts":[],"active_seasons":[],"shelter_name":"","tutorial_over":false}"#
            )
        );
    }

    #[test]
    fn new_game_has_a_grid_of_the_size_of_the_rules() {
        let state = new_state("test_minimal");
        // test_minimal: grid_columns 27, grid_floors 24.
        assert_eq!(state.grid().columns(), 27);
        assert_eq!(state.grid().floors(), 24);
        assert!(state.is_cell_free(26, 23));
        assert!(!state.is_cell_free(27, 0));
        assert!(!state.is_cell_free(0, 24));
    }

    #[test]
    fn new_game_places_the_entrance_and_the_first_elevator() {
        let state = new_state("test_minimal");
        let entrance = state.room_at(0, 0).unwrap();
        assert_eq!(entrance.def(), &id("test:entrance"));
        assert_eq!(
            (entrance.column(), entrance.floor(), entrance.width()),
            (0, 0, 3)
        );
        assert_eq!(entrance.level(), 1);
        assert_eq!(entrance.state(), RoomState::Idle);
        // Columns 0 to 2 are the entrance, column 3 the elevator, column 4 is free.
        assert_eq!(state.room_at(2, 0).map(Room::id), Some(entrance.id()));
        assert_eq!(state.room_at(3, 0), None);
        let elevator = state.elevators().next().unwrap();
        assert_eq!((elevator.column(), elevator.floor()), (3, 0));
        assert_eq!(state.elevator(elevator.id()), Some(elevator));
        assert_eq!(
            state.grid().occupant(Cell::new(3, 0)),
            Some(Occupant::Elevator(elevator.id()))
        );
        assert!(state.is_cell_free(4, 0));
        assert!(!state.is_cell_free(1, 0));
        assert_eq!(state.rooms().count(), 1);
    }

    #[test]
    fn neighbors_are_the_occupants_left_and_right_on_the_floor() {
        let state = new_state("test_minimal");
        let entrance = state.room_at(0, 0).unwrap().id();
        let elevator = state.elevators().next().unwrap().id();
        // Nothing left of column 0; the elevator is right of column 2.
        assert_eq!(state.neighbors(entrance), [Occupant::Elevator(elevator)]);
        assert_eq!(state.neighbors(RoomId(99)), []);
        assert_eq!(state.room(RoomId(99)), None);
    }

    #[test]
    fn population_capacity_grows_with_the_housing_rooms() {
        use crate::Command;
        let mut sim = crate::test_support::fixture_sim("test_minimal");
        // starting_population_capacity 8.
        assert_eq!(sim.state().population_capacity(), 8);
        let dormitory = |column| Command::BuildRoom {
            def: id("test:dormitory"),
            floor: 0,
            column,
        };
        sim.apply(dormitory(4)).unwrap(); // room 9
        // 8 + 6 (level 1) × 1 module = 14.
        assert_eq!(sim.state().population_capacity(), 14);
        sim.apply(dormitory(7)).unwrap(); // merged into room 9
        // 8 + 6 × 2 modules = 20.
        assert_eq!(sim.state().population_capacity(), 20);
        let resource = id("test:cells");
        let amount = units(1_000);
        sim.apply(Command::TestAdjustStock { resource, amount })
            .unwrap();
        sim.apply(Command::UpgradeRoom { room: RoomId(9) }).unwrap();
        // 8 + 8 (level 2) × 2 modules = 24.
        assert_eq!(sim.state().population_capacity(), 24);
        // Other rooms add nothing.
        sim.apply(Command::BuildElevator {
            floor: 0,
            column: 10,
        })
        .unwrap();
        assert_eq!(sim.state().population_capacity(), 24);
    }

    #[test]
    fn the_population_limit_of_the_rules_bounds_the_places() {
        use crate::Command;
        let mut sim = crate::test_support::fixture_sim("test_minimal");
        sim.rules_mut().max_population = Some(12);
        sim.apply(Command::BuildRoom {
            def: id("test:dormitory"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        // 8 + 6 = 14, brought down to 12.
        assert_eq!(sim.state().population_capacity(), 12);
    }

    #[test]
    fn storage_capacity_grows_with_the_storage_rooms() {
        use crate::Command;
        let mut sim = crate::test_support::fixture_sim("test_minimal");
        let (power, cells) = (id("test:power"), id("test:cells"));
        // base_capacity 100; the currency is unlimited.
        assert_eq!(sim.state().storage_capacity(&power), Some(units(100)));
        assert_eq!(sim.state().storage_capacity(&cells), None);
        // The storage room needs a population of 10.
        sim.state_mut().max_population_reached = 10;
        let storage = Command::BuildRoom {
            def: id("test:storage"),
            floor: 0,
            column: 4,
        };
        sim.apply(storage).unwrap(); // room 9
        // 100 + 50 (level 1) × 1 module = 150, for power, water and food.
        assert_eq!(sim.state().storage_capacity(&power), Some(units(150)));
        assert_eq!(
            sim.state().storage_capacity(&id("test:food")),
            Some(units(150))
        );
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().level = 3;
        let registry = fixture_registry("test_minimal");
        sim.state_mut().rebuild_cache(&registry);
        // 100 + 100 (level 3) × 1 module = 200.
        assert_eq!(sim.state().storage_capacity(&power), Some(units(200)));
    }

    #[test]
    fn store_adds_up_to_the_capacity() {
        let mut state = new_state("test_minimal");
        let (power, cells) = (id("test:power"), id("test:cells"));
        // Power 50 of 100: 30 fit; then 20 of 40 fit; then nothing.
        assert_eq!(state.store(&power, units(30)), units(30));
        assert_eq!(state.store(&power, units(40)), units(20));
        assert_eq!(state.store(&power, units(1)), Milli::ZERO);
        assert_eq!(state.stock(&power), units(100));
        // Above the capacity, the stock is not lowered.
        state.stocks.insert(power.clone(), units(120));
        assert_eq!(state.store(&power, units(1)), Milli::ZERO);
        assert_eq!(state.stock(&power), units(120));
        // Unlimited currency: 1 000 + 5 000.
        assert_eq!(state.store(&cells, units(5_000)), units(5_000));
        assert_eq!(state.stock(&cells), units(6_000));
    }

    #[test]
    fn residents_are_listed_and_counted() {
        let sim = crate::test_support::fixture_sim("test_minimal");
        assert_eq!(sim.state().population(), 6);
        assert_eq!(sim.state().residents().count(), 6);
        assert!(sim.state().resident(ResidentId(3)).is_some());
        assert_eq!(sim.state().resident(ResidentId(1)), None);
    }

    #[test]
    fn rebuilt_cache_matches_the_cache_kept_up_to_date() {
        let registry = fixture_registry("test_minimal");
        let state = GameState::new(&registry).unwrap();
        let mut rebuilt = state.clone();
        rebuilt.cache = Cache::default();
        rebuilt.rebuild_cache(&registry);
        assert_eq!(rebuilt, state);
    }
}
