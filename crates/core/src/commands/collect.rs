//! `Collect`: takes the production of a ready room (GAME_RULES § 4.2 and § 4.3).

use std::borrow::Cow;

use crate::data::Registry;
use crate::data::defs::ProductionDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::model::{ItemSource, Room, RoomState};
use crate::queries;
use crate::state::GameState;
use crate::systems::steady::{self, OutputFacts};
use crate::systems::{TickContext, progression};
use crate::systems::{crafting, inventory, production};
use crate::units::{Bp, Milli, Ms};

/// Chance of bonus currency per point of average fortune: 1 % (GAME_RULES § 4.3).
const BONUS_CHANCE_PER_FORTUNE: u64 = 100;

/// Checks, in this order: the room exists, it is not a radio (`not_collectable`,
/// GAME_RULES § 9.5), it is ready. For a workshop (§ 10.9): its craft is ready, and there
/// is a place for the item it makes.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Result<(), CommandError> {
    let Some(instance) = state.room(room) else {
        return Err(CommandError::UnknownRoom { room });
    };
    if registry
        .room(instance.def())
        .is_some_and(|def| def.recruitment.is_some())
    {
        return Err(CommandError::NotCollectable { room });
    }
    if registry
        .room(instance.def())
        .is_some_and(|def| def.crafting.is_some())
    {
        return validate_craft(state, registry, room);
    }
    if instance.state() != RoomState::Ready {
        return Err(CommandError::NotReady { room });
    }
    Ok(())
}

fn validate_craft(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Result<(), CommandError> {
    let Some(craft) = state.craft(room).filter(|craft| craft.is_ready()) else {
        return Err(CommandError::NotReady { room });
    };
    let item = registry
        .recipe(craft.recipe())
        .is_some_and(crafting::makes_an_item);
    if item && state.is_inventory_full() {
        return Err(CommandError::InventoryFull);
    }
    Ok(())
}

/// Takes the item or the theme of the ready craft of `room` and gives `xp_per_craft` to
/// each resident present (GAME_RULES § 10.5).
fn execute_craft(ctx: &mut TickContext<'_>, room: RoomId) {
    let registry = ctx.registry;
    let Some(craft) = ctx.state.crafts.remove(&room) else {
        return;
    };
    let Some(recipe) = registry.recipe(&craft.recipe) else {
        return;
    };
    let collected = |item| SimEvent::CraftCollected {
        room,
        recipe: recipe.id.clone(),
        item,
    };
    if crafting::makes_an_item(recipe) {
        let def = registry
            .item(&recipe.result)
            .map_or_else(|| recipe.result.clone(), |def| def.id.clone());
        let item = inventory::give_back(ctx.state, def.clone());
        ctx.events.push(collected(Some(item)));
        let source = ItemSource::Craft;
        ctx.events
            .push(SimEvent::ItemReceived { item, def, source });
    } else {
        ctx.state.themes_owned.insert(recipe.result.clone());
        ctx.events.push(collected(None));
    }
    let xp = registry
        .rules()
        .equipment
        .as_ref()
        .map_or(0, |rules| rules.xp_per_craft);
    progression::grant_room_xp(ctx.state, registry, ctx.events, room, xp);
}

/// Adds `output(level) × modules` to the stock (capped, the rest is lost), draws the bonus
/// currency, gives `xp_per_collect` to each resident present and starts a new cycle.
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId) {
    let registry = ctx.registry;
    if ctx.state.craft(room).is_some() {
        execute_craft(ctx, room);
        return;
    }
    let Some(production) = ctx
        .state
        .room(room)
        .and_then(|instance| registry.room(instance.def()))
        .and_then(|def| def.production.as_ref())
    else {
        return;
    };
    let Some(output) = ctx
        .state
        .room(room)
        .map(|instance| Output::of(production, instance))
    else {
        return;
    };
    let chance = bonus_chance(ctx.state, registry, room);
    take_output(ctx, room, &output, 1, chance);
    progression::grant_room_xp(
        ctx.state,
        registry,
        ctx.events,
        room,
        registry.rules().xp_per_collect,
    );
    restart(ctx, room);
}

