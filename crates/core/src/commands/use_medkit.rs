//! `UseMedkit`: takes one medkit from the stock and heals a resident (GAME_RULES § 9.7).

use crate::data::Registry;
use crate::data::defs::HealingDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId};
use crate::model::Resident;
use crate::state::GameState;
use crate::systems::{TickContext, health};
use crate::units::Milli;

/// Quantity used at once: one unit.
pub(crate) const DOSE: Milli = Milli::from_units(1);

/// Checks, in this order: the resident exists, the packs have `rules.healing`, the resident
/// is below its effective maximum health, the stock holds one unit.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Result<(), CommandError> {
    let (person, healing) = patient(state, registry, resident)?;
    if healed_by(registry, healing, person) == Milli::ZERO {
        return Err(CommandError::NotInjured { resident });
    }
    check_stock(state, &healing.medkit_resource)
}

/// The resident and the healing rules: the first two checks of the two medical commands.
pub(crate) fn patient<'a>(
    state: &'a GameState,
    registry: &'a Registry,
    resident: ResidentId,
) -> Result<(&'a Resident, &'a HealingDef), CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    let Some(healing) = &registry.rules().healing else {
        return Err(CommandError::HealingUnavailable);
    };
    Ok((person, healing))
}

/// Refuses with `NotEnoughResource` if the stock of `resource` is below one [`DOSE`].
pub(crate) fn check_stock(state: &GameState, resource: &ContentId) -> Result<(), CommandError> {
    let available = state.stock(resource);
    if available < DOSE {
        return Err(CommandError::NotEnoughResource {
            resource: resource.clone(),
            needed: DOSE,
            available,
        });
    }
    Ok(())
}

/// Health a medkit would give back: `max_health × medkit_heal`, rounded down, at most up to
/// the effective maximum health.
pub(crate) fn healed_by(registry: &Registry, healing: &HealingDef, person: &Resident) -> Milli {
    let max_health = person.max_health(registry.rules().base_max_health);
    let missing =
        (health::effective_max_health(registry, person) - person.health()).max(Milli::ZERO);
    max_health.scale_bp(healing.medkit_heal).min(missing)
}

/// Takes the unit, heals and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId) {
    let registry = ctx.registry;
    let Ok((person, healing)) = patient(ctx.state, registry, resident) else {
        return;
    };
    let healed = healed_by(registry, healing, person);
    let resource = healing.medkit_resource.clone();
    ctx.state.take(&resource, DOSE);
    if let Some(person) = ctx.state.residents.get_mut(&resident) {
        person.health += healed;
    }
    ctx.events.push(SimEvent::MedkitUsed { resident, healed });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::queries::medkit_preview;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    const PATIENT: ResidentId = ResidentId(3);

    /// `test_minimal` with 2 medkits, resident 3 with a maximum health of 135.5.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.state_mut().stocks.insert(id("test:medkit"), units(2));
        let person = sim.state_mut().residents.get_mut(&PATIENT).unwrap();
        person.health_gained = Milli::from_millis(35_500);
        person.health = units(50);
        sim
    }

    fn health(sim: &Simulation) -> Milli {
        sim.state().resident(PATIENT).unwrap().health()
    }

    fn use_medkit(sim: &mut Simulation) -> Result<(), CommandError> {
        sim.apply(Command::UseMedkit { resident: PATIENT })
    }

    #[test]
    fn a_medkit_heals_a_share_of_the_maximum_health() {
        let mut sim = sim();
        // 135.5 × 40 % = 54.2.
        assert_eq!(
            medkit_preview(sim.state(), sim.registry(), PATIENT),
            Some(Milli::from_millis(54_200))
        );
        use_medkit(&mut sim).unwrap();
        assert_eq!(health(&sim), Milli::from_millis(104_200));
        assert_eq!(sim.state().stock(&id("test:medkit")), units(1));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::MedkitUsed {
                resident: PATIENT,
                healed: Milli::from_millis(54_200)
            }]
        );
        // Capped at the effective maximum: 135.5 − 104.2 = 31.3.
        use_medkit(&mut sim).unwrap();
        assert_eq!(health(&sim), Milli::from_millis(135_500));
        assert_eq!(sim.state().stock(&id("test:medkit")), units(0));
    }

    #[test]
    fn radiation_lowers_the_cap() {
        let mut sim = sim();
        sim.state_mut()
            .residents
            .get_mut(&PATIENT)
            .unwrap()
            .radiation = units(70);
        // 135.5 − 70 = 65.5: 15.5 of the 54.2.
        use_medkit(&mut sim).unwrap();
        assert_eq!(health(&sim), Milli::from_millis(65_500));
    }

    #[test]
    fn refused_commands_change_nothing() {
        let mut sim = sim();
        let unknown = sim
            .apply(Command::UseMedkit {
                resident: ResidentId(99),
            })
            .unwrap_err();
        assert_eq!(
            unknown,
            CommandError::UnknownResident {
                resident: ResidentId(99)
            }
        );
        // Not injured before not enough medkits.
        sim.state_mut().stocks.insert(id("test:medkit"), units(0));
        sim.state_mut().residents.get_mut(&PATIENT).unwrap().health = Milli::from_millis(135_500);
        let error = use_medkit(&mut sim).unwrap_err();
        assert_eq!(error, CommandError::NotInjured { resident: PATIENT });
        assert_eq!(error.code(), "not_injured");
        assert_eq!(
            medkit_preview(sim.state(), sim.registry(), PATIENT),
            Some(Milli::ZERO)
        );
        sim.state_mut().residents.get_mut(&PATIENT).unwrap().health = units(50);
        sim.state_mut()
            .stocks
            .insert(id("test:medkit"), Milli::from_millis(999));
        let before = sim.state().hash();
        let error = use_medkit(&mut sim).unwrap_err();
        assert_eq!(
            error,
            CommandError::NotEnoughResource {
                resource: id("test:medkit"),
                needed: units(1),
                available: Milli::from_millis(999)
            }
        );
        assert_eq!(error.code(), "not_enough_resource");
        assert_eq!(sim.state().hash(), before);
    }

    #[test]
    fn without_healing_rules_there_is_no_medkit() {
        let mut sim = sim();
        sim.rules_mut().healing = None;
        let error = use_medkit(&mut sim).unwrap_err();
        assert_eq!(error, CommandError::HealingUnavailable);
        assert_eq!(error.code(), "unknown_resource");
        assert_eq!(medkit_preview(sim.state(), sim.registry(), PATIENT), None);
    }
}
