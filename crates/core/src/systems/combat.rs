//! The fight of the residents against the incidents of their room (GAME_RULES § 6.2).
//!
//! Once per second of game time ([`COMBAT_PERIOD`]): in each room with an incident, the
//! residents present strike first; if the incident is still there, it hurts each of them
//! (and raiders steal, `systems/raids.rs`). An incident at 0 health is resolved and its
//! `xp_reward` given to the residents present. Raiders at the door only hit the door.

use crate::constants::COMBAT_PERIOD;
use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::Incident;
use crate::state::GameState;
use crate::systems::modes;
use crate::systems::{TickContext, health, progression, raids};
use crate::systems::{pets, robots};
use crate::units::Milli;

/// Damage per second of a resident without aptitude nor weapon: 1 (GAME_RULES § 6.2).
const BASE_DAMAGE: Milli = Milli::from_units(1);
/// Damage per second added by each point of the resolving aptitude: 0.1 (GAME_RULES § 6.2).
const DAMAGE_PER_APTITUDE_POINT: Milli = Milli::from_millis(100);

/// Damage per second added by each point of `min + max` of the weapon: half of it, the mean
/// damage of the weapon (GAME_RULES § 10.3).
const DAMAGE_PER_WEAPON_POINT: Milli = Milli::from_millis(500);

/// Runs one second of fight in every room with an incident, then removes the dead.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    if !ctx
        .state
        .time
        .as_millis()
        .is_multiple_of(COMBAT_PERIOD.as_millis())
    {
        return;
    }
    let rooms: Vec<RoomId> = ctx.state.incidents.keys().copied().collect();
    for room in rooms {
        fight(ctx, room);
    }
    robots::fight(ctx);
    health::remove_dead(ctx);
}

/// One second of fight in `room`.
fn fight(ctx: &mut TickContext<'_>, room: RoomId) {
    let registry = ctx.registry;
    let Some(def) = ctx
        .state
        .incident(room)
        .and_then(|incident| registry.incident(incident.def()))
    else {
        return;
    };
    if ctx.state.incident(room).is_some_and(Incident::is_at_door) {
        raids::hit_door(ctx, room, def.damage_per_second);
        return;
    }
    let dealt = damage_dealt(ctx.state, registry, room, &def.resolve_aptitude);
    let Some(incident) = ctx.state.incidents.get_mut(&room) else {
        return;
    };
    incident.health -= dealt;
    if incident.health <= Milli::ZERO {
        ctx.state.incidents.remove(&room);
        progression::grant_room_xp(ctx.state, registry, ctx.events, room, def.xp_reward);
        let incident = def.id.clone();
        ctx.events
            .push(SimEvent::IncidentResolved { room, incident });
        return;
    }
    let more = modes::of(ctx.state, registry).incident_damage;
    let damage = def.damage_per_second.scale_bp(more);
    let state = &mut *ctx.state;
    let Some(instance) = state.rooms.get(&room) else {
        return;
    };
    for id in instance.residents() {
        if let Some(resident) = state.residents.get_mut(id)
            && !resident.is_protected()
        {
            let resist = pets::value(resident, PetBonus::DamageResist);
            let taken = pets::divided(damage, resist);
            resident.health = (resident.health - taken).max(Milli::ZERO);
        }
    }
    raids::steal(ctx, room, def);
}

