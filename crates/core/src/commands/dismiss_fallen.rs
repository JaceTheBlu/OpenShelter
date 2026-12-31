//! `DismissFallen`: gives up on a fallen resident (GAME_RULES § 9.8).

use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks that the resident is fallen.
pub(crate) fn validate(state: &GameState, resident: ResidentId) -> Result<(), CommandError> {
    if state.fallen_resident(resident).is_none() {
        return Err(CommandError::NotFallen { resident });
    }
    Ok(())
}

/// Removes the resident for good; the bond of its partner ends.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId) {
    ctx.state.fallen.remove(&resident);
    // The body is withdrawn: its exploration, loot and care are lost (§ 11.3.2).
    ctx.state.expeditions.remove(&resident);
    ctx.state.end_bonds_with(resident);
    ctx.events.push(SimEvent::FallenDismissed { resident });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::model::Bond;
    use crate::systems::health;
    use crate::test_support::fixture_sim;
    use crate::units::{Milli, Ms};

    #[test]
    fn a_dismissed_fallen_is_gone_and_its_partner_free() {
        let mut sim = fixture_sim("test_minimal");
        let (victim, partner) = (ResidentId(3), ResidentId(4));
        for (resident, other) in [(victim, partner), (partner, victim)] {
            sim.state_mut().residents.get_mut(&resident).unwrap().bond = Some(Bond {
                partner: other,
                until: Ms::from_seconds(21_600),
            });
        }
        let dismiss = Command::DismissFallen { resident: victim };
        let error = sim.apply(dismiss.clone()).unwrap_err();
        assert_eq!(error, CommandError::NotFallen { resident: victim });
        sim.state_mut().residents.get_mut(&victim).unwrap().health = Milli::ZERO;
        sim.run_system(health::remove_dead);
        // Fallen, not lost: the partner keeps the bond (Q-081).
        assert!(sim.state().resident(partner).unwrap().bond().is_some());
        sim.drain_events();
        sim.apply(dismiss).unwrap();
        assert_eq!(
            sim.drain_events(),
            [SimEvent::FallenDismissed { resident: victim }]
        );
        assert_eq!(sim.state().fallen().count(), 0);
        assert_eq!(sim.state().resident(partner).unwrap().bond(), None);
    }
}
