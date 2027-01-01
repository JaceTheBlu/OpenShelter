//! `ReviveResident`: brings a fallen resident back for a price (GAME_RULES § 9.8).

use crate::data::Registry;
use crate::data::defs::ReviveDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::model::{Fallen, FallenPlace};
use crate::queries;
use crate::state::GameState;
use crate::systems::{TickContext, exploration, modes, quests};
use crate::units::{Milli, Ms};

/// Checks, in this order: the mode allows it (`revive_disabled`), the resident is fallen, there is a free place
/// (`population_limit` at the limit of the rules, else
/// `population_full`), the player has the price (`not_enough_currency`).
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Result<(), CommandError> {
    if !modes::of(state, registry).revive_allowed {
        return Err(CommandError::ReviveDisabled);
    }
    // Without `rules.revive` nobody falls.
    let (Some(fallen), Some(revive)) = (state.fallen_resident(resident), &registry.rules().revive)
    else {
        return Err(CommandError::NotFallen { resident });
    };
    if state.population() >= state.population_capacity() {
        let limit = registry.rules().max_population;
        return Err(
            if limit.is_some_and(|max| state.population_capacity() >= max) {
                CommandError::PopulationLimit
            } else {
                CommandError::PopulationFull
            },
        );
    }
    queries::check_currency(state, registry, cost_of(revive, fallen))
}

/// `revive_cost_base + revive_cost_per_level × (level − 1)`.
pub(crate) fn cost_of(revive: &ReviveDef, fallen: &Fallen) -> Milli {
    let levels = i64::from(fallen.resident().level().saturating_sub(1));
    revive.cost_base + revive.cost_per_level * levels
}

