//! The fight of a quest room, attack by attack, and the critical gauge (GAME_RULES
//! § 11.8). Every attack is played at its own instant, so the fight is the same whatever
//! the duration of the steps.

use crate::commands::use_medkit::healed_by;
use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::data::defs::{EnemyDef, ItemData, QuestDef, QuestRulesDef};
use crate::events::SimEvent;
use crate::ids::{ResidentId, TeamId};
use crate::model::{Fighter, QuestCombat, QuestPhase, Resident};
use crate::state::GameState;
use crate::systems::modes;
use crate::systems::pets;
use crate::systems::{TickContext, health, progression, quests};
use crate::units::{Bp, Milli, Ms};

/// Base of the percentages of the intervals and of the defense.
const PERCENT: u64 = 100;
/// Milli-points in a point.
const MILLI: i64 = 1_000;

/// Time between two attacks of `person`: `attack_base × 100 / (100 + aptitude × weight)`,
/// rounded up, at least `min_attack`.
pub(crate) fn attack_interval(registry: &Registry, rules: &QuestRulesDef, person: &Resident) -> Ms {
    let value = aptitude(registry, person, &rules.attack_aptitude);
    let weight = u64::from(rules.attack_aptitude_weight);
    let divisor = PERCENT.saturating_add(u64::from(value).saturating_mul(weight));
    let scaled = rules.attack_base.as_millis().saturating_mul(PERCENT);
    Ms::from_millis(scaled.div_ceil(divisor)).max(rules.min_attack)
}

fn aptitude(registry: &Registry, person: &Resident, id: &crate::ids::ContentId) -> u32 {
    registry
        .aptitude_bounds()
        .map_or(0, |bounds| person.effective_aptitude(id, bounds))
}

/// The living members of `team` at the start of a fight at `at`.
pub(crate) fn fighters(
    state: &GameState,
    registry: &Registry,
    team: TeamId,
    at: Ms,
) -> Vec<Fighter> {
    let Some(rules) = &registry.rules().quests else {
        return Vec::new();
    };
    quests::living(state, team)
        .into_iter()
        .filter_map(|member| {
            let person = state.resident(member)?;
            Some(fighter(
                member,
                at + attack_interval(registry, rules, person),
            ))
        })
        .collect()
}

/// A member joining a fight, its first attack at `next`.
pub(crate) const fn fighter(resident: ResidentId, next: Ms) -> Fighter {
    Fighter {
        resident,
        next,
        gauge: Bp::from_bp(0),
        ready_at: None,
        armed: None,
    }
}

/// Who attacks next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Attacker {
    /// The member at this index of the fighters; before the enemies at the same instant.
    Member(usize),
    /// The enemy at this index.
    Enemy(usize),
}

/// The next attack due, in the order of the instants.
fn next_attack(state: &GameState, combat: &QuestCombat) -> Option<(Ms, Attacker)> {
    let members = combat
        .fighters
        .iter()
        .enumerate()
        .filter(|(_, f)| state.resident(f.resident).is_some())
        .map(|(index, f)| (f.next, Attacker::Member(index)));
    let enemies = combat
        .foes
        .iter()
        .enumerate()
        .filter(|(_, foe)| foe.health > Milli::ZERO)
        .map(|(index, foe)| (foe.next, Attacker::Enemy(index)));
    members.chain(enemies).min()
}

