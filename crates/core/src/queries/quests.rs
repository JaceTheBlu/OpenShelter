//! Queries of the quests (GAME_RULES § 11.7).

use crate::commands::{AcceleratorTarget, accelerator_cost_of};
use crate::data::Registry;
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

/// True if quest `id` can be started (§ 11.7): an office, its conditions met, no team on it,
/// never done or repeatable and its delay over.
#[must_use]
pub fn is_quest_available(state: &GameState, registry: &Registry, id: &ContentId) -> bool {
    let (Some(quest), Some(level)) = (registry.quest(id), office_level(state, registry)) else {
        return false;
    };
    if state.quest_teams.values().any(|team| &team.quest == id) {
        return false;
    }
    let requires = &quest.requires;
    let met = state.max_population_reached >= requires.population
        && level >= requires.office_level
        && requires
            .quests
            .iter()
            .all(|done| state.quests_done.contains_key(done));
    if !met {
        return false;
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
}
