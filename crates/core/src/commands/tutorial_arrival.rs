//! `Command::TutorialArrival`: the one resident who knocks at the door for the welcome
//! tutorial (GAME_RULES § 14.5).

use crate::error::CommandError;
use crate::model::ArrivalSource;
use crate::state::GameState;
use crate::systems::{TickContext, resident_factory};

/// Refused once the tutorial of this game is over, or without a free place.
pub(crate) fn validate(state: &GameState) -> Result<(), CommandError> {
    if state.tutorial_over {
        return Err(CommandError::TutorialOver);
    }
    if state.population() >= state.population_capacity() {
        return Err(CommandError::ShelterFull);
    }
    Ok(())
}

/// A wanderer arrives at once, with the rarity and the draws of any wanderer (§ 9.6). It is
/// the only one of the game.
pub(crate) fn execute(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let rarity =
        registry.rules().recruitment.as_ref().and_then(|rules| {
            resident_factory::pick_rarity(registry, ctx.rng, &rules.wanderer_rarity)
        });
    resident_factory::arrive(
        ctx.state,
        registry,
        ctx.rng,
        ctx.events,
        ArrivalSource::Wanderer,
        rarity,
        None,
    );
    ctx.state.tutorial_over = true;
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::ResidentId;
    use crate::model::ArrivalSource;
    use crate::simulation::Simulation;
    use crate::test_support::fixture_sim;

    fn arrivals(events: &[SimEvent]) -> Vec<ResidentId> {
        events
            .iter()
            .filter_map(|event| match event {
                SimEvent::ResidentArrived {
                    resident,
                    source: ArrivalSource::Wanderer,
                } => Some(*resident),
                _ => None,
            })
            .collect()
    }

    fn refused(sim: &mut Simulation) -> CommandError {
        let before = (sim.state().clone(), sim.rng().clone());
        let error = sim.apply(Command::TutorialArrival).unwrap_err();
        assert_eq!((sim.state(), sim.rng()), (&before.0, &before.1));
        error
    }

    #[test]
    fn a_resident_knocks_at_once_and_waits_at_the_entrance() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::TutorialArrival).unwrap();
        let arrived = arrivals(&sim.drain_events());
        assert_eq!(arrived.len(), 1);
        assert_eq!(sim.state().population(), 7);
        let resident = sim.state().resident(arrived[0]).unwrap();
        assert_eq!(resident.room(), None);
        assert!(resident.rarity().is_some());
    }

    #[test]
    fn the_same_seed_brings_the_same_resident() {
        let mut first = fixture_sim("test_minimal");
        let mut second = fixture_sim("test_minimal");
        first.apply(Command::TutorialArrival).unwrap();
        second.apply(Command::TutorialArrival).unwrap();
        assert_eq!(first.state(), second.state());
        assert_eq!(first.rng(), second.rng());
    }

    #[test]
    fn it_works_only_once() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::TutorialArrival).unwrap();
        let error = refused(&mut sim);
        assert_eq!(error, CommandError::TutorialOver);
        assert_eq!(error.code(), "tutorial_over");
    }

    #[test]
    fn it_is_refused_once_the_tutorial_is_over() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::EndTutorial).unwrap();
        // Ending it again changes nothing and is accepted.
        sim.apply(Command::EndTutorial).unwrap();
        assert_eq!(refused(&mut sim), CommandError::TutorialOver);
        assert_eq!(sim.state().population(), 6);
    }

    #[test]
    fn a_full_shelter_is_refused_and_keeps_the_arrival() {
        let mut sim = fixture_sim("test_minimal");
        let model = sim.state().resident(ResidentId(8)).unwrap().clone();
        while sim.state().population() < sim.state().population_capacity() {
            let mut resident = model.clone();
            resident.id = ResidentId(sim.state_mut().next_id());
            sim.state_mut().add_resident(resident);
        }
        let error = refused(&mut sim);
        assert_eq!(error, CommandError::ShelterFull);
        assert_eq!(error.code(), "shelter_full");
        sim.state_mut().remove_resident(ResidentId(8));
        sim.apply(Command::TutorialArrival).unwrap();
    }
}