/// Pays and brings the resident back, healed, without radiation; level, experience,
/// aptitudes, rarity, family and bond are kept. Fallen in the shelter (or its body brought
/// back), it is at the entrance; fallen outside, it comes home; fallen in a team still on
/// its quest, it joins it again (§ 11.0 and § 11.7).
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId) {
    let registry = ctx.registry;
    let Some(revive) = &registry.rules().revive else {
        return;
    };
    let Some(fallen) = ctx.state.fallen.remove(&resident) else {
        return;
    };
    let cost = cost_of(revive, &fallen);
    ctx.state.pay(registry, cost);
    let place = fallen.place;
    let mut person = fallen.resident;
    person.room = None;
    person.radiation = Milli::ZERO;
    person.health = person.max_health(registry.rules().base_max_health);
    person.training_elapsed = Ms::ZERO;
    ctx.state.add_resident(person);
    ctx.events
        .push(SimEvent::ResidentRevived { resident, cost });
    match place {
        Some(FallenPlace::Outside) => exploration::come_home(ctx, resident),
        Some(FallenPlace::Quest { team }) => quests::rejoin(ctx, team, resident),
        Some(FallenPlace::Room(_)) | None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::ids::{ContentId, RoomId};
    use crate::queries::revive_cost;
    use crate::simulation::Simulation;
    use crate::systems::health;
    use crate::test_support::{fixture_sim, id, units};

    const VICTIM: ResidentId = ResidentId(3);
    const PARTNER: ResidentId = ResidentId(4);

    /// `test_minimal` with a generator (room 9) where resident 3, at `level`, fell.
    fn sim_with_fallen(level: u8) -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.state_mut().assign(VICTIM, Some(RoomId(9)));
        for (resident, partner) in [(VICTIM, PARTNER), (PARTNER, VICTIM)] {
            let person = sim.state_mut().residents.get_mut(&resident).unwrap();
            person.bond = Some(crate::model::Bond {
                partner,
                until: Ms::from_seconds(21_600),
            });
        }
        let person = sim.state_mut().residents.get_mut(&VICTIM).unwrap();
        person.level = level;
        person.health = Milli::ZERO;
        person.radiation = units(30);
        person.training_elapsed = Ms::from_seconds(5);
        sim.drain_events();
        sim.run_system(health::remove_dead);
        sim
    }

    fn revive(sim: &mut Simulation) -> Result<(), CommandError> {
        sim.apply(Command::ReviveResident { resident: VICTIM })
    }

    #[test]
    fn a_resident_at_zero_health_falls_where_it_was() {
        let mut sim = sim_with_fallen(1);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentDied { resident: VICTIM }]
        );
        let state = sim.state();
        assert_eq!(state.resident(VICTIM), None);
        assert_eq!(state.population(), 5);
        assert!(state.room(RoomId(9)).unwrap().residents().is_empty());
        let fallen = state.fallen_resident(VICTIM).unwrap();
        assert_eq!(fallen.place(), Some(FallenPlace::Room(RoomId(9))));
        assert_eq!(fallen.fell_at(), Ms::ZERO);
        assert_eq!(fallen.resident().training_elapsed(), Ms::ZERO);
        assert_eq!(state.fallen().count(), 1);
    }

    #[test]
    fn a_fallen_resident_is_revived_for_the_price_of_its_level() {
        // Level 1: 150. Level 50: 150 + 30 × 49 = 1 620.
        for (level, cost) in [(1, 150), (50, 1_620)] {
            let mut sim = sim_with_fallen(level);
            sim.drain_events();
            sim.state_mut()
                .stocks
                .insert(id("test:cells"), units(2_000));
            assert_eq!(
                revive_cost(sim.state(), sim.registry(), VICTIM),
                Some(units(cost))
            );
            revive(&mut sim).unwrap();
            assert_eq!(
                sim.drain_events(),
                [SimEvent::ResidentRevived {
                    resident: VICTIM,
                    cost: units(cost)
                }]
            );
            let state = sim.state();
            assert_eq!(state.stock(&id("test:cells")), units(2_000 - cost));
            assert_eq!(state.fallen_resident(VICTIM), None);
            let person = state.resident(VICTIM).unwrap();
            assert_eq!(person.room(), None);
            assert_eq!(person.level(), level);
            assert_eq!(person.radiation(), Milli::ZERO);
            assert_eq!(person.health(), units(100));
            assert_eq!(person.bond().unwrap().partner, PARTNER);
        }
    }

    #[test]
    fn revival_is_refused_without_place_or_currency() {
        let mut sim = fixture_sim("test_minimal");
        assert_eq!(
            revive(&mut sim).unwrap_err(),
            CommandError::NotFallen { resident: VICTIM }
        );
        assert_eq!(revive(&mut sim).unwrap_err().code(), "not_fallen");
        assert_eq!(revive_cost(sim.state(), sim.registry(), VICTIM), None);
        let mut sim = sim_with_fallen(1);
        // Population 5 of 8: three clones fill the shelter.
        let model = sim.state().resident(PARTNER).unwrap().clone();
        while sim.state().population() < 8 {
            let mut resident = model.clone();
            resident.id = ResidentId(sim.state_mut().next_id());
            sim.state_mut().add_resident(resident);
        }
        sim.state_mut().stocks.insert(id("test:cells"), units(0));
        let error = revive(&mut sim).unwrap_err();
        assert_eq!(error, CommandError::PopulationFull);
        assert_eq!(error.code(), "population_full");
        // The same full shelter at the limit of the rules: another reason.
        sim.rules_mut().max_population = Some(8);
        let error = revive(&mut sim).unwrap_err();
        assert_eq!(error, CommandError::PopulationLimit);
        assert_eq!(error.code(), "population_limit");
        sim.rules_mut().max_population = None;
        sim.state_mut().remove_resident(ResidentId(8));
        let before = sim.state().hash();
        let error = revive(&mut sim).unwrap_err();
        assert_eq!(error.code(), "not_enough_currency");
        assert_eq!(sim.state().hash(), before);
    }

    #[test]
    fn without_revive_rules_death_is_final() {
        let mut sim = fixture_sim("test_minimal");
        sim.rules_mut().revive = None;
        sim.state_mut().residents.get_mut(&VICTIM).unwrap().health = Milli::ZERO;
        sim.run_system(health::remove_dead);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentDied { resident: VICTIM }]
        );
        assert_eq!(sim.state().resident(VICTIM), None);
        assert_eq!(sim.state().fallen().count(), 0);
    }

    #[test]
    fn a_destroyed_room_sends_its_fallen_to_the_entrance() {
        let mut sim = sim_with_fallen(1);
        sim.apply(Command::DestroyRoom { room: RoomId(9) }).unwrap();
        assert_eq!(sim.state().fallen_resident(VICTIM).unwrap().place(), None);
    }

    #[test]
    fn a_merged_room_keeps_its_fallen() {
        let mut sim = fixture_sim("test_minimal");
        let build = |sim: &mut Simulation, column| {
            sim.apply(Command::BuildRoom {
                def: id("test:generator"),
                floor: 0,
                column,
            })
            .unwrap();
        };
        build(&mut sim, 4);
        // Room 9 upgraded so that the next one, room 10, does not merge yet.
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().level = 2;
        build(&mut sim, 7);
        sim.state_mut().assign(VICTIM, Some(RoomId(10)));
        sim.state_mut().residents.get_mut(&VICTIM).unwrap().health = Milli::ZERO;
        sim.run_system(health::remove_dead);
        sim.apply(Command::UpgradeRoom { room: RoomId(10) })
            .unwrap();
        // 10 is absorbed by 9.
        assert_eq!(sim.state().room(RoomId(10)), None);
        let fallen = sim.state().fallen_resident(VICTIM).unwrap();
        assert_eq!(fallen.place(), Some(FallenPlace::Room(RoomId(9))));
    }

    #[test]
    fn the_dead_of_the_offline_progression_fall_and_are_reported() {
        let mut sim = fixture_sim("test_minimal");
        sim.without_wanderers();
        let report = sim.catch_up(Ms::from_seconds(86_400));
        assert_eq!(report.deaths.len(), 6);
        assert_eq!(sim.state().fallen().count(), 6);
        assert_eq!(sim.state().population(), 0);
        let unknown: ContentId = id("test:unknown");
        assert_eq!(sim.state().stock(&unknown), Milli::ZERO);
    }
}
