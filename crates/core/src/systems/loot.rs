//! Draws of the loot tables and delivery of the loot (GAME_RULES § 11.2).
//!
//! Not a system of the tick: the exploration and the quests call it.

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::data::defs::{ItemKind, LootKind, LootTableDef};
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::model::{ArrivalSource, CrateSource, ItemSource, Loot, LootBag};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::systems::legends::{self, highest_rarity};
use crate::systems::{crafting, crates, inventory, resident_factory, robots};
use crate::units::Milli;

/// Base of the percentages of the weights.
const PERCENT: u64 = 100;

/// Draws `table` with the `fortune` of the finder: its `rolls` draws, in order.
///
/// Each draw consumes, in this order: the entry (`pick_weighted` on the weights adjusted by
/// [`adjusted_weight`]), then the quantity (`range`), the item of the rarity (`range` on the
/// matching items, by identifier) or the draws of the nested table.
pub(crate) fn roll(
    registry: &Registry,
    rng: &mut SimRng,
    table: &ContentId,
    fortune: u32,
) -> Vec<Loot> {
    let mut found = Vec::new();
    if let Some(table) = registry.loot_table(table) {
        roll_into(registry, rng, table, fortune, &mut found);
    }
    found
}

fn roll_into(
    registry: &Registry,
    rng: &mut SimRng,
    table: &LootTableDef,
    fortune: u32,
    found: &mut Vec<Loot>,
) {
    let weights: Vec<u32> = table
        .entries
        .iter()
        .map(|entry| adjusted_weight(registry, entry.weight, fortune, entry.rank))
        .collect();
    for _ in 0..table.rolls {
        let entry = rng
            .pick_weighted(&weights)
            .and_then(|index| table.entries.get(index));
        let Some(entry) = entry else {
            continue;
        };
        match &entry.result {
            LootKind::Nothing => {}
            LootKind::Legend => found.push(Loot::Legend { legend: None }),
            LootKind::Resident { rarity } => {
                let rarity = rarity.clone();
                found.push(Loot::Resident { rarity });
            }
            LootKind::Robot { robot } => {
                let robot = robot.clone();
                found.push(Loot::Robot { robot });
            }
            LootKind::Crate { supply, count } => {
                let supply = supply.clone();
                let count = *count;
                found.push(Loot::Crate { supply, count });
            }
            LootKind::Resource { resource, min, max } => {
                let units = rng.range(i64::from(*min), i64::from(*max).saturating_add(1));
                let resource = resource.clone();
                let amount = Milli::from_units(units);
                found.push(Loot::Resource { resource, amount });
            }
            LootKind::Item { item } => {
                let item = item.clone();
                found.push(Loot::Item { item });
            }
            LootKind::ItemRarity { kind, rarity } => {
                let items = items_of(registry, *kind, rarity);
                if let Some(item) = rng.pick(&items) {
                    let item = (*item).clone();
                    found.push(Loot::Item { item });
                }
            }
            LootKind::Plan { recipe } => {
                let recipe = recipe.clone();
                found.push(Loot::Plan { recipe });
            }
            LootKind::Table { table } => {
                if let Some(table) = registry.loot_table(table) {
                    roll_into(registry, rng, table, fortune, found);
                }
            }
        }
    }
}

/// Item types of `kind` and `rarity`, by identifier.
fn items_of<'a>(registry: &'a Registry, kind: ItemKind, rarity: &ContentId) -> Vec<&'a ContentId> {
    registry
        .items()
        .filter(|item| item.kind() == kind && &item.rarity == rarity)
        .map(|item| &item.id)
        .collect()
}

/// `weight × (100 + fortune × loot_fortune_weight × rank) / 100`, rounded down.
fn adjusted_weight(registry: &Registry, weight: u32, fortune: u32, rank: u32) -> u32 {
    let per_point = registry
        .rules()
        .outside
        .as_ref()
        .map_or(0, |rules| rules.loot_fortune_weight);
    let bonus = u64::from(fortune)
        .saturating_mul(u64::from(per_point))
        .saturating_mul(u64::from(rank));
    let adjusted = u64::from(weight).saturating_mul(PERCENT.saturating_add(bonus)) / PERCENT;
    u32::try_from(adjusted).unwrap_or(u32::MAX)
}

/// Rank of the rarity of what `result` gives: an item, the result of the recipe of a plan,
/// the rarity of an `item_rarity` entry; 0 otherwise.
pub(crate) fn rank_of(registry: &Registry, result: &LootKind) -> u32 {
    let rarity =
        match result {
            LootKind::Item { item } => registry.item(item).map(|def| &def.rarity),
            LootKind::ItemRarity { rarity, .. } | LootKind::Resident { rarity } => Some(rarity),
            LootKind::Plan { recipe } => registry.recipe(recipe).and_then(|recipe| match registry
                .item(&recipe.result)
            {
                Some(item) if crafting::makes_an_item(recipe) => Some(&item.rarity),
                _ => registry.theme(&recipe.result).map(|theme| &theme.rarity),
            }),
            LootKind::Robot { robot } => registry.robot(robot).map(|def| &def.rarity),
            LootKind::Legend => highest_rarity(registry).map(|def| &def.id),
            LootKind::Nothing
            | LootKind::Resource { .. }
            | LootKind::Table { .. }
            | LootKind::Crate { .. } => None,
        };
    rarity
        .and_then(|id| registry.rarity(id))
        .map_or(0, |rarity| rarity.rank)
}