/// The collection of `output` without the experience and the new cycle, `times` times in
/// a row: the offline progression collects every cycle completed during a coarse step
/// (GAME_RULES § 8), then sets the cycle in progress and gives the experience itself.
/// Same stocks and random draws as `times` collections: the residents do not change
/// between them, so the bonus chance `chance` (see [`bonus_chance`]) is computed once and
/// each collection draws its bonus in turn; the outputs are stored together (one event for
/// all of them), which gives the same stock since storing never lowers it. If the room
/// produces the currency itself, the bonus of a collection may fill the storage before the
/// next output: the collections are then applied one by one (docs/PERFORMANCE.md § 4.2,
/// measured by `bench_offline`).
pub(crate) fn take_output(
    ctx: &mut TickContext<'_>,
    room: RoomId,
    output: &Output<'_>,
    times: u32,
    chance: Bp,
) {
    let bonus_cells = output.bonus_cells;
    let currency = &ctx.registry.rules().currency;
    let one_by_one = output.resource == currency
        || output
            .extras
            .iter()
            .any(|(resource, _)| resource == currency);
    let (batches, per_batch) = if one_by_one { (times, 1) } else { (1, times) };
    for _ in 0..batches {
        let mut bonus = Milli::ZERO;
        for _ in 0..per_batch {
            if ctx.rng.roll_bp(chance) {
                bonus += bonus_cells;
            }
        }
        give(
            ctx,
            room,
            output.resource,
            output.produced * i64::from(per_batch),
            bonus,
        );
        for (resource, produced) in output.extras.iter() {
            let produced = *produced * i64::from(per_batch);
            give(ctx, room, resource, produced, Milli::ZERO);
        }
    }
}

/// Stores `output` of `resource` and the bonus currency `bonus`, and reports it.
fn give(
    ctx: &mut TickContext<'_>,
    room: RoomId,
    resource: &ContentId,
    output: Milli,
    bonus: Milli,
) {
    let amount = ctx.state.store(resource, output);
    ctx.state.earn(ctx.registry, bonus);
    ctx.events.push(SimEvent::ProductionCollected {
        room,
        resource: resource.clone(),
        amount,
        bonus,
    });
    // Offline the events only feed the report, which does not read this one.
    if amount < output && !ctx.offline {
        ctx.events.push(SimEvent::StorageFull {
            resource: resource.clone(),
        });
    }
}

/// What one collection of a room gives (GAME_RULES § 4.2 and § 4.3).
pub(crate) struct Output<'a> {
    /// Resource produced.
    pub resource: &'a ContentId,
    /// `output(level) × modules`.
    pub produced: Milli,
    /// Bonus currency of the level, if drawn.
    pub bonus_cells: Milli,
    /// The other resources of the same cycle, each with its quantity.
    pub extras: Cow<'a, [(ContentId, Milli)]>,
}

impl<'a> Output<'a> {
    /// A collection of the room described by `facts`.
    pub(crate) fn from_facts(facts: &'a OutputFacts) -> Self {
        Self {
            resource: &facts.resource,
            produced: facts.produced,
            bonus_cells: facts.bonus_cells,
            extras: Cow::Borrowed(&facts.extras),
        }
    }

    /// A collection of `room`, whose production is `production`.
    pub(crate) fn of(production: &'a ProductionDef, room: &Room) -> Self {
        let level = room.level();
        let output = production.output.get(level).copied().unwrap_or_default();
        Self {
            resource: &production.resource,
            extras: Cow::Owned(steady::extra_quantities(
                production,
                level,
                i64::from(room.modules()),
            )),
            produced: output * i64::from(room.modules()),
            bonus_cells: production
                .bonus_cells
                .get(level)
                .copied()
                .unwrap_or_default(),
        }
    }
}

/// Chance of bonus currency at a collection of `room` (GAME_RULES § 4.3): average
/// effective fortune of the residents present × 1 %, computed as
/// `Σ fortune × 100 / residents` (rounded down). 0 without resident.
pub(crate) fn bonus_chance(state: &GameState, registry: &Registry, room: RoomId) -> Bp {
    let (fortune, present) = queries::fortune_of(state, registry, room);
    chance_of(fortune, present)
}

/// Bonus chance for residents whose effective fortunes add up to `fortune`, `present` of
/// them (see [`bonus_chance`]).
pub(crate) fn chance_of(fortune: u64, present: u64) -> Bp {
    let chance = fortune
        .saturating_mul(BONUS_CHANCE_PER_FORTUNE)
        .checked_div(present)
        .unwrap_or(0);
    Bp::from_bp(u32::try_from(chance).unwrap_or(u32::MAX))
}

