//! The quest teams: ways, rooms, dialogues, rewards and falls (GAME_RULES § 11.7).
//!
//! Slot 11 of the step (docs/ARCHITECTURE.md § 3.3); it also runs offline. Each deadline
//! starts the next phase at its own instant, not at the end of the step, so that a quest is
//! the same whatever the duration of the steps (docs/QUESTIONS.md Q-126).

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::data::defs::{CheckDef, DialogueDef, EnemyCount, QuestDef, QuestEffect, QuestRulesDef};
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId, TeamId};
use crate::model::CrateSource;
use crate::model::{
    Away, Expedition, ExpeditionPhase, FallenPlace, Foe, ItemSource, Journal, LootBag, QuestCombat,
    QuestOutcome, QuestPhase, QuestRecord,
};
use crate::state::GameState;
use crate::systems::modes;
use crate::systems::{TickContext, loot, progression, quest_combat};
use crate::systems::{crates, pets};
use crate::units::{Bp, Milli, Ms};

/// Chance of a check when the aptitude equals the difficulty.
const CHECK_BASE: i64 = 5_000;
/// Chance added by each point above the difficulty.
const CHECK_PER_POINT: i64 = 1_000;
/// Lowest chance of a check.
const CHECK_MIN: i64 = 500;
/// Highest chance of a check.
const CHECK_MAX: i64 = 9_500;

/// Moves every team whose deadline has passed, in the order of their identifiers.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    if ctx.state.quest_teams.is_empty() {
        return;
    }
    let now = ctx.state.time;
    let due: Vec<TeamId> = ctx
        .state
        .quest_teams
        .values()
        .filter(|team| match &team.phase {
            QuestPhase::Outbound { arrives_at } | QuestPhase::Returning { arrives_at, .. } => {
                *arrives_at <= now
            }
            QuestPhase::Dialogue { until, .. } | QuestPhase::Walking { until, .. } => *until <= now,
            QuestPhase::Combat(_) => true,
        })
        .map(|team| team.id)
        .collect();
    for team in due {
        while advance(ctx, team) {}
    }
}

/// One transition of `team`, if it is due.
fn advance(ctx: &mut TickContext<'_>, id: TeamId) -> bool {
    let now = ctx.state.time;
    let registry = ctx.registry;
    let Some(team) = ctx.state.quest_teams.get(&id) else {
        return false;
    };
    let Some(quest) = registry.quest(&team.quest) else {
        return false;
    };
    match team.phase {
        QuestPhase::Outbound { arrives_at } if arrives_at <= now => {
            enter_room(ctx, id, quest, 0, arrives_at);
        }
        QuestPhase::Walking { room, until } if until <= now => {
            enter_room(ctx, id, quest, room, until);
        }
        QuestPhase::Dialogue { room, until } if until <= now => {
            let Some(option) = default_option(quest, room) else {
                return false;
            };
            resolve(ctx, id, room, option, until);
        }
        QuestPhase::Combat(_) => return quest_combat::play(ctx, id, quest),
        QuestPhase::Returning {
            arrives_at,
            outcome,
        } if arrives_at <= now => {
            arrive(ctx, id, quest, outcome, arrives_at);
        }
        _ => return false,
    }
    true
}

fn rules(registry: &Registry) -> Option<&QuestRulesDef> {
    registry.rules().quests.as_ref()
}

/// Duration of the way to the location of `quest`.
pub(crate) fn travel(registry: &Registry, quest: &QuestDef) -> Ms {
    registry
        .location(&quest.location)
        .map_or(Ms::ZERO, |location| location.travel)
}

fn dialogue(quest: &QuestDef, room: u32) -> Option<&DialogueDef> {
    let room = usize::try_from(room).ok()?;
    quest.rooms.get(room)?.dialogue.as_ref()
}

fn default_option(quest: &QuestDef, room: u32) -> Option<u32> {
    let options = &dialogue(quest, room)?.options;
    let index = options.iter().position(|option| option.is_default)?;
    u32::try_from(index).ok()
}

fn set_phase(state: &mut GameState, team: TeamId, phase: QuestPhase) {
    if let Some(team) = state.quest_teams.get_mut(&team) {
        team.phase = phase;
    }
}

/// The team reaches the quest room `room` at `at`: its dialogue, else its fight.
fn enter_room(ctx: &mut TickContext<'_>, id: TeamId, quest: &QuestDef, room: u32, at: Ms) {
    ctx.events
        .push(SimEvent::QuestRoomReached { team: id, room });
    if dialogue(quest, room).is_some() {
        let timeout = rules(ctx.registry).map_or(Ms::ZERO, |rules| rules.dialogue_timeout);
        let until = at + timeout;
        set_phase(ctx.state, id, QuestPhase::Dialogue { room, until });
    } else {
        fight(ctx, id, quest, room, &[], at);
    }
}

