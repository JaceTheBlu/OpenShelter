//! Solo explorations: rounds, fights, automatic care and falls (GAME_RULES § 11.3).
//!
//! Slot 10 of the step (docs/ARCHITECTURE.md § 3.3); it also runs offline, with the same
//! rules and the same draws.

use crate::commands::use_antirad::removed_by;
use crate::commands::use_medkit::healed_by;
use crate::data::defs::PetBonus;
use crate::data::defs::{
    EnemyDef, EventEffect, ExplorationDef, HealingDef, JournalKind, OutsideRulesDef,
};
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId};
use crate::model::{Away, EntryKind, ExpeditionPhase, ItemSource, Loot, Resident};
use crate::systems::modes;
use crate::systems::pets;
use crate::systems::steady::Senses;
use crate::systems::{HOUR, TickContext, health, journal, loot, progression};
use crate::units::{Bp, Milli, Ms};

/// Damage of a resident in one exchange without aptitude nor weapon.
const BASE_DAMAGE: i64 = 1_000;
/// Damage added by each point of the combat aptitude.
const DAMAGE_PER_APTITUDE: i64 = 100;
/// Damage added by each point of `min + max` of the weapon: its mean.
const DAMAGE_PER_WEAPON: i64 = 500;
/// Base of the percentages of the weights and of the cells.
const PERCENT: u64 = 100;

/// Plays every round due, explorer by explorer in the order of their identifiers.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    if ctx.state.expeditions.is_empty() {
        return;
    }
    let registry = ctx.registry;
    let (Some(def), Some(rules)) = (registry.exploration(), &registry.rules().outside) else {
        return;
    };
    let now = ctx.state.time;
    let due: Vec<ResidentId> = ctx
        .state
        .expeditions
        .values()
        .filter(|e| match e.phase {
            ExpeditionPhase::Outbound => next_round(e.started, e.rounds, def) <= now,
            ExpeditionPhase::Returning { arrives_at } => arrives_at <= now,
            ExpeditionPhase::Returned | ExpeditionPhase::Fallen { .. } => false,
        })
        .map(|e| e.resident)
        .collect();
    for resident in due {
        while play_due_round(ctx, def, rules, resident) {}
        arrive(ctx, resident);
    }
}

/// The explorer comes home if its way back is over (§ 11.4): the loot is received, the care
/// left goes back to the stock and the report is kept.
fn arrive(ctx: &mut TickContext<'_>, resident: ResidentId) {
    let now = ctx.state.time;
    let Some(expedition) = ctx.state.expeditions.get_mut(&resident) else {
        return;
    };
    match expedition.phase {
        ExpeditionPhase::Returning { arrives_at } if arrives_at <= now => {}
        _ => return,
    }
    expedition.phase = ExpeditionPhase::Returned;
    let (medkits, antirads) = (expedition.medkits, expedition.antirads);
    let bag = expedition.loot.clone();
    let registry = ctx.registry;
    let source = ItemSource::Loot;
    let mut stored = loot::deliver(ctx.state, registry, ctx.rng, ctx.events, &bag, source);
    if let Some(healing) = &registry.rules().healing {
        let care = [
            (&healing.medkit_resource, medkits),
            (&healing.antirad_resource, antirads),
        ];
        for (resource, count) in care {
            let amount = Milli::from_units(count.into());
            let amount = ctx.state.store(resource, amount);
            *stored.entry(resource.clone()).or_default() += amount;
        }
    }
    if let Some(gains) = ctx.offline_gains.as_deref_mut() {
        for (resource, amount) in stored {
            *gains.entry(resource).or_default() += amount;
        }
    }
    if let Some(person) = ctx.state.residents.get_mut(&resident) {
        person.away = None;
    }
    journal::note(ctx, resident, JournalKind::Returned);
    ctx.events.push(SimEvent::ExplorerReturned { resident });
}

/// Game time of the round that follows `rounds` rounds.
fn next_round(started: Ms, rounds: u32, def: &ExplorationDef) -> Ms {
    started + def.round * u64::from(rounds.saturating_add(1))
}

