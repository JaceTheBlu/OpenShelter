//! What the next level of a room would give (docs/ROADMAP.md R.44).
//!
//! The upgrade is played on a copy of the state by the command itself (payment, level and
//! merge), then both rooms are read with the functions the simulation uses: nothing is
//! computed a second time, and the state of the game is not changed.

use crate::commands::upgrade_room;
use crate::constants::TICK;
use crate::data::Registry;
use crate::data::defs::RoomDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::model::Room;
use crate::queries;
use crate::rng::SimRng;
use crate::state::GameState;
use crate::state::cache;
use crate::systems::{TickContext, consumption, morale, production, training};
use crate::units::{Milli, Ms};

/// A figure of a room that depends on its level or its width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeStatKind {
    /// Modules, shown only when the upgrade merges the room with a neighbor.
    Width,
    /// Residents the room can hold.
    Places,
    /// Quantity of a resource per cycle.
    Output,
    /// Bonus currency possibly won at a collection.
    BonusCells,
    /// Duration of a production or recruitment cycle with the residents present.
    Cycle,
    /// Residents added to the population capacity.
    PopulationPlaces,
    /// Storage capacity added to a resource.
    Storage,
    /// Inventory places added.
    InventoryPlaces,
    /// Training time per point of aptitude and per point of the current value.
    TrainingTime,
    /// Target morale added by a radio at work.
    RadioMorale,
    /// Quest teams of an office.
    QuestTeams,
    /// Health of the door of the entrance.
    DoorHealth,
    /// Price of a change of appearance.
    SalonPrice,
    /// Highest rarity a workshop can craft.
    CraftRarity,
    /// Power consumed per hour.
    PowerNeed,
}

impl UpgradeStatKind {
    /// True if a smaller value is a gain (a duration, a price, a consumption).
    #[must_use]
    pub const fn lower_is_better(self) -> bool {
        matches!(
            self,
            Self::Cycle | Self::TrainingTime | Self::SalonPrice | Self::PowerNeed
        )
    }
}

/// Value of an [`UpgradeStat`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatValue {
    /// A number of things.
    Count(u32),
    /// A quantity of a resource, or health points.
    Quantity(Milli),
    /// A duration.
    Duration(Ms),
    /// A rarity and its rank.
    Rarity {
        /// Rank of the rarity (a higher rank is rarer).
        rank: u32,
        /// Identifier of the rarity.
        id: ContentId,
    },
}

impl StatValue {
    /// The number compared to tell a gain from a loss.
    fn magnitude(&self) -> i128 {
        match self {
            Self::Count(count) => i128::from(*count),
            Self::Quantity(quantity) => i128::from(quantity.as_millis()),
            Self::Duration(duration) => i128::from(duration.as_millis()),
            Self::Rarity { rank, .. } => i128::from(*rank),
        }
    }
}

/// What an upgrade does to a figure, for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatChange {
    /// A gain.
    Better,
    /// A loss (more power consumed…).
    Worse,
    /// No change.
    Same,
}

/// One figure of a room, now and after its upgrade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeStat {
    /// Which figure.
    pub kind: UpgradeStatKind,
    /// Resource of an output or of a storage.
    pub resource: Option<ContentId>,
    /// Value now.
    pub now: StatValue,
    /// Value after the upgrade (and the merge it causes).
    pub next: StatValue,
}

impl UpgradeStat {
    /// Whether the new value is a gain, a loss or the same.
    #[must_use]
    pub fn change(&self) -> StatChange {
        let (now, next) = (self.now.magnitude(), self.next.magnitude());
        if now == next {
            StatChange::Same
        } else if (next < now) == self.kind.lower_is_better() {
            StatChange::Better
        } else {
            StatChange::Worse
        }
    }
}

/// The next level of a room, before it is paid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradePreview {
    /// Level now.
    pub level: u8,
    /// Level after the upgrade.
    pub next_level: u8,
    /// Modules now.
    pub modules: u8,
    /// Modules after the upgrade: more than `modules` if it merges the room.
    pub next_modules: u8,
    /// Price ([`queries::upgrade_cost`]).
    pub cost: Milli,
    /// Why `UpgradeRoom` would be refused now; `None` if it is allowed.
    pub refusal: Option<CommandError>,
    /// The figures of the room.
    pub stats: Vec<UpgradeStat>,
}