/// Starts the fight of `room` with its enemies and `added`; the room is cleared at once
/// without enemy.
fn fight(
    ctx: &mut TickContext<'_>,
    id: TeamId,
    quest: &QuestDef,
    room: u32,
    added: &[EnemyCount],
    at: Ms,
) {
    let registry = ctx.registry;
    let own = usize::try_from(room)
        .ok()
        .and_then(|room| quest.rooms.get(room))
        .map_or(&[][..], |room| &room.enemies);
    let mut foes = Vec::new();
    for entry in own.iter().chain(added) {
        let Some(enemy) = registry.enemy(&entry.enemy) else {
            continue;
        };
        for _ in 0..entry.count {
            foes.push(Foe {
                enemy: enemy.id.clone(),
                health: Milli::from_units(i64::from(enemy.health)),
                next: at + enemy.attack_interval,
            });
        }
    }
    if foes.is_empty() {
        clear_room(ctx, id, quest, room, at);
        return;
    }
    let combat = QuestCombat {
        room,
        foes,
        since: at,
        fighters: quest_combat::fighters(ctx.state, registry, id, at),
        target: None,
    };
    set_phase(ctx.state, id, QuestPhase::Combat(combat));
}

/// The living members of `team`, in the order of their places.
pub(crate) fn living(state: &GameState, team: TeamId) -> Vec<ResidentId> {
    state.quest_teams.get(&team).map_or_else(Vec::new, |team| {
        let members = team.members.iter().copied();
        members
            .filter(|&member| state.resident(member).is_some())
            .collect()
    })
}

/// Fortune of a draw of the team: the mean of its living members, rounded down.
fn team_fortune(state: &GameState, registry: &Registry, team: TeamId) -> u32 {
    let members = living(state, team);
    let (Some(fortune), Some(bounds)) = (
        registry.rules().fortune_aptitude.as_ref(),
        registry.aptitude_bounds(),
    ) else {
        return 0;
    };
    let total = members
        .iter()
        .filter_map(|&member| state.resident(member))
        .map(|person| person.effective_aptitude(fortune, bounds))
        .fold(0, u32::saturating_add);
    total
        .checked_div(u32::try_from(members.len()).unwrap_or(u32::MAX))
        .unwrap_or(0)
}

/// Draws `table` into the loot of the team.
fn draw(ctx: &mut TickContext<'_>, id: TeamId, table: &ContentId) {
    let fortune = team_fortune(ctx.state, ctx.registry, id);
    let found = loot::roll(ctx.registry, ctx.rng, table, fortune);
    if let Some(team) = ctx.state.quest_teams.get_mut(&id) {
        for loot in found {
            team.loot.add(loot);
        }
    }
}

/// The room is cleared at `at`: its loot, then on to the next one or home.
pub(crate) fn clear_room(
    ctx: &mut TickContext<'_>,
    id: TeamId,
    quest: &QuestDef,
    room: u32,
    at: Ms,
) {
    let index = usize::try_from(room).unwrap_or(usize::MAX);
    if let Some(table) = quest.rooms.get(index).and_then(|r| r.loot.as_ref()) {
        draw(ctx, id, table);
    }
    let next = room.saturating_add(1);
    let phase = if usize::try_from(next).is_ok_and(|next| next < quest.rooms.len()) {
        let walk = rules(ctx.registry).map_or(Ms::ZERO, |rules| rules.room_walk);
        QuestPhase::Walking {
            room: next,
            until: at + walk,
        }
    } else {
        QuestPhase::Returning {
            arrives_at: at + travel(ctx.registry, quest),
            outcome: QuestOutcome::Completed,
        }
    };
    set_phase(ctx.state, id, phase);
}

/// Chance of the check: `5 000 + (best − difficulty) × 1 000`, from 500 to 9 500.
pub(crate) fn check_chance(best: u32, difficulty: u32) -> Bp {
    let margin = i64::from(best) - i64::from(difficulty);
    let chance = (CHECK_BASE + CHECK_PER_POINT * margin).clamp(CHECK_MIN, CHECK_MAX);
    Bp::from_bp(u32::try_from(chance).unwrap_or(0))
}

/// Rolls the check with the best living member; a success without check.
fn passes(ctx: &mut TickContext<'_>, id: TeamId, check: Option<&CheckDef>) -> bool {
    let Some(check) = check else {
        return true;
    };
    let bounds = ctx.registry.aptitude_bounds();
    let best = living(ctx.state, id)
        .into_iter()
        .filter_map(|member| {
            let person = ctx.state.resident(member)?;
            Some(person.effective_aptitude(&check.aptitude, bounds?))
        })
        .max()
        .unwrap_or(0);
    ctx.rng.roll_bp(check_chance(best, check.difficulty))
}