/// Damage dealt in one second by the residents of `room` (GAME_RULES § 6.2 and § 10.3):
/// the sum of `1 + aptitude × 0.1 + mean damage of the weapon`, in milli-points without
/// rounding.
fn damage_dealt(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    aptitude: &crate::ids::ContentId,
) -> Milli {
    let Some(instance) = state.room(room) else {
        return Milli::ZERO;
    };
    let bounds = registry.aptitude_bounds();
    instance
        .residents()
        .iter()
        .filter_map(|id| state.resident(*id))
        .filter(|resident| !resident.is_protected())
        .map(|resident| {
            let value = bounds.map_or(0, |bounds| resident.effective_aptitude(aptitude, bounds));
            let damage = BASE_DAMAGE
                + DAMAGE_PER_APTITUDE_POINT * i64::from(value)
                + DAMAGE_PER_WEAPON_POINT * i64::from(resident.gear.damage);
            pets::multiplied(damage, pets::value(resident, PetBonus::Damage))
        })
        .fold(Milli::ZERO, |total, damage| total + damage)
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::model::RoomState;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Milli, Ms};

    /// New game with a generator (room 9) on columns 4 to 6 (nothing on its right, the
    /// elevator on its left: no spreading), residents `residents` in it with a stamina of
    /// `stamina`, then a fire started in it at 0 s.
    fn fire_in_generator(residents: &[u32], stamina: u32) -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        for resident in residents {
            let instance = sim
                .state_mut()
                .residents
                .get_mut(&ResidentId(*resident))
                .unwrap();
            instance.aptitudes.insert(id("test:stamina"), stamina);
            sim.apply(Command::AssignResident {
                resident: ResidentId(*resident),
                room: Some(RoomId(9)),
            })
            .unwrap();
        }
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        sim.drain_events();
        sim
    }

    fn health_of(sim: &Simulation, resident: u32) -> Milli {
        sim.state().resident(ResidentId(resident)).unwrap().health()
    }

    #[test]
    fn residents_strike_and_the_incident_hurts_them_each_second() {
        let mut sim = fire_in_generator(&[3, 4], 3);
        sim.advance(Ms::from_seconds(1));
        // Each resident: 1 + 3 × 0.1 = 1.3 per second, so 2 600 milli-points:
        // 60 000 − 2 600 = 57 400 left. The fire deals 2 to each: 100 − 2 = 98.
        let incident = sim.state().incident(RoomId(9)).unwrap();
        assert_eq!(incident.health(), Milli::from_millis(57_400));
        assert_eq!(health_of(&sim, 3), units(98));
        assert_eq!(health_of(&sim, 4), units(98));
        // Nobody regenerates in a room with an incident: still 98 after 10 more seconds
        // of fight would be 98 − 20 = 78.
        sim.advance(Ms::from_seconds(10));
        assert_eq!(health_of(&sim, 3), units(78));
    }

    #[test]
    fn incident_at_zero_health_is_resolved_with_experience() {
        let mut sim = fire_in_generator(&[3, 4], 3);
        // 60 000 / 2 600 = 23.08: after 23 s, 60 000 − 59 800 = 200 left; resolved at 24 s.
        sim.advance(Ms::from_seconds(23));
        assert_eq!(
            sim.state().incident(RoomId(9)).unwrap().health(),
            Milli::from_millis(200)
        );
        sim.drain_events();
        sim.advance(Ms::from_seconds(1));
        assert!(!sim.state().has_incident(RoomId(9)));
        let events = sim.drain_events();
        assert!(events.contains(&SimEvent::IncidentResolved {
            room: RoomId(9),
            incident: id("test:fire")
        }));
        // The residents strike first: no damage at 24 s. 23 × 2 = 46 lost: 54 left.
        // xp_reward of the fire: 20 each.
        assert_eq!(health_of(&sim, 3), units(54));
        let resident = sim.state().resident(ResidentId(3)).unwrap();
        assert_eq!(resident.xp(), 20);
    }

    #[test]
    fn incident_without_residents_is_neither_hurt_nor_hurting() {
        let mut sim = fire_in_generator(&[], 1);
        sim.advance(Ms::from_seconds(5));
        let incident = sim.state().incident(RoomId(9)).unwrap();
        assert_eq!(incident.health(), units(60));
    }

    #[test]
    fn residents_killed_by_an_incident_leave_the_shelter() {
        let mut sim = fire_in_generator(&[3], 1);
        sim.state_mut()
            .residents
            .get_mut(&ResidentId(3))
            .unwrap()
            .health = units(3);
        // 3 − 2 = 1 at 1 s, then 1 − 2 → 0 at 2 s: dead.
        sim.advance(Ms::from_seconds(1));
        assert_eq!(health_of(&sim, 3), units(1));
        sim.drain_events();
        sim.advance(Ms::from_seconds(1));
        assert!(sim.state().resident(ResidentId(3)).is_none());
        assert!(sim.drain_events().contains(&SimEvent::ResidentDied {
            resident: ResidentId(3)
        }));
        // The fire goes on, alone in the room.
        assert!(sim.state().has_incident(RoomId(9)));
    }

    #[test]
    fn incident_that_blocks_production_pauses_the_cycle() {
        let mut sim = fire_in_generator(&[3, 4], 3);
        // Started with the residents, before the fire: the cycle has not begun (idle).
        sim.advance(Ms::from_seconds(5));
        let state = sim.state().room(RoomId(9)).unwrap().state();
        assert_eq!(state, RoomState::Idle);
        sim.state_mut().incidents.clear();
        sim.advance(Ms::from_millis(100));
        let state = sim.state().room(RoomId(9)).unwrap().state();
        assert!(matches!(state, RoomState::Producing { .. }));
    }
}