/// What the current round needs of its explorer.
struct Explorer {
    resident: ResidentId,
    /// Whole hours out at this round.
    hours: u32,
    medkits: u32,
    antirads: u32,
    /// Effective values of the aptitudes every round reads; nothing changes them outside,
    /// so they are not read at each use (a day away is played round by round,
    /// docs/PERFORMANCE.md § 9).
    stamina: u32,
    acuity: u32,
    luck: u32,
    /// True once a fight of this round was won.
    won: bool,
    /// Pet of the explorer, unchanged outside.
    pet: Option<(PetBonus, Bp)>,
}

/// Puts one find in the bag of the explorer.
fn keep(ctx: &mut TickContext<'_>, resident: ResidentId, found: Loot) {
    if let Some(expedition) = ctx.state.expeditions.get_mut(&resident) {
        expedition.loot.add(found);
    }
}

/// Plays the next round of `resident` if it is due; false if there is nothing more to play.
fn play_due_round(
    ctx: &mut TickContext<'_>,
    def: &ExplorationDef,
    rules: &OutsideRulesDef,
    resident: ResidentId,
) -> bool {
    let now = ctx.state.time;
    let Some(expedition) = ctx.state.expeditions.get_mut(&resident) else {
        return false;
    };
    if expedition.phase != ExpeditionPhase::Outbound
        || next_round(expedition.started, expedition.rounds, def) > now
    {
        return false;
    }
    expedition.rounds = expedition.rounds.saturating_add(1);
    let out = def.round * u64::from(expedition.rounds);
    let (rounds_medkits, rounds_antirads) = (expedition.medkits, expedition.antirads);
    let (Some(person), Some(bounds)) = (
        ctx.state.residents.get(&resident),
        ctx.registry.aptitude_bounds(),
    ) else {
        return false;
    };
    let value = |aptitude| person.effective_aptitude(aptitude, bounds);
    let read = || Senses {
        stamina: value(&def.rad_aptitude),
        acuity: value(&def.find_aptitude),
        luck: value(&def.cells_aptitude),
    };
    // Offline the values are kept from one round to the next.
    let senses = match ctx.steady.as_deref_mut() {
        Some(steady) => *steady.explorers.entry(resident).or_insert_with(read),
        None => read(),
    };
    let mut explorer = Explorer {
        resident,
        hours: u32::try_from(out.as_millis() / HOUR.as_millis()).unwrap_or(u32::MAX),
        medkits: rounds_medkits,
        antirads: rounds_antirads,
        stamina: senses.stamina,
        acuity: senses.acuity,
        luck: senses.luck,
        won: false,
        pet: person.gear.pet,
    };
    let alive = round(ctx, def, rules, &mut explorer);
    ctx.events.push(SimEvent::ExplorationRoundPlayed {
        resident,
        victory: explorer.won,
    });
    let used = (explorer.medkits, explorer.antirads) != (rounds_medkits, rounds_antirads);
    if let Some(expedition) = ctx.state.expeditions.get_mut(&resident).filter(|_| used) {
        expedition.medkits = explorer.medkits;
        expedition.antirads = explorer.antirads;
    }
    if !alive {
        fall(ctx, rules, resident);
    }
    alive
}

/// The four parts of a round (§ 11.3); false if the explorer fell.
fn round(
    ctx: &mut TickContext<'_>,
    def: &ExplorationDef,
    rules: &OutsideRulesDef,
    explorer: &mut Explorer,
) -> bool {
    if irradiate(ctx, def, explorer) {
        return false;
    }
    // Only a fight or an event can take health away.
    if encounter(ctx, def, rules, explorer) && is_down(ctx, explorer.resident) {
        return false;
    }
    cells(ctx, def, explorer);
    care(ctx, rules, explorer);
    true
}

fn person<'a>(ctx: &'a TickContext<'_>, resident: ResidentId) -> Option<&'a Resident> {
    ctx.state.residents.get(&resident)
}

/// Effective value of `aptitude` for `resident`.
fn aptitude(ctx: &TickContext<'_>, resident: ResidentId, aptitude: &ContentId) -> u32 {
    let bounds = ctx.registry.aptitude_bounds();
    match (person(ctx, resident), bounds) {
        (Some(person), Some(bounds)) => person.effective_aptitude(aptitude, bounds),
        _ => 0,
    }
}

/// `v` of the pet of the explorer for `bonus`.
fn pet(explorer: &Explorer, bonus: PetBonus) -> u32 {
    match explorer.pet {
        Some((kind, value)) if kind == bonus => value.as_bp(),
        _ => 0,
    }
}

