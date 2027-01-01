//! Queries of the quests (GAME_RULES § 11.7).

use crate::commands::{AcceleratorTarget, accelerator_cost_of};
use crate::data::Registry;
use crate::data::defs::QuestDef;
use crate::ids::{ContentId, ResidentId, TeamId};
use crate::model::{QuestPhase, QuestRecord};
use crate::state::GameState;
use crate::units::Ms;

/// Teams that can be on a quest at the same time: the slots of the offices at their level;
/// 0 without office.
#[must_use]
pub fn quest_slots(state: &GameState, registry: &Registry) -> u32 {
    state
        .rooms()
        .filter_map(|room| {
            let office = registry.room(room.def())?.quest_office.as_ref()?;
            office.slots.get(room.level()).copied()
        })
        .fold(0, u32::saturating_add)
}

/// Highest level of an office; `None` without office.
fn office_level(state: &GameState, registry: &Registry) -> Option<u8> {
    state
        .rooms()
        .filter(|room| {
            registry
                .room(room.def())
                .is_some_and(|def| def.quest_office.is_some())
        })
        .map(crate::model::Room::level)
        .max()
}

/// What the shelter remembers of the successes of quest `id`.
#[must_use]
pub fn quest_record<'a>(state: &'a GameState, id: &ContentId) -> Option<&'a QuestRecord> {
    state.quests_done.get(id)
}

/// True if the conditions of `quest` are met with an office of level `level`.
fn is_met(state: &GameState, quest: &QuestDef, level: u8) -> bool {
    let requires = &quest.requires;
    state.max_population_reached >= requires.population
        && level >= requires.office_level
        && requires
            .quests
            .iter()
            .all(|done| state.quests_done.contains_key(done))
}

/// Week of the day number `day`, from Monday to Sunday (2000-01-01, day 0, is a Saturday).
const fn week_of(day: u32) -> u32 {
    day.saturating_add(5) / 7
}

/// Rotation of the daily (§ 13.2) and weekly (§ 14.3) quests. The pool is the quests of the
/// same rhythm whose conditions are met, by identifier: `n` of them. With a period `p` (the
/// day number or the week of today's date) and `s` slots, all of them are offered if
/// `n <= s`, else those of index `(p × s + k) mod n` for `k` below `s`. A quest done in the
/// current period (or later) waits for another one. Without date, none is offered.
fn is_offered(state: &GameState, registry: &Registry, quest: &QuestDef, level: u8) -> bool {
    let (Some(today), Some(rules)) = (state.calendar, registry.rules().quests.as_ref()) else {
        return false;
    };
    let (slots, period_of): (u32, fn(u32) -> u32) = if quest.weekly {
        (rules.weekly_slots, week_of)
    } else {
        (rules.daily_slots, |day| day)
    };
    let period = period_of(today.day_number());
    let done_now = state
        .quests_done
        .get(&quest.id)
        .and_then(|record| record.day)
        .is_some_and(|date| period_of(date.day_number()) >= period);
    if done_now {
        return false;
    }
    let pool: Vec<&ContentId> = registry
        .quests()
        .filter(|other| other.daily == quest.daily && other.weekly == quest.weekly)
        .filter(|other| is_met(state, other, level))
        .map(|other| &other.id)
        .collect();
    let (Ok(count), Some(index)) = (
        u64::try_from(pool.len()),
        pool.iter().position(|id| **id == quest.id),
    ) else {
        return false;
    };
    let slots = u64::from(slots);
    if count <= slots {
        return true;
    }
    let first = u64::from(period).saturating_mul(slots) % count;
    let index = u64::try_from(index).unwrap_or(0);
    (index + count - first) % count < slots
}

/// True if quest `id` can be started (§ 11.7): an office, its conditions met, no team on it,
/// never done or repeatable and its delay over; a daily or weekly quest only when its rotation
/// offers it (§ 13.2, § 14.3).
#[must_use]
pub fn is_quest_available(state: &GameState, registry: &Registry, id: &ContentId) -> bool {
    let (Some(quest), Some(level)) = (registry.quest(id), office_level(state, registry)) else {
        return false;
    };
    if state.quest_teams.values().any(|team| &team.quest == id) {
        return false;
    }
    if !is_met(state, quest, level) {
        return false;
    }
    if quest.daily || quest.weekly {
        return is_offered(state, registry, quest, level);
    }
    match (state.quests_done.get(id), quest.repeat_after) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some(record), Some(delay)) => state.time >= record.last_success + delay,
    }
}