/// Applies the option `option` of the dialogue of `room` at `at`, then goes on.
pub(crate) fn resolve(ctx: &mut TickContext<'_>, id: TeamId, room: u32, option: u32, at: Ms) {
    let registry = ctx.registry;
    let Some(quest) = ctx
        .state
        .quest_teams
        .get(&id)
        .and_then(|team| registry.quest(&team.quest))
    else {
        return;
    };
    let index = usize::try_from(option).unwrap_or(usize::MAX);
    let Some(chosen) = dialogue(quest, room).and_then(|d| d.options.get(index)) else {
        return;
    };
    let success = passes(ctx, id, chosen.check.as_ref());
    ctx.events.push(SimEvent::QuestDialogueResolved {
        team: id,
        option,
        success,
    });
    let effects = if success {
        &chosen.success
    } else {
        &chosen.failure
    };
    let mut skip = false;
    let mut added: Vec<EnemyCount> = Vec::new();
    for effect in effects {
        match effect {
            QuestEffect::SkipCombat => skip = true,
            QuestEffect::AddEnemies(enemies) => added.extend(enemies.iter().cloned()),
            QuestEffect::Resources(resources) => add_resources(ctx.state, id, resources),
            QuestEffect::Loot(table) => draw(ctx, id, table),
            &QuestEffect::Xp(amount) => grant_team_xp(ctx, id, amount),
            &QuestEffect::Damage(amount) => {
                for member in living(ctx.state, id) {
                    hurt(ctx, id, member, amount);
                }
            }
        }
    }
    if fail_if_decimated(ctx, id) {
        return;
    }
    if skip {
        clear_room(ctx, id, quest, room, at);
    } else {
        fight(ctx, id, quest, room, &added, at);
    }
}

fn add_resources(state: &mut GameState, id: TeamId, resources: &BTreeMap<ContentId, Milli>) {
    if let Some(team) = state.quest_teams.get_mut(&id) {
        for (resource, &amount) in resources {
            team.loot.add_resource(resource.clone(), amount);
        }
    }
}

fn grant_team_xp(ctx: &mut TickContext<'_>, id: TeamId, amount: u32) {
    for member in living(ctx.state, id) {
        let events = &mut *ctx.events;
        progression::grant_xp(ctx.state, ctx.registry, events, member, amount);
    }
}

/// Takes `damage` from the health of `member`, who falls at 0 (§ 11.7): linked to the team,
/// or gone without `rules.revive`.
pub(crate) fn hurt(ctx: &mut TickContext<'_>, team: TeamId, member: ResidentId, damage: Milli) {
    let Some(person) = ctx.state.residents.get_mut(&member) else {
        return;
    };
    let resist = pets::value(person, PetBonus::DamageResist);
    let damage = pets::divided(damage, resist);
    person.health = (person.health - damage).max(Milli::ZERO);
    if person.health > Milli::ZERO {
        return;
    }
    if modes::revivable(ctx.state, ctx.registry) {
        ctx.state.fall_at(member, Some(FallenPlace::Quest { team }));
    } else {
        ctx.state.remove_resident(member);
    }
    ctx.events.push(SimEvent::ResidentDied { resident: member });
}

/// Without any living member the quest fails at once: the loot is lost, the team erased,
/// the fallen stay outside. True if it failed.
pub(crate) fn fail_if_decimated(ctx: &mut TickContext<'_>, id: TeamId) -> bool {
    if !living(ctx.state, id).is_empty() {
        return false;
    }
    let Some(team) = ctx.state.quest_teams.remove(&id) else {
        return false;
    };
    // Each one revived comes home alone, without loot.
    let way = ctx
        .registry
        .quest(&team.quest)
        .map_or(Ms::ZERO, |quest| travel(ctx.registry, quest));
    for member in &team.members {
        if let Some(fallen) = ctx.state.fallen.get_mut(member)
            && fallen.place == Some(FallenPlace::Quest { team: id })
        {
            fallen.place = Some(FallenPlace::Outside);
            let alone = Expedition {
                resident: *member,
                started: ctx.state.time,
                rounds: 0,
                medkits: 0,
                antirads: 0,
                phase: ExpeditionPhase::Fallen { return_after: way },
                loot: LootBag::default(),
                journal: Journal::default(),
            };
            ctx.state.expeditions.insert(*member, alone);
        }
    }
    ctx.events.push(SimEvent::QuestFailed {
        team: id,
        quest: team.quest,
    });
    true
}