fn fortune(ctx: &TickContext<'_>, resident: ResidentId) -> u32 {
    let fortune = ctx.registry.rules().fortune_aptitude.as_ref();
    fortune.map_or(0, |fortune| aptitude(ctx, resident, fortune))
}

/// `100 + value × weight`.
fn percent_with(value: u32, weight: u32) -> u64 {
    PERCENT.saturating_add(u64::from(value).saturating_mul(u64::from(weight)))
}

fn is_down(ctx: &TickContext<'_>, resident: ResidentId) -> bool {
    person(ctx, resident).is_none_or(|person| person.health <= Milli::ZERO)
}

/// Adds `amount` of radiation, up to the maximum health, and lowers the health to what it
/// leaves. True if the resident is down (or unknown).
fn add_radiation(ctx: &mut TickContext<'_>, resident: ResidentId, amount: Milli) -> bool {
    let registry = ctx.registry;
    let Some(person) = ctx.state.residents.get_mut(&resident) else {
        return true;
    };
    let max = person.max_health(registry.rules().base_max_health);
    person.radiation = (person.radiation + amount).min(max);
    let ceiling = health::effective_max_health(registry, person);
    person.health = person.health.min(ceiling);
    person.health <= Milli::ZERO
}

fn damage(ctx: &mut TickContext<'_>, resident: ResidentId, amount: Milli) {
    if let Some(person) = ctx.state.residents.get_mut(&resident) {
        person.health = (person.health - amount).max(Milli::ZERO);
    }
}

fn heal(ctx: &mut TickContext<'_>, resident: ResidentId, amount: Milli) {
    let registry = ctx.registry;
    if let Some(person) = ctx.state.residents.get_mut(&resident) {
        let ceiling = health::effective_max_health(registry, person);
        person.health = (person.health + amount).min(ceiling.max(person.health));
    }
}

/// Radiation of one round: `rad_per_round × 100 / (100 + stamina × weight)`. True if the
/// explorer is down.
fn irradiate(ctx: &mut TickContext<'_>, def: &ExplorationDef, explorer: &Explorer) -> bool {
    let divisor = percent_with(explorer.stamina, def.rad_aptitude_weight);
    let dose = def.rad_per_round.as_millis().saturating_mul(100);
    let dose = dose / i64::try_from(divisor).unwrap_or(i64::MAX);
    let resist = pet(explorer, PetBonus::RadiationResist);
    let dose = pets::divided(Milli::from_millis(dose), resist);
    add_radiation(ctx, explorer.resident, dose)
}

/// Weights of `[quiet, combat, find, event]`, the find raised by `acuity`.
fn encounter_weights(def: &ExplorationDef, acuity: u32, pet: u32) -> [u32; 4] {
    let weights = &def.encounters;
    let percent = percent_with(acuity, def.find_aptitude_weight);
    let find = u64::from(weights.find).saturating_mul(percent) / PERCENT;
    let find = u32::try_from(find).unwrap_or(u32::MAX);
    let find = pets::multiplied_count(find, pet);
    [weights.quiet, weights.combat, find, weights.event]
}

/// The encounter of one round; true if it may have taken health away.
fn encounter(
    ctx: &mut TickContext<'_>,
    def: &ExplorationDef,
    rules: &OutsideRulesDef,
    explorer: &mut Explorer,
) -> bool {
    match ctx.rng.pick_weighted(&encounter_weights(
        def,
        explorer.acuity,
        pet(explorer, PetBonus::ExploreFind),
    )) {
        Some(1) => combat(ctx, def, rules, explorer),
        Some(2) => {
            find(ctx, def, explorer);
            return false;
        }
        Some(3) => event(ctx, def, explorer),
        _ => return false,
    }
    true
}

fn find(ctx: &mut TickContext<'_>, def: &ExplorationDef, explorer: &mut Explorer) {
    let reached = def
        .find_tables
        .iter()
        .filter(|t| t.min_hours <= explorer.hours);
    let Some(table) = reached.max_by_key(|t| t.min_hours) else {
        return;
    };
    let fortune = fortune(ctx, explorer.resident);
    for found in loot::roll(ctx.registry, ctx.rng, &table.table, fortune) {
        journal::found(ctx, explorer.resident, &found);
        keep(ctx, explorer.resident, found);
    }
}