/// Every quest that can be started now, by identifier.
#[must_use]
pub fn available_quests<'a>(state: &GameState, registry: &'a Registry) -> Vec<&'a ContentId> {
    registry
        .quests()
        .map(|quest| &quest.id)
        .filter(|id| is_quest_available(state, registry, id))
        .collect()
}

/// The critical indicator of a member whose gauge is full (GAME_RULES § 11.8): its
/// phase at `now` is `(now − ready_at) mod cycle`, best at half the cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CriticalWindow {
    /// Game time the gauge filled.
    pub ready_at: Ms,
    /// Duration of a turn of the indicator.
    pub cycle: Ms,
    /// Distance to half the cycle within which the timing is perfect.
    pub perfect: Ms,
}

/// The critical indicator of `resident` in `team`; `None` while it cannot strike.
#[must_use]
pub fn critical_window(
    state: &GameState,
    registry: &Registry,
    team: TeamId,
    resident: ResidentId,
) -> Option<CriticalWindow> {
    let rules = registry.rules().quests.as_ref()?;
    let QuestPhase::Combat(combat) = state.quest_team(team)?.phase() else {
        return None;
    };
    state.resident(resident)?;
    let fighter = combat
        .fighters()
        .iter()
        .find(|f| f.resident() == resident)?;
    Some(CriticalWindow {
        ready_at: fighter.ready_at()?,
        cycle: rules.crit_cycle,
        perfect: rules.crit_perfect,
    })
}

