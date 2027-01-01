//! Queries of the outside for the interface (GAME_RULES § 11): who may leave, and how long
//! the way back of an explorer would take.

use crate::commands::{recall_explorer, start_exploration};
use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::error::CommandError;
use crate::ids::ResidentId;
use crate::state::GameState;
use crate::systems::exploration;
use crate::systems::pets;
use crate::units::Ms;

/// Why a resident cannot leave the shelter now; `None`: it can.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepartureCheck {
    /// Refusal `StartExploration` would answer without any care carried.
    pub explore: Option<CommandError>,
    /// Refusal of this resident as a member of a quest team.
    pub quest: Option<CommandError>,
}

/// Whether `resident` can leave, alone or in a team (§ 11.0).
#[must_use]
pub fn departure_check(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> DepartureCheck {
    DepartureCheck {
        explore: start_exploration::validate(state, registry, resident, 0, 0).err(),
        quest: start_exploration::check_can_leave(state, resident).err(),
    }
}

/// Why nobody can leave to explore, whatever the resident: exploration off or as many
/// explorers outside as allowed; `None` when it depends on who leaves.
#[must_use]
pub fn exploration_refusal(state: &GameState, registry: &Registry) -> Option<CommandError> {
    start_exploration::check_shelter(state, registry).err()
}

/// Duration of the way back of `resident` if it were recalled now; `None` while it cannot
/// be recalled.
#[must_use]
pub fn recall_duration(state: &GameState, registry: &Registry, resident: ResidentId) -> Option<Ms> {
    recall_explorer::validate(state, resident).ok()?;
    let rules = registry.rules().outside.as_ref()?;
    let started = state.expedition(resident)?.started();
    let out = state.time.checked_sub(started).unwrap_or(Ms::ZERO);
    let speed = pets::value_of(state, resident, PetBonus::ReturnSpeed);
    let back = exploration::return_duration(out, rules.return_ratio);
    Some(pets::shortened(back, speed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::test_support::fixture_sim;

    #[test]
    fn a_shelter_at_its_limit_of_explorers_says_so() {
        let mut sim = fixture_sim("test_minimal");
        assert_eq!(exploration_refusal(sim.state(), sim.registry()), None);
        let max = sim
            .registry()
            .rules()
            .outside
            .as_ref()
            .unwrap()
            .max_explorers;
        let explorer = ResidentId(3);
        sim.apply(Command::StartExploration {
            resident: explorer,
            medkits: 0,
            antirads: 0,
        })
        .unwrap();
        let expedition = sim.state().expedition(explorer).unwrap().clone();
        for other in 0..max {
            sim.state_mut()
                .expeditions
                .insert(ResidentId(1_000 + other), expedition.clone());
        }
        let refusal = exploration_refusal(sim.state(), sim.registry()).unwrap();
        assert_eq!(refusal.code(), "exploration_limit");
    }

    #[test]
    fn departure_is_refused_once_outside() {
        let mut sim = fixture_sim("test_minimal");
        let resident = ResidentId(3);
        let free = departure_check(sim.state(), sim.registry(), resident);
        assert_eq!((free.explore, free.quest), (None, None));
        sim.apply(Command::StartExploration {
            resident,
            medkits: 0,
            antirads: 0,
        })
        .unwrap();
        let away = departure_check(sim.state(), sim.registry(), resident);
        let refusal = CommandError::ResidentAway { resident };
        assert_eq!(away.explore, Some(refusal.clone()));
        assert_eq!(away.quest, Some(refusal));
    }

    #[test]
    fn recall_duration_is_the_one_of_the_command() {
        let mut sim = fixture_sim("test_minimal");
        let resident = ResidentId(3);
        assert_eq!(recall_duration(sim.state(), sim.registry(), resident), None);
        sim.apply(Command::StartExploration {
            resident,
            medkits: 0,
            antirads: 0,
        })
        .unwrap();
        sim.advance(Ms::from_seconds(10));
        // test_minimal and base: half of the 10 s spent out.
        let back = recall_duration(sim.state(), sim.registry(), resident).unwrap();
        sim.apply(Command::RecallExplorer { resident }).unwrap();
        let phase = sim.state().expedition(resident).unwrap().phase();
        let arrives_at = sim.state().time() + back;
        assert_eq!(
            phase,
            crate::model::ExpeditionPhase::Returning { arrives_at }
        );
    }
}
