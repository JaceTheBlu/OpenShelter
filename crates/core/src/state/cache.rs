//! The cache of the state: indexes and values derived from the rooms, never saved
//! (docs/PERFORMANCE.md § 4.3).

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::data::defs::RoomDef;
use crate::ids::{ContentId, RoomId};
use crate::model::{Grid, Occupant, Room};
use crate::state::GameState;
use crate::units::Milli;

/// Indexes and values computed from the state, rebuilt by [`GameState::rebuild_cache`]
/// when the rooms change and after loading.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Cache {
    /// Occupant of each cell.
    pub grid: Grid,
    /// Population capacity (GAME_RULES § 3.3 and § 5): `starting_population_capacity` plus
    /// `population_bonus(level) × modules` of each housing room, at most `max_population`.
    pub population_capacity: u32,
    /// Storage capacity of each limited resource (GAME_RULES § 2.2): `base_capacity` plus
    /// `storage_bonus` amount of its level `× modules` of each room that stores it. A resource
    /// absent from the map is unlimited.
    pub storage_capacity: BTreeMap<ContentId, Milli>,
    /// Distance of each room to the nearest room producing power, in cells walked
    /// ([`Grid::distances_from`], GAME_RULES § 2.4). A room absent from the map cannot
    /// reach any.
    pub generator_distance: BTreeMap<RoomId, u32>,
    /// Places of the inventory (GAME_RULES § 10.2): `inventory_base_capacity` plus
    /// `inventory_bonus(level) × modules` of each room that has one; 0 without items.
    pub inventory_capacity: u32,
}

impl GameState {
    /// Rebuilds the cache from the rooms and the elevators.
    pub(crate) fn rebuild_cache(&mut self, registry: &Registry) {
        let rules = registry.rules();
        let mut grid = Grid::new(rules.grid_columns, rules.grid_floors);
        for room in self.rooms.values() {
            grid.occupy(
                room.column,
                room.floor,
                room.width(),
                Occupant::Room(room.id),
            );
        }
        for elevator in self.elevators.values() {
            let occupant = Occupant::Elevator(elevator.id);
            grid.occupy(elevator.column, elevator.floor, 1, occupant);
        }
        let population_capacity = self
            .rooms
            .values()
            .filter_map(|room| population_share(registry.room(&room.def)?, room))
            .fold(rules.starting_population_capacity, u32::saturating_add)
            .min(rules.max_population.unwrap_or(u32::MAX));
        let storage_capacity = self.compute_storage_capacity(registry);
        let generator_distance = self.compute_generator_distance(registry, &grid);
        self.refresh_all_gear(registry);
        let inventory_capacity = self.compute_inventory_capacity(registry);
        self.cache = Cache {
            grid,
            population_capacity,
            storage_capacity,
            generator_distance,
            inventory_capacity,
        };
    }

    /// Places of the inventory (see [`Cache::inventory_capacity`]).
    fn compute_inventory_capacity(&self, registry: &Registry) -> u32 {
        let Some(rules) = &registry.rules().equipment else {
            return 0;
        };
        self.rooms
            .values()
            .filter_map(|room| inventory_share(registry.room(&room.def)?, room))
            .fold(rules.inventory_base_capacity, u32::saturating_add)
    }

    /// Distance of each room to the nearest power room (see [`Cache::generator_distance`]).
    fn compute_generator_distance(
        &self,
        registry: &Registry,
        grid: &Grid,
    ) -> BTreeMap<RoomId, u32> {
        let power = &registry.rules().power_resource;
        let is_generator = |room: &Room| {
            registry
                .room(&room.def)
                .and_then(|def| def.production.as_ref())
                .is_some_and(|production| production.output_of(power).is_some())
        };
        let sources = self
            .rooms
            .values()
            .filter(|room| is_generator(room))
            .flat_map(Room::cells);
        let distances = grid.distances_from(sources);
        self.rooms
            .values()
            .filter_map(|room| {
                let nearest = room.cells().filter_map(|c| distances.get(&c)).min()?;
                Some((room.id, *nearest))
            })
            .collect()
    }

    /// Capacity of each limited resource (see [`Cache::storage_capacity`]).
    fn compute_storage_capacity(&self, registry: &Registry) -> BTreeMap<ContentId, Milli> {
        let mut capacity: BTreeMap<ContentId, Milli> = registry
            .resources()
            .filter_map(|resource| Some((resource.id.clone(), resource.base_capacity?)))
            .collect();
        for room in self.rooms.values() {
            let Some(def) = registry.room(&room.def) else {
                continue;
            };
            for (resource, amount) in storage_shares(def, room) {
                if let Some(total) = capacity.get_mut(resource) {
                    *total += amount;
                }
            }
        }
        capacity
    }
}

/// Residents `room`, of type `def`, adds to the population capacity; `None` if it houses none.
pub(crate) fn population_share(def: &RoomDef, room: &Room) -> Option<u32> {
    let bonus = def.population_bonus.as_ref()?.get(room.level)?;
    Some(bonus.saturating_mul(u32::from(room.modules)))
}

/// Inventory places `room`, of type `def`, adds; `None` if it adds none.
pub(crate) fn inventory_share(def: &RoomDef, room: &Room) -> Option<u32> {
    let bonus = def.inventory_bonus.as_ref()?.get(room.level)?;
    Some(bonus.saturating_mul(u32::from(room.modules)))
}

/// Storage capacity `room`, of type `def`, adds to each resource it stores.
pub(crate) fn storage_shares<'a>(def: &'a RoomDef, room: &Room) -> Vec<(&'a ContentId, Milli)> {
    let Some(bonus) = def.storage_bonus.as_ref() else {
        return Vec::new();
    };
    let Some(amount) = bonus.amount.get(room.level) else {
        return Vec::new();
    };
    let common = bonus.resources.iter().map(|resource| (resource, amount));
    let own = bonus
        .extra_amounts
        .iter()
        .filter_map(|(resource, amounts)| Some((resource, amounts.get(room.level)?)));
    common
        .chain(own)
        .map(|(resource, amount)| (resource, *amount * i64::from(room.modules)))
        .collect()
}