/// Starts a new cycle of `room`, with the duration given by its current residents.
fn restart(ctx: &mut TickContext<'_>, room: RoomId) {
    let cycle = ctx
        .state
        .room(room)
        .and_then(|r| production::current_cycle(ctx.state, ctx.registry, r));
    if let (Some(cycle), Some(instance)) = (cycle, ctx.state.rooms.get_mut(&room)) {
        instance.state = RoomState::Producing {
            elapsed: Ms::ZERO,
            cycle,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::bonus_chance;
    use crate::Command;
    use crate::data::defs::{ByLevel, ExtraOutput};
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::model::RoomState;
    use crate::queries;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Bp, Milli, Ms};

    /// New game with a generator (room 9, 1 module) and resident 3 in it, ready to collect.
    /// Resident 3 has a vigor of 1 and a fortune of `fortune`.
    fn ready_generator(fortune: u32) -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        let resident = sim.state_mut().residents.get_mut(&ResidentId(3)).unwrap();
        resident.aptitudes.insert(id("test:vigor"), 1);
        resident.aptitudes.insert(id("test:fortune"), fortune);
        resident.morale = 50;
        sim.apply(assign(3, Some(9))).unwrap();
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Ready;
        sim.drain_events();
        sim
    }

    fn assign(resident: u32, room: Option<u32>) -> Command {
        Command::AssignResident {
            resident: ResidentId(resident),
            room: room.map(RoomId),
        }
    }

    fn collect(room: u32) -> Command {
        Command::Collect { room: RoomId(room) }
    }

    #[test]
    fn collection_adds_the_output_and_restarts_the_cycle() {
        let mut sim = ready_generator(0);
        // Starting power 50; level 1 output 10 × 1 module = 10.
        sim.apply(collect(9)).unwrap();
        assert_eq!(sim.state().stock(&id("test:power")), units(60));
        // Vigor 1 at morale 50: 28 038 ms (systems/production.rs).
        assert_eq!(
            sim.state().room(RoomId(9)).unwrap().state(),
            RoomState::Producing {
                elapsed: Ms::ZERO,
                cycle: Ms::from_millis(28_038)
            }
        );
        // Fortune 0: chance 0, no bonus; currency unchanged (1 000 − 100 = 900).
        assert_eq!(sim.state().stock(&id("test:cells")), units(900));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ProductionCollected {
                room: RoomId(9),
                resource: id("test:power"),
                amount: units(10),
                bonus: Milli::ZERO
            }]
        );
    }

    #[test]
    fn output_grows_with_the_level_and_the_modules() {
        let mut sim = ready_generator(0);
        let room = sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap();
        room.level = 2;
        room.modules = 3;
        sim.state_mut().stocks.insert(id("test:power"), Milli::ZERO);
        // Level 2 output 13 × 3 modules = 39.
        sim.apply(collect(9)).unwrap();
        assert_eq!(sim.state().stock(&id("test:power")), units(39));
    }

    #[test]
    fn residents_present_gain_experience() {
        let mut sim = ready_generator(0);
        // xp_per_collect 10.
        sim.apply(collect(9)).unwrap();
        assert_eq!(sim.state().resident(ResidentId(3)).unwrap().xp(), 10);
        assert_eq!(sim.state().resident(ResidentId(4)).unwrap().xp(), 0);
    }

    #[test]
    fn production_above_the_capacity_is_lost() {
        let mut sim = ready_generator(0);
        // Capacity of power: 100. 95 + 10 = 105: 5 stored, 5 lost.
        sim.state_mut().stocks.insert(id("test:power"), units(95));
        sim.apply(collect(9)).unwrap();
        assert_eq!(sim.state().stock(&id("test:power")), units(100));
        assert_eq!(
            sim.drain_events(),
            [
                SimEvent::ProductionCollected {
                    room: RoomId(9),
                    resource: id("test:power"),
                    amount: units(5),
                    bonus: Milli::ZERO
                },
                SimEvent::StorageFull {
                    resource: id("test:power")
                }
            ]
        );
    }

    #[test]
    fn bonus_chance_is_one_percent_per_point_of_average_fortune() {
        let mut sim = ready_generator(3);
        // One resident, fortune 3: 3 × 100 / 1 = 300 bp.
        assert_eq!(
            bonus_chance(sim.state(), sim.registry(), RoomId(9)),
            Bp::from_bp(300)
        );
        let resident = sim.state_mut().residents.get_mut(&ResidentId(4)).unwrap();
        resident.aptitudes.insert(id("test:fortune"), 4);
        sim.apply(assign(4, Some(9))).unwrap();
        // Fortunes 3 and 4: (3 + 4) × 100 / 2 = 350 bp.
        assert_eq!(
            bonus_chance(sim.state(), sim.registry(), RoomId(9)),
            Bp::from_bp(350)
        );
        // Nobody: 0.
        sim.apply(assign(3, None)).unwrap();
        sim.apply(assign(4, None)).unwrap();
        assert_eq!(
            bonus_chance(sim.state(), sim.registry(), RoomId(9)),
            Bp::ZERO
        );
    }

    #[test]
    fn won_bonus_gives_the_bonus_currency_of_the_level() {
        // Fortune 10: chance 10 %. Collect until a bonus is won (fixed seed).
        let mut sim = ready_generator(10);
        let mut bonuses = Vec::new();
        for _ in 0..100 {
            let before = sim.state().stock(&id("test:cells"));
            sim.apply(collect(9)).unwrap();
            let gained = sim.state().stock(&id("test:cells")) - before;
            bonuses.push(gained);
            sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Ready;
        }
        // Level 1 bonus: 5 cells, or nothing; 100 draws at 10 % win at least once.
        assert!(bonuses.iter().all(|b| *b == units(5) || *b == Milli::ZERO));
        let won = bonuses.iter().filter(|b| **b == units(5)).count();
        assert!(won > 0 && won < 50, "{won}");
        let events = sim.drain_events();
        assert!(events.iter().any(|e| matches!(
            e,
            SimEvent::ProductionCollected { bonus, .. } if *bonus == units(5)
        )));
    }

    #[test]
    fn idle_or_producing_room_cannot_be_collected() {
        let mut sim = ready_generator(0);
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Idle;
        let error = sim.apply(collect(9)).unwrap_err();
        assert_eq!(error, CommandError::NotReady { room: RoomId(9) });
        assert_eq!(error.code(), "not_ready");
        // The entrance never produces.
        let error = sim.apply(collect(1)).unwrap_err();
        assert_eq!(error, CommandError::NotReady { room: RoomId(1) });
        let error = sim.apply(collect(99)).unwrap_err();
        assert_eq!(error, CommandError::UnknownRoom { room: RoomId(99) });
    }

    /// The generator of [`ready_generator`] gives 4 water per module beside its power.
    fn two_resources(sim: &mut Simulation) {
        let registry = std::sync::Arc::make_mut(sim.registry_mut());
        let generator = registry.room_mut(&id("test:generator"));
        let production = generator.production.as_mut().unwrap();
        production.extra_outputs = vec![ExtraOutput {
            resource: id("test:water"),
            output: ByLevel::new([4, 5, 6].map(units)),
        }];
    }

    #[test]
    fn a_room_of_two_resources_gives_both_at_one_collection() {
        let mut sim = ready_generator(0);
        two_resources(&mut sim);
        let preview = queries::collect_preview(sim.state(), sim.registry(), RoomId(9)).unwrap();
        assert_eq!(preview.extras, [(id("test:water"), units(4))]);
        let water = sim.state().stock(&id("test:water"));
        sim.apply(collect(9)).unwrap();
        assert_eq!(sim.state().stock(&id("test:power")), units(60));
        assert_eq!(sim.state().stock(&id("test:water")), water + units(4));
        let produced: Vec<_> = sim
            .drain_events()
            .into_iter()
            .filter_map(|event| match event {
                SimEvent::ProductionCollected {
                    resource, amount, ..
                } => Some((resource, amount)),
                _ => None,
            })
            .collect();
        assert_eq!(
            produced,
            [(id("test:power"), units(10)), (id("test:water"), units(4))]
        );
    }

    #[test]
    fn offline_a_room_of_two_resources_stores_both() {
        let mut sim = ready_generator(0);
        two_resources(&mut sim);
        let power = sim.state().stock(&id("test:power"));
        let report = sim.catch_up(Ms::from_seconds(600));
        assert!(report.produced[&id("test:water")] > Milli::ZERO);
        assert!(report.produced[&id("test:power")] > Milli::ZERO);
        assert_ne!(sim.state().stock(&id("test:power")), power);
    }
}