/// What `UpgradeRoom` on `room` would give. `None` for an unknown room, one at the last level
/// or one that cannot be upgraded (an entrance without door).
#[must_use]
pub fn upgrade_preview(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Option<UpgradePreview> {
    let instance = state.room(room)?;
    let cost = queries::upgrade_cost(state, registry, room)?;
    let refusal = upgrade_room::validate(state, registry, room).err();
    if matches!(refusal, Some(CommandError::NotUpgradable { .. })) {
        return None;
    }
    let (after, kept) = upgraded(state, registry, room);
    let grown = after.room(kept)?;
    let def = registry.room(instance.def())?;
    let now = figures(state, registry, def, instance);
    let mut next = figures(&after, registry, def, grown);
    let mut compared = Vec::new();
    if grown.modules() != instance.modules() {
        compared.push(UpgradeStat {
            kind: UpgradeStatKind::Width,
            resource: None,
            now: StatValue::Count(u32::from(instance.modules())),
            next: StatValue::Count(u32::from(grown.modules())),
        });
    }
    for (kind, resource, value) in now {
        let found = next
            .iter()
            .position(|(k, r, _)| *k == kind && *r == resource);
        if let Some(index) = found {
            let (_, _, after_value) = next.remove(index);
            compared.push(UpgradeStat {
                kind,
                resource,
                now: value,
                next: after_value,
            });
        }
    }
    // A figure that only exists after (the first rarity of a workshop…) starts from nothing.
    for (kind, resource, value) in next {
        compared.push(UpgradeStat {
            kind,
            resource,
            now: StatValue::Count(0),
            next: value,
        });
    }
    Some(UpgradePreview {
        level: instance.level(),
        next_level: grown.level(),
        modules: instance.modules(),
        next_modules: grown.modules(),
        cost,
        refusal,
        stats: compared,
    })
}

/// A copy of `state` where `room` has been upgraded, and the identifier of the room that
/// remains (a merge keeps the older one).
fn upgraded(state: &GameState, registry: &Registry, room: RoomId) -> (GameState, RoomId) {
    let mut after = state.clone();
    // Neither the payment nor the merge draws: the generator of the game is not touched.
    let mut rng = SimRng::from_seed(0);
    let mut events = Vec::new();
    let mut ctx = TickContext {
        state: &mut after,
        registry,
        rng: &mut rng,
        events: &mut events,
        step: TICK,
        offline: false,
        offline_xp: None,
        offline_gains: None,
        steady: None,
    };
    upgrade_room::execute(&mut ctx, room);
    let kept = events.iter().fold(room, |current, event| match *event {
        SimEvent::RoomMerged { room, absorbed } if absorbed == current => room,
        _ => current,
    });
    (after, kept)
}

type Figure = (UpgradeStatKind, Option<ContentId>, StatValue);

/// The figures of `room`, of type `def`, in the order they are shown.
fn figures(state: &GameState, registry: &Registry, def: &RoomDef, room: &Room) -> Vec<Figure> {
    use UpgradeStatKind as Kind;
    let mut found: Vec<Figure> = Vec::new();
    let mut add = |kind, resource: Option<&ContentId>, value| {
        found.push((kind, resource.cloned(), value));
    };
    let level = room.level();
    let places = queries::room_capacity(state, registry, room.id()).unwrap_or_default();
    if places > 0 {
        add(Kind::Places, None, StatValue::Count(places));
    }
    if let Some(preview) = queries::collect_preview(state, registry, room.id()) {
        let amount = StatValue::Quantity(preview.amount);
        add(Kind::Output, Some(&preview.resource), amount);
        for (resource, amount) in &preview.extras {
            add(Kind::Output, Some(resource), StatValue::Quantity(*amount));
        }
        if preview.bonus > Milli::ZERO {
            add(Kind::BonusCells, None, StatValue::Quantity(preview.bonus));
        }
    }
    if let Some(cycle) = production::current_cycle(state, registry, room) {
        add(Kind::Cycle, None, StatValue::Duration(cycle));
    }
    if let Some(places) = cache::population_share(def, room) {
        add(Kind::PopulationPlaces, None, StatValue::Count(places));
    }
    for (resource, amount) in cache::storage_shares(def, room) {
        add(Kind::Storage, Some(resource), StatValue::Quantity(amount));
    }
    if registry.rules().equipment.is_some()
        && let Some(places) = cache::inventory_share(def, room)
    {
        add(Kind::InventoryPlaces, None, StatValue::Count(places));
    }
    if let Some(lesson) = training::lesson(state, registry, room.id()) {
        let time = StatValue::Duration(lesson.time_per_point);
        add(Kind::TrainingTime, None, time);
    }
    if let Some(recruitment) = &def.recruitment {
        let bonus = morale::room_morale_bonus(recruitment, room);
        add(Kind::RadioMorale, None, StatValue::Count(bonus));
    }
    if let Some(slots) = def.quest_office.as_ref().and_then(|o| o.slots.get(level)) {
        add(Kind::QuestTeams, None, StatValue::Count(*slots));
    }
    if def.door.is_some() {
        let health = queries::door_max_health(state, registry);
        add(Kind::DoorHealth, None, StatValue::Quantity(health));
    }
    if let Some((price, _)) = queries::salon_prices(state, registry, room.id()) {
        add(Kind::SalonPrice, None, StatValue::Quantity(price));
    }
    if let Some(rank) = def.crafting.as_ref().and_then(|c| c.max_rank.get(level))
        && let Some(rarity) = registry.rarities().find(|rarity| rarity.rank == *rank)
    {
        let value = StatValue::Rarity {
            rank: *rank,
            id: rarity.id.clone(),
        };
        add(Kind::CraftRarity, None, value);
    }
    let need = consumption::power_need(registry, room);
    if need > Milli::ZERO {
        add(Kind::PowerNeed, None, StatValue::Quantity(need));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    fn build(sim: &mut Simulation, def: &str, column: u8) {
        sim.apply(Command::BuildRoom {
            def: id(def),
            floor: 0,
            column,
        })
        .unwrap();
    }

    fn rich(sim: &mut Simulation) {
        let cells = id("test:cells");
        sim.state_mut().stocks.insert(cells, units(100_000));
    }

    fn preview(sim: &Simulation, room: u32) -> Option<UpgradePreview> {
        upgrade_preview(sim.state(), sim.registry(), RoomId(room))
    }

    fn stat(preview: &UpgradePreview, kind: UpgradeStatKind) -> &UpgradeStat {
        preview.stats.iter().find(|s| s.kind == kind).unwrap()
    }

    #[test]
    fn production_room_gives_more_and_faster_and_costs_more_power() {
        let mut sim = fixture_sim("test_minimal");
        rich(&mut sim);
        build(&mut sim, "test:generator", 4); // room 9
        let before = sim.state().clone();
        let found = preview(&sim, 9).unwrap();
        // Reading changes nothing.
        assert_eq!(sim.state(), &before);
        assert_eq!((found.level, found.next_level), (1, 2));
        assert_eq!((found.modules, found.next_modules), (1, 1));
        assert_eq!(found.cost, units(400));
        assert_eq!(found.refusal, None);
        for kind in [UpgradeStatKind::Output, UpgradeStatKind::Cycle] {
            assert_eq!(stat(&found, kind).change(), StatChange::Better);
        }
        assert_eq!(
            stat(&found, UpgradeStatKind::Places).change(),
            StatChange::Same
        );
        assert_eq!(
            stat(&found, UpgradeStatKind::PowerNeed).change(),
            StatChange::Worse
        );
        // The same figures as once the upgrade is paid.
        sim.apply(Command::UpgradeRoom { room: RoomId(9) }).unwrap();
        let collect = queries::collect_preview(sim.state(), sim.registry(), RoomId(9)).unwrap();
        assert_eq!(
            stat(&found, UpgradeStatKind::Output).next,
            StatValue::Quantity(collect.amount)
        );
    }

    #[test]
    fn merged_dormitory_counts_both_modules() {
        let mut sim = fixture_sim("test_minimal");
        rich(&mut sim);
        build(&mut sim, "test:dormitory", 4); // room 9
        build(&mut sim, "test:dormitory", 7); // merged into room 9
        let found = preview(&sim, 9).unwrap();
        assert_eq!((found.modules, found.next_modules), (2, 2));
        assert_eq!(found.cost, units(800));
        let places = stat(&found, UpgradeStatKind::PopulationPlaces);
        // 6 × 2 modules, then 8 × 2.
        assert_eq!(places.now, StatValue::Count(12));
        assert_eq!(places.next, StatValue::Count(16));
    }

    #[test]
    fn upgrade_that_merges_shows_the_combined_room() {
        let mut sim = fixture_sim("test_minimal");
        rich(&mut sim);
        build(&mut sim, "test:dormitory", 4); // room 9
        sim.apply(Command::UpgradeRoom { room: RoomId(9) }).unwrap();
        build(&mut sim, "test:dormitory", 7); // room 10, level 1: no merge yet
        let found = preview(&sim, 10).unwrap();
        assert_eq!((found.modules, found.next_modules), (1, 2));
        let width = stat(&found, UpgradeStatKind::Width);
        assert_eq!(width.next, StatValue::Count(2));
        let places = stat(&found, UpgradeStatKind::PopulationPlaces);
        assert_eq!(places.now, StatValue::Count(6));
        assert_eq!(places.next, StatValue::Count(16));
    }

    #[test]
    fn storage_room_adds_capacity() {
        let mut sim = fixture_sim("test_minimal");
        rich(&mut sim);
        sim.state_mut().max_population_reached = 10; // unlocks the storage room
        build(&mut sim, "test:storage", 4); // room 9
        let found = preview(&sim, 9).unwrap();
        let stored: Vec<&UpgradeStat> = found
            .stats
            .iter()
            .filter(|s| s.kind == UpgradeStatKind::Storage)
            .collect();
        assert_ne!(stored, Vec::<&UpgradeStat>::new());
        assert!(stored.iter().all(|s| s.change() == StatChange::Better));
    }

    #[test]
    fn refused_without_currency_and_none_at_the_last_level() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // room 9
        let cells = id("test:cells");
        sim.state_mut().stocks.insert(cells, units(10));
        let found = preview(&sim, 9).unwrap();
        assert_eq!(
            found.refusal,
            Some(CommandError::NotEnoughCurrency {
                needed: units(400),
                available: units(10)
            })
        );
        assert_ne!(found.stats, []);
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().level = 3;
        assert_eq!(preview(&sim, 9), None);
        assert_eq!(preview(&sim, 99), None);
    }
}
