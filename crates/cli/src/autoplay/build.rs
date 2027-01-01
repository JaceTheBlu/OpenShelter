//! What the automatic player builds and upgrades.

use openshelter_core::data::defs::{RoomCategory, RulesDef};
use openshelter_core::ids::ContentId;
use openshelter_core::queries;
use openshelter_core::{Command, Simulation};

use super::{Player, TARGET_CAPACITY, UPGRADE_RESERVE, WANTED_SUPPLY_PERCENT, dorm};

impl Player {
    /// Builds what is missing, else upgrades a producer.
    pub(super) fn build(&mut self, sim: &mut Simulation) {
        for wanted in wanted_rooms(sim) {
            match build_one(sim, &wanted) {
                Ok(()) => return,
                Err(reason) => {
                    *self.blocked.entry(reason).or_default() += 1;
                    // Saves up for the first thing it cannot pay.
                    if reason == "cells" {
                        return;
                    }
                }
            }
        }
        upgrade(sim);
    }
}

/// Production per hour of `resource` with rooms working at their base cycle, in milli-units.
fn supply_per_hour(sim: &Simulation, resource: &ContentId) -> i64 {
    sim.state()
        .rooms()
        .filter_map(|room| {
            let def = sim.registry().room(room.def())?;
            let production = def.production.as_ref()?;
            let output = production
                .output_of(resource)?
                .get(room.level())?
                .as_millis();
            let cycle = i64::try_from(production.base_cycle.get(room.level())?.as_millis()).ok()?;
            Some(output * i64::from(room.modules()) * 3_600_000 / cycle.max(1))
        })
        .sum()
}

/// Consumption per hour of `resource` by the residents and the rooms, in milli-units.
fn demand_per_hour(sim: &Simulation, resource: &ContentId) -> i64 {
    let rules = sim.registry().rules();
    let residents = i64::from(sim.state().population());
    if resource == &rules.food_resource {
        rules.food_per_resident_per_hour.as_millis() * residents
    } else if resource == &rules.water_resource {
        rules.water_per_resident_per_hour.as_millis() * residents
    } else if resource == &rules.power_resource {
        sim.state()
            .rooms()
            .filter_map(|room| {
                let def = sim.registry().room(room.def())?;
                let per_module = def.power_per_hour.get(room.level())?.as_millis();
                Some(per_module * i64::from(room.modules()))
            })
            .sum()
    } else {
        0
    }
}

/// Places after which no dormitory is built: the limit of the rules, if any.
fn target_capacity(sim: &Simulation) -> u32 {
    sim.registry()
        .rules()
        .max_population
        .unwrap_or(TARGET_CAPACITY)
}

/// Room types to build, the most wanted first.
fn wanted_rooms(sim: &Simulation) -> Vec<ContentId> {
    let state = sim.state();
    let registry = sim.registry();
    let rules = registry.rules();
    let mut wanted = Vec::new();
    let of_category =
        |category: RoomCategory| registry.rooms().filter(move |def| def.category == category);
    for resource in life_resources(rules) {
        let demand = demand_per_hour(sim, resource).max(1);
        if supply_per_hour(sim, resource) * 100 < demand * WANTED_SUPPLY_PERCENT {
            // The first unlocked producer of the resource, the basic one.
            let producer = of_category(RoomCategory::Production)
                .filter(|def| {
                    def.production
                        .as_ref()
                        .is_some_and(|p| &p.resource == resource)
                })
                .min_by_key(|def| def.unlock_population);
            wanted.extend(producer.map(|def| def.id.clone()));
        }
    }
    let capacity = state.population_capacity();
    if state.population() + 1 >= capacity && capacity < target_capacity(sim) {
        wanted.extend(
            of_category(RoomCategory::Housing)
                .map(|def| def.id.clone())
                .next(),
        );
    }
    let count = |id: &ContentId| state.rooms().filter(|r| r.def() == id).count();
    let full = life_resources(rules).iter().any(|r| {
        state
            .storage_capacity(r)
            .is_some_and(|c| state.stock(r) >= c)
    });
    for def in of_category(RoomCategory::Storage) {
        let most = usize::try_from(state.population() / 15).unwrap_or(0);
        if full && count(&def.id) < most {
            wanted.push(def.id.clone());
        }
    }
    // One of each other useful room once it is unlocked.
    let others = registry.rooms().filter(|def| {
        def.recruitment.is_some()
            || def.quest_office.is_some()
            || def.production.as_ref().is_some_and(|p| {
                !life_resources(rules).contains(&&p.resource) || !p.extra_outputs.is_empty()
            })
    });
    for def in others {
        if count(&def.id) == 0 {
            wanted.push(def.id.clone());
        }
    }
    wanted.retain(|id| queries::is_room_unlocked(state, registry, id) == Some(true));
    wanted
}

/// Food, water and power of the rules.
fn life_resources(rules: &RulesDef) -> [&ContentId; 3] {
    [
        &rules.power_resource,
        &rules.water_resource,
        &rules.food_resource,
    ]
}

/// Builds one module of `def`, next to a room of its type if possible (they merge), with an
/// elevator to a new floor when there is no room left. The error names what is missing.
fn build_one(sim: &mut Simulation, def: &ContentId) -> Result<(), &'static str> {
    let Some(options) = queries::room_build_options(sim.state(), sim.registry(), def) else {
        return Err("unknown");
    };
    if !options.affordable {
        return Err("cells");
    }
    let beside = |column: u8, floor: u8| {
        sim.state().rooms().any(|r| {
            r.def() == def
                && r.floor() == floor
                && (r.column() + r.width() == column || column + 3 == r.column())
        })
    };
    let cell = options
        .cells
        .iter()
        .find(|c| beside(c.column, c.floor))
        .or_else(|| options.cells.iter().min_by_key(|c| (c.floor, c.column)));
    if let Some(cell) = cell {
        let command = Command::BuildRoom {
            def: def.clone(),
            floor: cell.floor,
            column: cell.column,
        };
        return sim.apply(command).map_err(|_| "refused");
    }
    let elevators = queries::elevator_build_options(sim.state(), sim.registry());
    if !elevators.affordable {
        return Err("cells");
    }
    // The deepest elevator first: it opens a new floor.
    let cell = elevators.cells.iter().max_by_key(|c| (c.floor, c.column));
    let Some(cell) = cell else {
        return Err("space");
    };
    let command = Command::BuildElevator {
        floor: cell.floor,
        column: cell.column,
    };
    sim.apply(command).map_err(|_| "refused")
}

/// Upgrades the cheapest producer or dormitory while keeping some currency.
fn upgrade(sim: &mut Simulation) {
    let currency = sim.registry().rules().currency.clone();
    let cells = sim.state().stock(&currency);
    let full = sim.state().population_capacity() >= target_capacity(sim);
    let cheapest = sim
        .state()
        .rooms()
        .filter(|r| !(full && dorm(sim, r.id())))
        .filter_map(|r| {
            let cost = queries::upgrade_cost(sim.state(), sim.registry(), r.id())?;
            Some((cost, r.id()))
        })
        .min();
    if let Some((cost, room)) = cheapest
        && cells >= cost + UPGRADE_RESERVE
    {
        let _ = sim.apply(Command::UpgradeRoom { room });
    }
}