/// Plays every attack due of the fight of `team`; true if the fight ended.
pub(crate) fn play(ctx: &mut TickContext<'_>, team: TeamId, quest: &QuestDef) -> bool {
    let now = ctx.state.time;
    let Some(QuestPhase::Combat(combat)) = ctx.state.quest_team(team).map(|t| &t.phase) else {
        return false;
    };
    if next_attack(ctx.state, combat).is_none_or(|(at, _)| at > now) {
        return false;
    }
    let mut combat = combat.clone();
    let registry = ctx.registry;
    let Some(rules) = &registry.rules().quests else {
        return false;
    };
    while let Some((at, attacker)) = next_attack(ctx.state, &combat) {
        if at > now {
            break;
        }
        match attacker {
            Attacker::Member(index) => member_attack(ctx, rules, team, &mut combat, index),
            Attacker::Enemy(index) => enemy_attack(ctx, rules, team, &mut combat, index),
        }
        let victory = combat.foes.iter().all(|foe| foe.health <= Milli::ZERO);
        if victory || quests::living(ctx.state, team).is_empty() {
            end(ctx, team, quest, &combat, victory, at);
            return true;
        }
    }
    if let Some(instance) = ctx.state.quest_teams.get_mut(&team) {
        instance.phase = QuestPhase::Combat(combat);
    }
    false
}

/// Damage of one attack of `person`, before the critical multiplier.
fn member_damage(ctx: &mut TickContext<'_>, rules: &QuestRulesDef, resident: ResidentId) -> Milli {
    let registry = ctx.registry;
    let Some(person) = ctx.state.resident(resident) else {
        return Milli::ZERO;
    };
    let weapon = person
        .weapon
        .and_then(|item| ctx.state.item(item))
        .and_then(|item| registry.item(item.def()));
    let (min, max) = match weapon.map(|def| &def.data) {
        Some(&ItemData::Weapon { min, max }) => (min, max),
        _ => (rules.unarmed_min, rules.unarmed_max),
    };
    let value = i64::from(aptitude(registry, person, &rules.damage_aptitude));
    let drawn = ctx
        .rng
        .range(i64::from(min), i64::from(max).saturating_add(1));
    let damage =
        Milli::from_millis(drawn.saturating_mul(MILLI)) + rules.damage_per_aptitude * value;
    let pet = pets::value_of(ctx.state, resident, PetBonus::Damage);
    pets::multiplied(damage, pet)
}

fn member_attack(
    ctx: &mut TickContext<'_>,
    rules: &QuestRulesDef,
    team: TeamId,
    combat: &mut QuestCombat,
    index: usize,
) {
    let Some(&Fighter {
        resident,
        next,
        armed,
        ..
    }) = combat.fighters.get(index)
    else {
        return;
    };
    let mut damage = member_damage(ctx, rules, resident);
    if let Some(multiplier) = armed {
        damage = damage.scale_bp(multiplier);
    }
    let alive = |foe: &crate::model::Foe| foe.health > Milli::ZERO;
    let aimed = combat
        .target
        .and_then(|target| usize::try_from(target).ok())
        .filter(|&target| combat.foes.get(target).is_some_and(alive));
    let target = aimed.or_else(|| combat.foes.iter().position(alive));
    if let Some(foe) = target.and_then(|target| combat.foes.get_mut(target)) {
        foe.health = (foe.health - damage).max(Milli::ZERO);
    }
    let registry = ctx.registry;
    let Some(person) = ctx.state.resident(resident) else {
        return;
    };
    let interval = attack_interval(registry, rules, person);
    let fortune = aptitude(registry, person, &rules.crit_aptitude);
    let gain = rules
        .crit_base
        .as_bp()
        .saturating_add(rules.crit_per_aptitude.as_bp().saturating_mul(fortune));
    let Some(fighter) = combat.fighters.get_mut(index) else {
        return;
    };
    fighter.next = next + interval;
    if armed.is_some() {
        fighter.armed = None;
    } else if fighter.gauge < Bp::ONE {
        let gauge = fighter.gauge.as_bp().saturating_add(gain);
        fighter.gauge = Bp::from_bp(gauge).min(Bp::ONE);
        if fighter.gauge == Bp::ONE {
            fighter.ready_at = Some(next);
            ctx.events.push(SimEvent::CriticalReady { team, resident });
        }
    }
}