fn event(ctx: &mut TickContext<'_>, def: &ExplorationDef, explorer: &mut Explorer) {
    let hours = explorer.hours;
    let reached = def.events.iter().filter(|e| e.min_hours <= hours);
    let Some(event) = ctx.rng.pick_weighted_by(reached, |e| e.weight) else {
        return;
    };
    for effect in &event.effects {
        match effect {
            EventEffect::Resources(resources) => {
                for (resource, &(min, max)) in resources {
                    let max = i64::from(max).saturating_add(1);
                    let units = ctx.rng.range(i64::from(min), max);
                    let resource = resource.clone();
                    let amount = Milli::from_units(units);
                    keep(ctx, explorer.resident, Loot::Resource { resource, amount });
                }
            }
            &EventEffect::Xp(amount) => {
                let (registry, events) = (ctx.registry, &mut *ctx.events);
                progression::grant_xp(ctx.state, registry, events, explorer.resident, amount);
            }
            &EventEffect::Radiation(amount) => {
                add_radiation(ctx, explorer.resident, amount);
            }
            &EventEffect::Damage(amount) => {
                let resist = pet(explorer, PetBonus::DamageResist);
                damage(ctx, explorer.resident, pets::divided(amount, resist));
            }
            &EventEffect::Heal(amount) => heal(ctx, explorer.resident, amount),
        }
    }
    let params = journal::params(ctx.state, ctx.registry, explorer.resident);
    let kind = EntryKind::Event(event.id.clone());
    journal::write(ctx, explorer.resident, kind, params);
}

/// The currency found in one round: a draw of the cells, raised by the fortune.
fn cells(ctx: &mut TickContext<'_>, def: &ExplorationDef, explorer: &mut Explorer) {
    let max = i64::from(def.cells_max).saturating_add(1);
    let drawn = ctx.rng.range(i64::from(def.cells_min), max);
    let percent = i64::try_from(percent_with(explorer.luck, def.cells_aptitude_weight));
    let percent = percent.unwrap_or(i64::MAX);
    // Milli-units: drawn × 1 000 × percent / 100.
    let amount = Milli::from_millis(drawn.saturating_mul(10).saturating_mul(percent));
    let amount = pets::multiplied(amount, pet(explorer, PetBonus::ExploreCells));
    let resource = ctx.registry.rules().currency.clone();
    keep(ctx, explorer.resident, Loot::Resource { resource, amount });
}

/// Automatic care at the end of a round: at most one anti-rad, then at most one medkit.
fn care(ctx: &mut TickContext<'_>, rules: &OutsideRulesDef, explorer: &mut Explorer) {
    let registry = ctx.registry;
    let carries = explorer.medkits > 0 || explorer.antirads > 0;
    let Some(healing) = registry.rules().healing.as_ref().filter(|_| carries) else {
        return;
    };
    let Some(person) = ctx.state.residents.get_mut(&explorer.resident) else {
        return;
    };
    let max = person.max_health(registry.rules().base_max_health);
    let mut removed = None;
    if explorer.antirads > 0 && person.radiation >= max.scale_bp(rules.auto_antirad_threshold) {
        let dose = removed_by(registry, healing, person);
        person.radiation -= dose;
        explorer.antirads -= 1;
        removed = Some(dose);
    }
    let ceiling = health::effective_max_health(registry, person);
    let mut healed = None;
    if explorer.medkits > 0 && person.health <= ceiling.scale_bp(rules.auto_heal_threshold) {
        let gain = healed_by(registry, healing, person);
        person.health += gain;
        explorer.medkits -= 1;
        healed = Some(gain);
    }
    if let Some(amount) = removed {
        journal::about_amount(ctx, explorer.resident, JournalKind::AntiradUsed, amount);
    }
    if let Some(amount) = healed {
        journal::about_amount(ctx, explorer.resident, JournalKind::Healed, amount);
    }
}