/// A member revived while the team is on its quest joins it again; in a fight, it attacks
/// one interval later.
pub(crate) fn rejoin(ctx: &mut TickContext<'_>, id: TeamId, member: ResidentId) {
    let registry = ctx.registry;
    let now = ctx.state.time;
    let next = rules(registry).and_then(|rules| {
        let person = ctx.state.resident(member)?;
        Some(now + quest_combat::attack_interval(registry, rules, person))
    });
    let Some(team) = ctx.state.quest_teams.get_mut(&id) else {
        return;
    };
    if let Some(person) = ctx.state.residents.get_mut(&member) {
        person.away = Some(Away::Quest { team: id });
    }
    let (QuestPhase::Combat(combat), Some(next)) = (&mut team.phase, next) else {
        return;
    };
    if let Some(fighter) = combat.fighters.iter_mut().find(|f| f.resident == member) {
        fighter.next = next;
        return;
    }
    // Fallen before this fight: back in the order of the places.
    let seat = |resident| team.members.iter().position(|&m| m == resident);
    let at = combat
        .fighters
        .iter()
        .take_while(|f| seat(f.resident) < seat(member))
        .count();
    combat
        .fighters
        .insert(at, quest_combat::fighter(member, next));
}

/// The team comes home: the living and the bodies to the entrance, the care to the stock,
/// the loot and, for a completed quest, the rewards.
fn arrive(ctx: &mut TickContext<'_>, id: TeamId, quest: &QuestDef, outcome: QuestOutcome, at: Ms) {
    let registry = ctx.registry;
    let members = living(ctx.state, id);
    let fortune = team_fortune(ctx.state, registry, id);
    let Some(team) = ctx.state.quest_teams.remove(&id) else {
        return;
    };
    for member in &team.members {
        if let Some(person) = ctx.state.residents.get_mut(member) {
            person.away = None;
        }
        if let Some(fallen) = ctx.state.fallen.get_mut(member)
            && fallen.place == Some(FallenPlace::Quest { team: id })
        {
            fallen.place = None;
        }
    }
    let mut stored = BTreeMap::new();
    if let Some(healing) = &registry.rules().healing {
        let resource = &healing.medkit_resource;
        let amount = Milli::from_units(team.medkits.into());
        let amount = ctx.state.store(resource, amount);
        stored.insert(resource.clone(), amount);
    }
    let mut deliver = |ctx: &mut TickContext<'_>, bag: &LootBag, source| {
        for (resource, amount) in
            loot::deliver(ctx.state, registry, ctx.rng, ctx.events, bag, source)
        {
            *stored.entry(resource).or_insert(Milli::ZERO) += amount;
        }
    };
    let quest_id = team.quest.clone();
    if outcome == QuestOutcome::Completed {
        let rewards = &quest.rewards;
        let bag = LootBag {
            resources: rewards.resources.clone(),
            items: rewards.items.clone(),
            plans: rewards.plans.clone(),
            legends: rewards.legends.iter().cloned().map(Some).collect(),
            ..LootBag::default()
        };
        for &member in &members {
            let events = &mut *ctx.events;
            progression::grant_xp(ctx.state, registry, events, member, rewards.xp);
        }
        deliver(ctx, &bag, ItemSource::Quest);
        if let Some(table) = &rewards.loot {
            let mut bag = LootBag::default();
            for found in loot::roll(registry, ctx.rng, table, fortune) {
                bag.add(found);
            }
            deliver(ctx, &bag, ItemSource::Quest);
        }
        for (supply, &count) in &rewards.crates {
            let events = &mut *ctx.events;
            crates::receive(
                ctx.state,
                registry,
                events,
                supply,
                count,
                CrateSource::Quest,
            );
        }
    }
    deliver(ctx, &team.loot, ItemSource::Loot);
    if let Some(gains) = ctx.offline_gains.as_deref_mut() {
        for (resource, amount) in stored {
            *gains.entry(resource).or_insert(Milli::ZERO) += amount;
        }
    }
    let team = id;
    let quest = quest_id;
    let event = match outcome {
        QuestOutcome::Completed => {
            let day = ctx.state.calendar;
            let record = ctx
                .state
                .quests_done
                .entry(quest.clone())
                .or_insert(QuestRecord {
                    successes: 0,
                    last_success: at,
                    day,
                });
            record.successes = record.successes.saturating_add(1);
            record.last_success = at;
            record.day = day;
            SimEvent::QuestCompleted { team, quest }
        }
        QuestOutcome::Abandoned => SimEvent::QuestAbandoned { team, quest },
    };
    ctx.events.push(event);
}

#[cfg(test)]
#[path = "quests_tests.rs"]
mod tests;