/// Damage of `enemy` on a member: `(min..=max) × 1 000 × 100 / (100 + defense × weight)`,
/// rounded down.
fn enemy_damage(
    ctx: &mut TickContext<'_>,
    rules: &QuestRulesDef,
    enemy: &EnemyDef,
    resident: ResidentId,
) -> Milli {
    let max = i64::from(enemy.damage_max).saturating_add(1);
    let drawn = ctx.rng.range(i64::from(enemy.damage_min), max);
    let value = ctx.state.resident(resident).map_or(0, |person| {
        aptitude(ctx.registry, person, &rules.defense_aptitude)
    });
    let weight = u64::from(rules.defense_aptitude_weight);
    let divisor = PERCENT.saturating_add(u64::from(value).saturating_mul(weight));
    let divisor = i64::try_from(divisor).unwrap_or(i64::MAX);
    let taken = Milli::from_millis(drawn.saturating_mul(MILLI).saturating_mul(100) / divisor);
    taken.scale_bp(modes::of(ctx.state, ctx.registry).enemy_damage)
}

fn enemy_attack(
    ctx: &mut TickContext<'_>,
    rules: &QuestRulesDef,
    team: TeamId,
    combat: &mut QuestCombat,
    index: usize,
) {
    let registry = ctx.registry;
    let Some(foe) = combat.foes.get_mut(index) else {
        return;
    };
    let Some(enemy) = registry.enemy(&foe.enemy) else {
        // Content gone: the enemy no longer fights.
        foe.health = Milli::ZERO;
        return;
    };
    foe.next += enemy.attack_interval;
    let living = quests::living(ctx.state, team);
    let Some(&target) = index
        .checked_rem(living.len())
        .and_then(|at| living.get(at))
    else {
        return;
    };
    let damage = enemy_damage(ctx, rules, enemy, target);
    quests::hurt(ctx, team, target, damage);
    if ctx.offline {
        heal_alone(ctx, team, target);
    }
}

/// Offline, the member hit uses a medkit of the team at the automatic threshold.
fn heal_alone(ctx: &mut TickContext<'_>, team: TeamId, resident: ResidentId) {
    let registry = ctx.registry;
    let (Some(healing), Some(outside)) = (&registry.rules().healing, &registry.rules().outside)
    else {
        return;
    };
    let medkits = ctx.state.quest_team(team).map_or(0, |t| t.medkits);
    let Some(person) = ctx.state.residents.get_mut(&resident) else {
        return;
    };
    let ceiling = health::effective_max_health(registry, person);
    if medkits == 0 || person.health > ceiling.scale_bp(outside.auto_heal_threshold) {
        return;
    }
    let healed = healed_by(registry, healing, person);
    person.health += healed;
    if let Some(instance) = ctx.state.quest_teams.get_mut(&team) {
        instance.medkits = medkits - 1;
    }
    ctx.events.push(SimEvent::MedkitUsed { resident, healed });
}

/// The fight ends at `at`: experience and the room cleared, or the team decimated.
fn end(
    ctx: &mut TickContext<'_>,
    team: TeamId,
    quest: &QuestDef,
    combat: &QuestCombat,
    victory: bool,
    at: Ms,
) {
    let enemies = u32::try_from(combat.foes.len()).unwrap_or(u32::MAX);
    ctx.events.push(SimEvent::CombatEnded {
        team,
        victory,
        enemies,
    });
    if !victory {
        quests::fail_if_decimated(ctx, team);
        return;
    }
    let registry = ctx.registry;
    let xp = combat
        .foes
        .iter()
        .filter_map(|foe| registry.enemy(&foe.enemy))
        .fold(0_u32, |total, enemy| total.saturating_add(enemy.xp_reward));
    for member in quests::living(ctx.state, team) {
        progression::grant_xp(ctx.state, registry, ctx.events, member, xp);
    }
    quests::clear_room(ctx, team, quest, combat.room, at);
}

#[cfg(test)]
#[path = "quest_combat_tests.rs"]
mod tests;