/// Units of accelerator that ending the wait of `target` would cost; `None` if there is
/// nothing to accelerate.
#[must_use]
pub fn accelerator_cost(
    state: &GameState,
    registry: &Registry,
    target: AcceleratorTarget,
) -> Option<u32> {
    accelerator_cost_of(state, registry, target).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::model::CalendarDate;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.state_mut()
            .stocks
            .insert(id("test:cells"), units(10_000));
        sim
    }

    fn build_office(sim: &mut Simulation, column: u8) -> Result<(), crate::error::CommandError> {
        sim.apply(Command::BuildRoom {
            def: id("test:office"),
            floor: 0,
            column,
        })
    }

    fn available(sim: &Simulation) -> Vec<String> {
        available_quests(sim.state(), sim.registry())
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    fn done(sim: &mut Simulation, quest: &str, last_success: Ms) {
        let record = QuestRecord {
            successes: 1,
            last_success,
            day: None,
        };
        sim.state_mut().quests_done.insert(id(quest), record);
    }

    #[test]
    fn one_office_only() {
        let mut sim = sim();
        assert_eq!(quest_slots(sim.state(), sim.registry()), 0);
        assert_eq!(available(&sim), [] as [&str; 0]);
        build_office(&mut sim, 4).unwrap();
        assert_eq!(quest_slots(sim.state(), sim.registry()), 1);
        let before = sim.state().hash();
        let error = build_office(&mut sim, 7).unwrap_err();
        assert_eq!(error.code(), "room_limit_reached");
        assert_eq!(sim.state().hash(), before);
    }

    #[test]
    fn quests_appear_when_their_conditions_are_met() {
        let mut sim = sim();
        build_office(&mut sim, 4).unwrap();
        // `talk` needs a population of 8, an office of level 2 and `first`.
        assert_eq!(available(&sim), ["test:errand", "test:first"]);
        done(&mut sim, "test:first", Ms::ZERO);
        sim.state_mut().max_population_reached = 8;
        assert_eq!(available(&sim), ["test:errand"]);
        let room = sim
            .state()
            .rooms()
            .find(|r| r.def() == &id("test:office"))
            .map(crate::model::Room::id)
            .unwrap();
        sim.apply(Command::UpgradeRoom { room }).unwrap();
        // Level 2: two teams.
        assert_eq!(quest_slots(sim.state(), sim.registry()), 2);
        assert_eq!(available(&sim), ["test:errand", "test:talk"]);
    }

    #[test]
    fn a_repeatable_quest_comes_back_after_its_delay() {
        let mut sim = sim();
        build_office(&mut sim, 4).unwrap();
        let room = sim
            .state()
            .rooms()
            .find(|r| r.def() == &id("test:office"))
            .map(crate::model::Room::id)
            .unwrap();
        sim.apply(Command::UpgradeRoom { room }).unwrap();
        sim.state_mut().max_population_reached = 8;
        done(&mut sim, "test:first", Ms::ZERO);
        // `talk` repeats after 8 h; done at 100 ms, due at 28 800 100 ms.
        done(&mut sim, "test:talk", Ms::from_millis(100));
        sim.state_mut().time = Ms::from_millis(28_800_000);
        assert_eq!(available(&sim), ["test:errand"]);
        sim.state_mut().time = Ms::from_millis(28_800_100);
        assert_eq!(available(&sim), ["test:errand", "test:talk"]);
    }

    /// A shelter with an office, a population of 20 and the date `day` of January 2027.
    fn rotation(day: u8) -> Simulation {
        let mut sim = sim();
        build_office(&mut sim, 4).unwrap();
        sim.state_mut().max_population_reached = 20;
        date(&mut sim, day);
        sim
    }

    fn date(sim: &mut Simulation, day: u8) {
        let date = CalendarDate {
            year: 2027,
            month: 1,
            day,
        };
        sim.apply(Command::SetCalendarDate { date }).unwrap();
    }

    fn offered(sim: &Simulation) -> Vec<String> {
        let mut quests = available(sim);
        quests.retain(|quest| quest.contains("daily"));
        quests
    }

    #[test]
    fn two_of_the_four_daily_quests_are_offered_each_day() {
        // 2027-01-01 is the day number 9862: 9862 × 2 mod 4 = 0, so the indices 0 and 1;
        // the next day 2 and 3.
        let mut sim = rotation(1);
        assert_eq!(offered(&sim), ["test:daily_1", "test:daily_2"]);
        date(&mut sim, 2);
        assert_eq!(offered(&sim), ["test:daily_3", "test:daily_4"]);
        date(&mut sim, 3);
        assert_eq!(offered(&sim), ["test:daily_1", "test:daily_2"]);
    }

    #[test]
    fn no_daily_quest_without_a_date() {
        let mut sim = sim();
        build_office(&mut sim, 4).unwrap();
        sim.state_mut().max_population_reached = 20;
        assert_eq!(offered(&sim), [] as [&str; 0]);
    }

    #[test]
    fn a_daily_quest_done_today_waits_for_another_day() {
        let mut sim = rotation(3);
        let record = QuestRecord {
            successes: 1,
            last_success: Ms::ZERO,
            day: sim.state().calendar(),
        };
        sim.state_mut()
            .quests_done
            .insert(id("test:daily_1"), record);
        assert_eq!(offered(&sim), ["test:daily_2"]);
        // Two days later the same pair comes back, done or not.
        date(&mut sim, 5);
        assert_eq!(offered(&sim), ["test:daily_1", "test:daily_2"]);
        // A clock set back does not offer it again.
        date(&mut sim, 1);
        assert_eq!(offered(&sim), ["test:daily_2"]);
    }

    fn weekly(sim: &Simulation) -> Vec<String> {
        let mut quests = available(sim);
        quests.retain(|quest| quest.contains("weekly"));
        quests
    }

    #[test]
    fn one_weekly_quest_is_offered_from_monday_to_sunday() {
        // 2027-01-04 is a Monday, of week 1410: 1410 mod 3 = 0.
        let mut sim = rotation(4);
        assert_eq!(weekly(&sim), ["test:weekly_1"]);
        date(&mut sim, 10);
        assert_eq!(weekly(&sim), ["test:weekly_1"]);
        date(&mut sim, 11);
        assert_eq!(weekly(&sim), ["test:weekly_2"]);
        date(&mut sim, 18);
        assert_eq!(weekly(&sim), ["test:weekly_3"]);
    }

    #[test]
    fn a_weekly_quest_done_waits_for_another_week() {
        let mut sim = rotation(4);
        let record = QuestRecord {
            successes: 1,
            last_success: Ms::ZERO,
            day: Some(CalendarDate {
                year: 2027,
                month: 1,
                day: 4,
            }),
        };
        sim.state_mut()
            .quests_done
            .insert(id("test:weekly_1"), record);
        date(&mut sim, 10);
        assert_eq!(weekly(&sim), Vec::<String>::new());
    }

    #[test]
    fn no_weekly_quest_without_a_date() {
        let mut sim = sim();
        build_office(&mut sim, 4).unwrap();
        sim.state_mut().max_population_reached = 20;
        assert_eq!(weekly(&sim), Vec::<String>::new());
    }
}
