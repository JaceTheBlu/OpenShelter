//! Health and radiation of the residents, and their death (GAME_RULES § 2.4 and § 3.5).
//!
//! Once per second of game time ([`HEALTH_PERIOD`]): residents lose health while food is at
//! 0, gain radiation while water is at 0, and regain health when they are assigned to a
//! room without incident. Radiation lowers the effective maximum health. A resident at 0 health dies.

use crate::constants::HEALTH_PERIOD;
use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::model::Resident;
use crate::systems::modes;
use crate::systems::pets;
use crate::systems::{TickContext, share_of_hour};
use crate::units::{Milli, Ms};

/// Health below which a protected resident does not go.
const PROTECTED_HEALTH: Milli = Milli::from_units(1);

/// Changes of one period, the same for every resident.
struct Changes {
    /// Health lost by everyone (food at 0).
    starvation: Milli,
    /// Radiation gained by everyone (water at 0).
    radiation: Milli,
    /// Hourly rate, instant and period of the radiation of thirst, for the pets that
    /// resist it.
    thirst: Option<(Milli, Ms, Ms)>,
    /// Health regained by the residents assigned to a room (food not at 0).
    regeneration: Milli,
}

/// Applies one second of damage, radiation and regeneration, then removes the dead.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let now = ctx.state.time;
    if !now.as_millis().is_multiple_of(HEALTH_PERIOD.as_millis()) {
        return;
    }
    let rules = ctx.registry.rules();
    let starving = ctx.state.stock(&rules.food_resource) <= Milli::ZERO;
    let thirsty = ctx.state.stock(&rules.water_resource) <= Milli::ZERO;
    // A coarse offline step (60 s) covers several periods.
    let period = ctx.step.max(HEALTH_PERIOD);
    let share = |rate| share_of_hour(rate, now, period);
    let changes = Changes {
        starvation: if starving {
            share(rules.starvation_damage_per_hour)
        } else {
            Milli::ZERO
        },
        radiation: if thirsty {
            share(rules.dehydration_rad_per_hour)
        } else {
            Milli::ZERO
        },
        thirst: thirsty.then_some((rules.dehydration_rad_per_hour, now, period)),
        regeneration: if starving {
            Milli::ZERO
        } else {
            share(rules.regen_per_hour)
        },
    };
    // Without damage, somebody who does not regenerate or is already at its maximum
    // stays as it is: if this holds for all, there is nothing to do until an event.
    let harmless = changes.starvation == Milli::ZERO && changes.thirst.is_none();
    if harmless && ctx.steady.as_deref().is_some_and(|steady| steady.healthy) {
        return;
    }
    let state = &mut *ctx.state;
    let mut healthy = harmless;
    let mut dead = false;
    for resident in state.residents.values_mut() {
        // Outside, the exploration and the quests handle the health (§ 11.0).
        if resident.away.is_some() {
            continue;
        }
        // GAME_RULES § 3.5: no regeneration in a room with an incident.
        let regenerates = resident
            .room
            .is_some_and(|room| !state.incidents.contains_key(&room));
        let ceiling = apply(ctx.registry, resident, &changes, regenerates);
        healthy &= !regenerates || resident.health == ceiling;
        dead |= resident.health <= Milli::ZERO;
    }
    // The residents are read a second time only if one died (docs/PERFORMANCE.md § 4.2,
    // measured by `bench_offline`).
    if let Some(steady) = ctx.steady.as_deref_mut() {
        steady.healthy = healthy && !dead;
    }
    if dead {
        remove_dead(ctx);
    }
}

/// Removes every resident at 0 health from the shelter (GAME_RULES § 3.5), each with a
/// `ResidentDied` event. With `rules.revive` they join the fallen (§ 9.8).
pub(crate) fn remove_dead(ctx: &mut TickContext<'_>) {
    let dead: Vec<ResidentId> = ctx
        .state
        .residents()
        .filter(|resident| resident.health <= Milli::ZERO)
        .map(Resident::id)
        .collect();
    let revivable = modes::revivable(ctx.state, ctx.registry);
    for resident in dead {
        if revivable {
            ctx.state.fall(resident);
        } else {
            ctx.state.remove_resident(resident);
        }
        ctx.events.push(SimEvent::ResidentDied { resident });
    }
}

/// Applies `changes` to `resident` (the regeneration only if `regenerates`: assigned to a
/// room without incident): radiation up to the maximum health, then health bounded between
/// 0 and the effective maximum (`max_health − radiation`). A protected resident keeps at
/// least one point of health, its radiation stopping one point below the maximum. Returns
/// the highest health it can have.
fn apply(
    registry: &Registry,
    resident: &mut Resident,
    changes: &Changes,
    regenerates: bool,
) -> Milli {
    let max_health = resident.max_health(registry.rules().base_max_health);
    let (floor, radiation_cap) = if resident.is_protected() {
        let cap = (max_health - PROTECTED_HEALTH).max(Milli::ZERO);
        (PROTECTED_HEALTH, cap)
    } else {
        (Milli::ZERO, max_health)
    };
    // A pet divides the hourly rate, before it is cut into periods: dividing each share
    // would round most of them to nothing.
    let resist = pets::value(resident, PetBonus::RadiationResist);
    let radiation = match changes.thirst {
        Some((rate, now, period)) if resist > 0 => {
            share_of_hour(pets::divided(rate, resist), now, period)
        }
        _ => changes.radiation,
    };
    resident.radiation = (resident.radiation + radiation).min(radiation_cap);
    let mut health = resident.health - changes.starvation;
    if regenerates {
        health += changes.regeneration;
    }
    let ceiling = effective_max_health(registry, resident).max(floor);
    resident.health = health.clamp(floor, ceiling);
    ceiling
}