/// One fight seen from the explorer (§ 11.3.1), in milli-points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fight {
    /// Health of the enemy.
    enemy: Milli,
    /// Damage of the resident per exchange, more than 0.
    hit: Milli,
    /// Damage of the enemy per exchange.
    enemy_hit: Milli,
    /// Health of the resident.
    health: Milli,
    /// Health below which (included) a medkit is used.
    threshold: Milli,
    /// Highest health of the resident.
    ceiling: Milli,
    /// Health healed by a medkit, before the ceiling.
    medkit: Milli,
    medkits: u32,
    /// Most exchanges.
    exchanges: u32,
}

/// How a fight ends, with the health and the medkits left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FightEnd {
    outcome: Outcome,
    health: Milli,
    medkits: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Won,
    Fled,
    Fallen,
}

/// Exchanges needed to take `amount` down to 0 or less at `per_exchange` (0: never).
fn exchanges_for(amount: Milli, per_exchange: Milli) -> i64 {
    let (amount, per) = (amount.as_millis(), per_exchange.as_millis());
    if per <= 0 {
        return i64::MAX;
    }
    amount.max(1).saturating_add(per - 1) / per
}

/// The result of the exchanges of § 11.3.1, computed by segments: from one medkit to the
/// next, the health of both sides falls steadily.
fn resolve(fight: Fight) -> FightEnd {
    let mut now = fight;
    let mut left = i64::from(fight.exchanges);
    while left > 0 {
        let win = exchanges_for(now.enemy, now.hit);
        let fall = exchanges_for(now.health, now.enemy_hit);
        let care = if now.medkits == 0 {
            i64::MAX
        } else if now.health - now.enemy_hit <= now.threshold {
            1
        } else {
            exchanges_for(now.health - now.threshold, now.enemy_hit)
        };
        let segment = win.min(fall).min(care).min(left);
        if segment == win {
            // The winning hit comes before the last blow of the enemy.
            let health = now.health - now.enemy_hit * (segment - 1);
            return FightEnd {
                outcome: Outcome::Won,
                health,
                medkits: now.medkits,
            };
        }
        now.enemy -= now.hit * segment;
        now.health = (now.health - now.enemy_hit * segment).max(Milli::ZERO);
        if now.health == Milli::ZERO {
            return FightEnd {
                outcome: Outcome::Fallen,
                health: now.health,
                medkits: now.medkits,
            };
        }
        if now.medkits > 0 && now.health <= now.threshold {
            now.health += now.medkit.min(now.ceiling - now.health).max(Milli::ZERO);
            now.medkits -= 1;
        }
        left -= segment;
    }
    FightEnd {
        outcome: Outcome::Fled,
        health: now.health,
        medkits: now.medkits,
    }
}

/// Mean damage per second of `enemy` (§ 11.1): `(min + max) × 500 × 1 000 / interval`.
fn enemy_dps(enemy: &EnemyDef) -> Milli {
    let total = u64::from(enemy.damage_min).saturating_add(u64::from(enemy.damage_max));
    let dps = total
        .saturating_mul(500_000)
        .checked_div(enemy.attack_interval.as_millis())
        .unwrap_or(0);
    Milli::from_millis(i64::try_from(dps).unwrap_or(i64::MAX))
}

/// The fight of `person` against `enemy`, with what the explorer carries.
fn fight_of(
    ctx: &TickContext<'_>,
    def: &ExplorationDef,
    rules: &OutsideRulesDef,
    enemy: &EnemyDef,
    explorer: &Explorer,
) -> Option<Fight> {
    let registry = ctx.registry;
    let person = person(ctx, explorer.resident)?;
    let combat = aptitude(ctx, explorer.resident, &def.combat_aptitude);
    let hit = BASE_DAMAGE
        + DAMAGE_PER_APTITUDE * i64::from(combat)
        + DAMAGE_PER_WEAPON * i64::from(person.gear.damage);
    let ceiling = health::effective_max_health(registry, person);
    let max = person.max_health(registry.rules().base_max_health);
    let healing: Option<&HealingDef> = registry.rules().healing.as_ref();
    Some(Fight {
        enemy: Milli::from_units(i64::from(enemy.health)),
        hit: pets::multiplied(Milli::from_millis(hit), pet(explorer, PetBonus::Damage)),
        enemy_hit: pets::divided(enemy_dps(enemy), pet(explorer, PetBonus::DamageResist)),
        health: person.health,
        threshold: ceiling.scale_bp(rules.auto_heal_threshold),
        ceiling,
        medkit: healing.map_or(Milli::ZERO, |h| max.scale_bp(h.medkit_heal)),
        medkits: if healing.is_some() {
            explorer.medkits
        } else {
            0
        },
        exchanges: def.combat_max_seconds,
    })
}