/// [`rank_of`] of a result already drawn; a crate and a resource are of rank 0.
pub(crate) fn rank_of_found(registry: &Registry, found: &Loot) -> u32 {
    let result = match found {
        Loot::Resource { .. } | Loot::Crate { .. } => return 0,
        Loot::Item { item } => LootKind::Item { item: item.clone() },
        Loot::Plan { recipe } => LootKind::Plan {
            recipe: recipe.clone(),
        },
        Loot::Resident { rarity } => LootKind::Resident {
            rarity: rarity.clone(),
        },
        Loot::Robot { robot } => LootKind::Robot {
            robot: robot.clone(),
        },
        Loot::Legend { .. } => LootKind::Legend,
    };
    rank_of(registry, &result)
}

/// The legendary residents of `bag` arrive, then its residents; each counts for currency
/// when it cannot. Then its robots and
/// its crates. Returns the currency given.
fn deliver_others(
    state: &mut GameState,
    registry: &Registry,
    rng: &mut SimRng,
    events: &mut Vec<SimEvent>,
    bag: &LootBag,
) -> Milli {
    let mut fallback = Milli::ZERO;
    let cells = registry.rules().crates.map(|rules| rules.resident_fallback);
    let cells = cells.unwrap_or(Milli::ZERO);
    for legend in &bag.legends {
        if !legends::deliver(state, registry, rng, events, legend.as_ref()) {
            fallback += cells;
        }
    }
    for rarity in &bag.residents {
        let rarity = Some(rarity.clone());
        let source = ArrivalSource::Crate;
        let arrived = resident_factory::arrive(state, registry, rng, events, source, rarity, None);
        if arrived.is_none() {
            fallback += cells;
        }
    }
    state.earn(registry, fallback);
    for robot in &bag.robots {
        robots::receive(state, registry, robot);
    }
    for (supply, &count) in &bag.crates {
        crates::receive(state, registry, events, supply, count, CrateSource::Loot);
    }
    fallback
}

