//! `UseAntirad`: takes one anti-rad from the stock and lowers the radiation of a resident
//! (GAME_RULES § 9.7).

use crate::commands::use_medkit::{DOSE, check_stock, patient};
use crate::data::Registry;
use crate::data::defs::HealingDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::model::Resident;
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Milli;

/// Checks, in this order: the resident exists, the packs have `rules.healing`, the resident
/// has radiation, the stock holds one unit.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Result<(), CommandError> {
    let (person, healing) = patient(state, registry, resident)?;
    if person.radiation() <= Milli::ZERO {
        return Err(CommandError::NotIrradiated { resident });
    }
    check_stock(state, &healing.antirad_resource)
}

/// Radiation an anti-rad would remove: `max_health × antirad_remove`, rounded down, at most
/// all of it.
pub(crate) fn removed_by(registry: &Registry, healing: &HealingDef, person: &Resident) -> Milli {
    let max_health = person.max_health(registry.rules().base_max_health);
    max_health
        .scale_bp(healing.antirad_remove)
        .min(person.radiation())
}

/// Takes the unit, removes the radiation and reports it; the health does not change.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId) {
    let registry = ctx.registry;
    let Ok((person, healing)) = patient(ctx.state, registry, resident) else {
        return;
    };
    let removed = removed_by(registry, healing, person);
    let resource = healing.antirad_resource.clone();
    ctx.state.take(&resource, DOSE);
    if let Some(person) = ctx.state.residents.get_mut(&resident) {
        person.radiation -= removed;
    }
    ctx.events.push(SimEvent::AntiradUsed { resident, removed });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::queries::antirad_preview;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    const PATIENT: ResidentId = ResidentId(3);

    /// `test_minimal` with 2 anti-rad, resident 3 with a maximum health of 135.5, 60 of
    /// radiation and 50 of health.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.state_mut().stocks.insert(id("test:antirad"), units(2));
        let person = sim.state_mut().residents.get_mut(&PATIENT).unwrap();
        person.health_gained = Milli::from_millis(35_500);
        person.health = units(50);
        person.radiation = units(60);
        sim
    }

    fn use_antirad(sim: &mut Simulation) -> Result<(), CommandError> {
        sim.apply(Command::UseAntirad { resident: PATIENT })
    }

    #[test]
    fn an_antirad_removes_radiation_and_leaves_the_health() {
        let mut sim = sim();
        // 135.5 × 35 % = 47.425.
        assert_eq!(
            antirad_preview(sim.state(), sim.registry(), PATIENT),
            Some(Milli::from_millis(47_425))
        );
        use_antirad(&mut sim).unwrap();
        let person = sim.state().resident(PATIENT).unwrap();
        assert_eq!(person.radiation(), Milli::from_millis(12_575));
        assert_eq!(person.health(), units(50));
        assert_eq!(sim.state().stock(&id("test:antirad")), units(1));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::AntiradUsed {
                resident: PATIENT,
                removed: Milli::from_millis(47_425)
            }]
        );
        // Never below 0.
        use_antirad(&mut sim).unwrap();
        assert_eq!(
            sim.state().resident(PATIENT).unwrap().radiation(),
            Milli::ZERO
        );
    }

    #[test]
    fn refused_commands_change_nothing() {
        let mut sim = sim();
        sim.state_mut().stocks.insert(id("test:antirad"), units(0));
        let before = sim.state().hash();
        let error = use_antirad(&mut sim).unwrap_err();
        assert_eq!(error.code(), "not_enough_resource");
        assert_eq!(sim.state().hash(), before);
        sim.state_mut()
            .residents
            .get_mut(&PATIENT)
            .unwrap()
            .radiation = Milli::ZERO;
        let error = use_antirad(&mut sim).unwrap_err();
        assert_eq!(error, CommandError::NotIrradiated { resident: PATIENT });
        assert_eq!(error.code(), "not_irradiated");
        sim.rules_mut().healing = None;
        let error = use_antirad(&mut sim).unwrap_err();
        assert_eq!(error, CommandError::HealingUnavailable);
        assert_eq!(antirad_preview(sim.state(), sim.registry(), PATIENT), None);
    }
}