fn combat(
    ctx: &mut TickContext<'_>,
    def: &ExplorationDef,
    rules: &OutsideRulesDef,
    explorer: &mut Explorer,
) {
    let hours = explorer.hours;
    let reached = def.enemies.iter().filter(|e| e.min_hours <= hours);
    let chosen = ctx.rng.pick_weighted_by(reached, |e| e.weight);
    let registry = ctx.registry;
    let Some(enemy) = chosen.and_then(|e| registry.enemy(&e.enemy)) else {
        return;
    };
    let Some(fight) = fight_of(ctx, def, rules, enemy, explorer) else {
        return;
    };
    let end = resolve(fight);
    explorer.medkits = end.medkits;
    if let Some(person) = ctx.state.residents.get_mut(&explorer.resident) {
        person.health = end.health;
    }
    if end.outcome != Outcome::Won {
        // The fall is told with the enemy that caused it.
        let kind = if end.outcome == Outcome::Fled {
            JournalKind::CombatFled
        } else {
            JournalKind::Fell
        };
        journal::about_enemy(ctx, explorer.resident, kind, &enemy.name_key);
        return;
    }
    explorer.won = true;
    let events = &mut *ctx.events;
    progression::grant_xp(
        ctx.state,
        registry,
        events,
        explorer.resident,
        enemy.xp_reward,
    );
    if let Some(table) = &enemy.loot {
        let fortune = fortune(ctx, explorer.resident);
        for found in loot::roll(registry, ctx.rng, table, fortune) {
            keep(ctx, explorer.resident, found);
        }
    }
    journal::about_enemy(
        ctx,
        explorer.resident,
        JournalKind::CombatWon,
        &enemy.name_key,
    );
}

/// Duration of the way back after `out` outside: `out × return_ratio`, rounded up.
pub(crate) fn return_duration(out: Ms, ratio: Bp) -> Ms {
    out.scale_bp_ceil(ratio)
}

/// The explorer falls (§ 11.3.2): it joins the fallen outside, the loot is kept.
fn fall(ctx: &mut TickContext<'_>, rules: &OutsideRulesDef, resident: ResidentId) {
    let now = ctx.state.time;
    let revivable = modes::revivable(ctx.state, ctx.registry);
    let told = ctx.state.expedition(resident).is_some_and(|expedition| {
        let last = expedition.journal.entries().back();
        last.is_some_and(|e| {
            e.round == expedition.rounds && e.kind == EntryKind::Model(JournalKind::Fell)
        })
    });
    if !told {
        journal::note(ctx, resident, JournalKind::Fell);
    }
    if let Some(expedition) = ctx.state.expeditions.get_mut(&resident) {
        let out = now.checked_sub(expedition.started).unwrap_or(Ms::ZERO);
        let person = ctx.state.residents.get(&resident);
        let speed = person.map_or(0, |person| pets::value(person, PetBonus::ReturnSpeed));
        let return_after = pets::shortened(return_duration(out, rules.return_ratio), speed);
        expedition.phase = ExpeditionPhase::Fallen { return_after };
    }
    if revivable {
        ctx.state.fall_outside(resident);
    } else {
        ctx.state.remove_resident(resident);
    }
    ctx.events.push(SimEvent::ResidentDied { resident });
    ctx.events.push(SimEvent::ExplorerFell { resident });
}

/// A revived explorer comes home, the way computed at its fall (§ 11.3.2).
pub(crate) fn come_home(ctx: &mut TickContext<'_>, resident: ResidentId) {
    let now = ctx.state.time;
    let Some(expedition) = ctx.state.expeditions.get_mut(&resident) else {
        return;
    };
    let ExpeditionPhase::Fallen { return_after } = expedition.phase else {
        return;
    };
    expedition.phase = ExpeditionPhase::Returning {
        arrives_at: now + return_after,
    };
    if let Some(person) = ctx.state.residents.get_mut(&resident) {
        person.away = Some(Away::Exploring);
    }
}

#[cfg(test)]
#[path = "exploration_tests.rs"]
mod tests;