/// Brings `bag` into the shelter: resources up to the capacity, items (scrap when the
/// inventory is full), then plans (scrap when already known). Returns the quantity of each
/// resource stored (the scrap of the items and plans included).
pub(crate) fn deliver(
    state: &mut GameState,
    registry: &Registry,
    rng: &mut SimRng,
    events: &mut Vec<SimEvent>,
    bag: &LootBag,
    source: ItemSource,
) -> BTreeMap<ContentId, Milli> {
    let mut stored = BTreeMap::new();
    for (resource, &amount) in &bag.resources {
        stored.insert(resource.clone(), state.store(resource, amount));
    }
    let first = events.len();
    for item in &bag.items {
        inventory::receive(state, registry, rng, events, item, source);
    }
    for recipe in &bag.plans {
        crafting::grant_plan(state, registry, events, recipe);
    }
    let fallback = deliver_others(state, registry, rng, events, bag);
    if fallback > Milli::ZERO {
        let currency = registry.rules().currency.clone();
        *stored.entry(currency).or_default() += fallback;
    }
    if let Some(rules) = &registry.rules().equipment {
        for event in events.iter().skip(first) {
            if let SimEvent::ItemScrapped { scrap, .. } | SimEvent::PlanDuplicated { scrap, .. } =
                event
            {
                let total = stored.entry(rules.scrap_resource.clone()).or_default();
                *total += *scrap;
            }
        }
    }
    stored
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::error::CommandError;
    use crate::queries;
    use crate::test_support::{fixture_registry, fixture_sim, id, units};

    fn entry(registry: &Registry, table: &str, index: usize) -> LootKind {
        let table = registry.loot_table(&id(table)).unwrap();
        table.entries[index].result.clone()
    }

    #[test]
    fn fortune_raises_the_weights_of_rare_results() {
        let registry = fixture_registry("test_minimal");
        // `late`: entry 2 is a rare weapon (rank 1), entry 4 the blade (rare), entry 1 the
        // junk table (rank 0).
        let rare = entry(&registry, "test:late", 2);
        let blade = entry(&registry, "test:late", 4);
        let plan = entry(&registry, "test:late", 3);
        let junk = entry(&registry, "test:late", 1);
        // fortune 5, weight 3 per point and rank, rank 1: 4 × (100 + 5 × 3 × 1) / 100
        // = 4 × 115 / 100 = 4.
        assert_eq!(
            adjusted_weight(&registry, 4, 5, rank_of(&registry, &rare)),
            4
        );
        // 20 × 115 / 100 = 23.
        assert_eq!(
            adjusted_weight(&registry, 20, 5, rank_of(&registry, &rare)),
            23
        );
        assert_eq!(
            adjusted_weight(&registry, 20, 5, rank_of(&registry, &blade)),
            23
        );
        assert_eq!(
            adjusted_weight(&registry, 20, 5, rank_of(&registry, &plan)),
            23
        );
        // Rank 0: unchanged.
        assert_eq!(
            adjusted_weight(&registry, 20, 5, rank_of(&registry, &junk)),
            20
        );
        assert_eq!(
            adjusted_weight(&registry, 20, 0, rank_of(&registry, &rare)),
            20
        );
    }

    /// The results of `rolls` draws of `table` with the seed 7.
    fn draws(table: &str, rolls: usize) -> Vec<Loot> {
        let registry = fixture_registry("test_minimal");
        let mut rng = SimRng::from_seed(7);
        (0..rolls)
            .flat_map(|_| roll(&registry, &mut rng, &id(table), 2))
            .collect()
    }

    #[test]
    fn draws_of_a_seed_are_frozen() {
        // Frozen: a change of the order of the draws would change the games.
        assert_eq!(format!("{:?}", draws("test:late", 30)), FROZEN);
    }

    const FROZEN: &str = "[Item { item: ContentId(\"test:wire\") }, Item { item: ContentId(\"test:gear\") }, Item { item: ContentId(\"test:wire\") }, Item { item: ContentId(\"test:gear\") }, Item { item: ContentId(\"test:gear\") }, Item { item: ContentId(\"test:wire\") }, Item { item: ContentId(\"test:wire\") }, Item { item: ContentId(\"test:wire\") }, Item { item: ContentId(\"test:blade\") }, Item { item: ContentId(\"test:gear\") }, Item { item: ContentId(\"test:gear\") }, Item { item: ContentId(\"test:wire\") }, Item { item: ContentId(\"test:gear\") }]";

    #[test]
    fn the_same_seed_gives_the_same_draws_and_nested_tables_are_followed() {
        assert_eq!(draws("test:early", 50), draws("test:early", 50));
        // 30 of 89 go to the junk table: wires and gears come out of `early`.
        let junk = [
            Loot::Item {
                item: id("test:wire"),
            },
            Loot::Item {
                item: id("test:gear"),
            },
        ];
        assert!(draws("test:early", 50).iter().any(|l| junk.contains(l)));
        assert_eq!(draws("test:nothing_here", 3), []);
    }

    #[test]
    fn a_bag_is_delivered_with_capacity_and_duplicates() {
        let mut sim = fixture_sim("test_minimal");
        let registry = fixture_registry("test_minimal");
        sim.apply(Command::TestGrantPlan {
            recipe: id("test:blade"),
        })
        .unwrap();
        let mut bag = LootBag::default();
        let resource = id("test:scrap");
        // Capacity of scrap: 200.
        bag.add(Loot::Resource {
            resource,
            amount: units(150),
        });
        bag.add(Loot::Resource {
            resource: id("test:scrap"),
            amount: units(150),
        });
        // Four places: the fifth item becomes scrap, already full.
        for _ in 0..5 {
            bag.add(Loot::Item {
                item: id("test:wire"),
            });
        }
        bag.add(Loot::Plan {
            recipe: id("test:blade"),
        });
        let mut events = Vec::new();
        let stored = deliver(
            sim.state_mut(),
            &registry,
            &mut SimRng::from_seed(1),
            &mut events,
            &bag,
            ItemSource::Loot,
        );
        assert_eq!(sim.state().stock(&id("test:scrap")), units(200));
        assert_eq!(queries::inventory(sim.state()).len(), 4);
        assert_eq!(events.len(), 6);
        // 200 of scrap at most: what the capacity leaves out is not counted.
        assert_eq!(stored[&id("test:scrap")], units(200));
        assert!(matches!(events[4], SimEvent::ItemScrapped { .. }));
        assert!(matches!(events[5], SimEvent::PlanDuplicated { .. }));
    }

    #[test]
    fn the_test_command_draws_and_delivers_a_table() {
        let mut sim = fixture_sim("test_minimal");
        let unknown = id("test:nope");
        let error = sim
            .apply(Command::TestRollLoot {
                table: unknown.clone(),
            })
            .unwrap_err();
        assert_eq!(error, CommandError::UnknownLootTable { table: unknown });
        assert_eq!(error.code(), "unknown_loot_table");
        // `junk` gives one wire or gear.
        sim.apply(Command::TestRollLoot {
            table: id("test:junk"),
        })
        .unwrap();
        assert_eq!(queries::inventory(sim.state()).len(), 1);
    }
}