/// Effective maximum health of `resident` (GAME_RULES § 3.5): `max_health − radiation`,
/// at least 0.
pub(crate) fn effective_max_health(registry: &Registry, resident: &Resident) -> Milli {
    let max_health = resident.max_health(registry.rules().base_max_health);
    (max_health - resident.radiation).max(Milli::ZERO)
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::simulation::Simulation;
    use crate::systems::HOUR;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Milli, Ms};

    fn resident(sim: &mut Simulation, id: u32) -> &mut crate::model::Resident {
        sim.state_mut().residents.get_mut(&ResidentId(id)).unwrap()
    }

    fn health_of(sim: &Simulation, id: u32) -> Milli {
        sim.state().resident(ResidentId(id)).unwrap().health()
    }

    /// Food or water kept at 0 (the consumption leaves it there).
    fn empty(sim: &mut Simulation, resource: &str) {
        sim.state_mut().stocks.insert(id(resource), Milli::ZERO);
    }

    #[test]
    fn hunger_costs_health_at_its_hourly_rate() {
        let mut sim = fixture_sim("test_minimal");
        empty(&mut sim, "test:food");
        sim.advance(HOUR);
        // Unassigned, starting at 100: 100 − 5 = 95 after one hour.
        assert_eq!(health_of(&sim, 3), units(95));
    }

    #[test]
    fn thirst_gives_radiation_which_lowers_the_maximum_health() {
        let mut sim = fixture_sim("test_minimal");
        empty(&mut sim, "test:water");
        sim.advance(HOUR);
        // 5 radiation in one hour: the effective maximum is 100 − 5 = 95.
        let resident = sim.state().resident(ResidentId(3)).unwrap();
        assert_eq!(resident.radiation(), units(5));
        assert_eq!(resident.health(), units(95));
    }

    #[test]
    fn radiation_up_to_the_maximum_health_kills() {
        let mut sim = fixture_sim("test_minimal");
        empty(&mut sim, "test:water");
        resident(&mut sim, 3).radiation = Milli::from_millis(99_999);
        // + 1 milli-point at 1 s (5 000 × 1 000 / 3 600 000 = 1.39 → 1): radiation 100, the
        // maximum; the effective maximum health is 0.
        sim.advance(Ms::from_seconds(1));
        assert!(sim.state().resident(ResidentId(3)).is_none());
    }

    #[test]
    fn assigned_resident_regenerates_up_to_the_effective_maximum() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(1)),
        })
        .unwrap();
        resident(&mut sim, 3).health = units(50);
        resident(&mut sim, 4).health = units(50);
        sim.advance(HOUR);
        // Assigned: 50 + 10 = 60; unassigned: no regeneration.
        assert_eq!(health_of(&sim, 3), units(60));
        assert_eq!(health_of(&sim, 4), units(50));
        // Radiation 30: maximum 70. From 65, +10 per hour stops at 70.
        resident(&mut sim, 3).radiation = units(30);
        resident(&mut sim, 3).health = units(65);
        sim.advance(HOUR);
        assert_eq!(health_of(&sim, 3), units(70));
    }

    #[test]
    fn no_regeneration_during_a_food_shortage() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(1)),
        })
        .unwrap();
        resident(&mut sim, 3).health = units(50);
        empty(&mut sim, "test:food");
        sim.advance(HOUR);
        // docs/QUESTIONS.md Q-013: 50 − 5 = 45, no + 10.
        assert_eq!(health_of(&sim, 3), units(45));
    }

    #[test]
    fn resident_at_zero_health_dies_and_leaves_the_shelter() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(1)),
        })
        .unwrap();
        sim.drain_events();
        resident(&mut sim, 3).health = Milli::from_millis(2);
        empty(&mut sim, "test:food");
        // 5 000 milli-points per hour: 5 000 × 1 000 / 3 600 000 = 1.39 → 1 at 1 s, then
        // 2.78 → 2, so 2 − 1 = 1 at 2 s: 2 − 1 − 1 = 0, dead at 2 s.
        sim.advance(Ms::from_seconds(1));
        assert_eq!(health_of(&sim, 3), Milli::from_millis(1));
        sim.advance(Ms::from_seconds(1));
        assert!(sim.state().resident(ResidentId(3)).is_none());
        assert!(sim.state().room(RoomId(1)).unwrap().residents().is_empty());
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentDied {
                resident: ResidentId(3)
            }]
        );
        // 6 − 1 = 5 residents; the highest population reached stays 6.
        assert_eq!(sim.state().population(), 5);
        assert_eq!(sim.state().max_population_reached(), 6);
    }
}
