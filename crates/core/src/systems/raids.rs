//! Raids (GAME_RULES § 6.1 and § 6.3): raiders appear at the entrance, break its door, then
//! go from room to room, fighting the residents and stealing currency.
//!
//! Not a system of its own: the check and the moves run with the `incidents` system, the
//! door and the theft with the `combat` system.

use crate::data::Registry;
use crate::data::defs::{IncidentDef, IncidentKind};
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::{IncidentOrigin, Raid};
use crate::state::GameState;
use crate::systems::TickContext;
use crate::systems::incidents;
use crate::systems::modes;
use crate::units::Milli;

/// Raid check (GAME_RULES § 6.1): at each multiple of `raid_check_interval` after the grace
/// delay, if no raid is in progress, the population is at least `raid_min_population` and
/// the entrance has no incident, a draw of `raid_chance` starts a raid at the entrance; its
/// type is drawn among the incidents of kind `invader` allowed by the population.
pub(crate) fn check(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let rules = registry.rules();
    let now = ctx.state.time;
    let interval = rules.raid_check_interval.as_millis();
    if now <= rules.incident_grace || !now.as_millis().is_multiple_of(interval) {
        return;
    }
    let population = ctx.state.population();
    let raid_active = ctx
        .state
        .incidents
        .values()
        .any(|incident| incident.origin == IncidentOrigin::Raid);
    let Some(entrance) = entrance(ctx.state, registry) else {
        return;
    };
    if raid_active || population < rules.raid_min_population || ctx.state.has_incident(entrance) {
        return;
    }
    let multiplier = modes::of(ctx.state, ctx.registry).raid_chance;
    if !ctx
        .rng
        .roll_bp(modes::chance(rules.raid_chance, multiplier))
    {
        return;
    }
    let invaders: Vec<&IncidentDef> = registry
        .incidents()
        .filter(|def| def.kind == IncidentKind::Invader && def.min_population <= population)
        .collect();
    let Some(def) = ctx.rng.pick(&invaders) else {
        return;
    };
    let def = def.id.clone();
    incidents::start(ctx, entrance, &def, IncidentOrigin::Raid);
}

/// Health of the door at the start of a raid (GAME_RULES § 6.3 and § 12.7): the value of
/// the level of the entrance if its type has a `door`, else `rules.door_health`.
pub(crate) fn door_health(state: &GameState, registry: &Registry) -> Milli {
    let upgraded = entrance(state, registry)
        .and_then(|id| state.room(id))
        .and_then(|room| {
            let door = registry.room(room.def())?.door.as_ref()?;
            door.get(room.level()).copied()
        });
    upgraded.unwrap_or(registry.rules().door_health)
}

/// Progress of new raiders in `room`: they attack the door ([`door_health`]) if `room` is the
/// entrance, else they are already inside.
pub(crate) fn new_raid(state: &GameState, registry: &Registry, room: RoomId) -> Raid {
    let door = if entrance(state, registry) == Some(room) {
        door_health(state, registry)
    } else {
        Milli::ZERO
    };
    Raid {
        door,
        visited: [room].into(),
    }
}

/// The entrance room.
pub(crate) fn entrance(state: &GameState, registry: &Registry) -> Option<RoomId> {
    let def = &registry.entrance()?.id;
    state
        .rooms()
        .find(|room| room.def() == def)
        .map(crate::model::Room::id)
}

/// One second of raiders at the door of `room`: the door loses `damage`; at 0, it is
/// destroyed (`DoorDestroyed`) and the raiders are inside, from now on.
pub(crate) fn hit_door(ctx: &mut TickContext<'_>, room: RoomId, damage: Milli) {
    let now = ctx.state.time;
    let Some(incident) = ctx.state.incidents.get_mut(&room) else {
        return;
    };
    let Some(raid) = incident.raid.as_mut() else {
        return;
    };
    raid.door = (raid.door - damage).max(Milli::ZERO);
    if raid.is_inside() {
        incident.started = now;
        ctx.events.push(SimEvent::DoorDestroyed { room });
    }
}

/// One combat period (one second, `COMBAT_PERIOD`) of raiders inside `room`: in a production room, they take `steal_per_second`
/// of their resource, at most the stock (`CurrencyStolen` for the currency, else
/// `ResourceStolen`).
pub(crate) fn steal(ctx: &mut TickContext<'_>, room: RoomId, def: &IncidentDef) {
    let registry = ctx.registry;
    let is_production = ctx
        .state
        .room(room)
        .and_then(|instance| registry.room(instance.def()))
        .is_some_and(|def| def.production.is_some());
    let is_raid = ctx.state.incident(room).is_some_and(|i| i.raid.is_some());
    if !is_production || !is_raid {
        return;
    }
    // COMBAT_PERIOD is one second: the theft of one period is `steal_per_second`.
    let currency = &registry.rules().currency;
    let resource = def.steal_resource.as_ref().unwrap_or(currency);
    let amount = def
        .steal_per_second
        .min(ctx.state.stock(resource))
        .max(Milli::ZERO);
    if amount == Milli::ZERO {
        return;
    }
    ctx.state.take(resource, amount);
    ctx.events.push(if resource == currency {
        SimEvent::CurrencyStolen { room, amount }
    } else {
        let resource = resource.clone();
        SimEvent::ResourceStolen {
            room,
            resource,
            amount,
        }
    });
}

/// Moves the raiders inside that have spent `move_after_seconds` in a room left without
/// residents to the next room (`RaidersMoved`): the nearest to the entrance, in cells walked,
/// among the rooms they have not been in and that have no incident (ties: the lowest
/// identifier). With no such room, they stay.
pub(crate) fn advance(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let now = ctx.state.time;
    let due: Vec<RoomId> = ctx
        .state
        .incidents()
        .filter(|(room, incident)| {
            let inside = incident.raid().is_some_and(Raid::is_inside);
            let delay = registry.incident(incident.def()).and_then(|d| d.move_after);
            let elapsed = now.checked_sub(incident.started()).unwrap_or_default();
            let empty = ctx
                .state
                .room(*room)
                .is_some_and(|r| r.residents().is_empty());
            inside && empty && delay.is_some_and(|delay| elapsed >= delay)
        })
        .map(|(room, _)| room)
        .collect();
    for from in due {
        let Some(next) = next_room(ctx.state, registry, from) else {
            continue;
        };
        let Some(mut incident) = ctx.state.incidents.remove(&from) else {
            continue;
        };
        incident.started = now;
        if let Some(raid) = incident.raid.as_mut() {
            raid.visited.insert(next);
        }
        let def = incident.def.clone();
        ctx.state.incidents.insert(next, incident);
        ctx.events.push(SimEvent::RaidersMoved {
            room: next,
            from,
            incident: def,
        });
    }
}

/// Next room of the raiders of `from` (see [`advance`]).
fn next_room(state: &GameState, registry: &Registry, from: RoomId) -> Option<RoomId> {
    let raid = state.incident(from)?.raid()?;
    let entrance = state.room(entrance(state, registry)?)?;
    let distances = state.grid().distances_from(entrance.cells());
    state
        .rooms()
        .filter(|room| !raid.visited().contains(&room.id()) && !state.has_incident(room.id()))
        .filter_map(|room| {
            let distance = room.cells().filter_map(|c| distances.get(&c)).min()?;
            Some((*distance, room.id()))
        })
        .min()
        .map(|(_, room)| room)
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::model::IncidentOrigin;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Milli, Ms};

    /// New game with a generator (room 9) on columns 4 to 6 and a kitchen (room 10) on
    /// columns 7 to 9 of floor 0, both empty; residents `defenders` in the entrance with a
    /// dexterity of 10; raiders started at the entrance at 0 s.
    fn raid(defenders: &[u32]) -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        for (def, column) in [("test:generator", 4), ("test:kitchen", 7)] {
            sim.apply(Command::BuildRoom {
                def: id(def),
                floor: 0,
                column,
            })
            .unwrap();
        }
        sim.apply(Command::TestStartIncident {
            room: RoomId(1),
            incident: id("test:raiders"),
        })
        .unwrap();
        for resident in defenders {
            let instance = sim
                .state_mut()
                .residents
                .get_mut(&ResidentId(*resident))
                .unwrap();
            instance.aptitudes.insert(id("test:dexterity"), 10);
            // Above the capacity of the entrance (2): allowed during the raid.
            sim.apply(Command::AssignResident {
                resident: ResidentId(*resident),
                room: Some(RoomId(1)),
            })
            .unwrap();
        }
        sim.drain_events();
        sim
    }

    fn cells(sim: &Simulation) -> Milli {
        sim.state().stock(&id("test:cells"))
    }

    fn health_of(sim: &Simulation, resident: u32) -> Milli {
        sim.state().resident(ResidentId(resident)).unwrap().health()
    }

    #[test]
    fn raiders_break_the_door_before_fighting() {
        let mut sim = raid(&[3, 4]);
        let incident = sim.state().incident(RoomId(1)).unwrap();
        assert_eq!(incident.origin(), IncidentOrigin::Raid);
        assert!(incident.is_at_door());
        // Door 300, 3 damage per second: 300 − 99 × 3 = 3 left after 99 s, nobody hurt.
        sim.advance(Ms::from_seconds(99));
        let raid = sim.state().incident(RoomId(1)).unwrap().raid().unwrap();
        assert_eq!(raid.door(), units(3));
        assert_eq!(health_of(&sim, 3), units(100));
        assert_eq!(
            sim.state().incident(RoomId(1)).unwrap().health(),
            units(150)
        );
        sim.drain_events();
        sim.advance(Ms::from_seconds(1));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::DoorDestroyed { room: RoomId(1) }]
        );
        let incident = sim.state().incident(RoomId(1)).unwrap();
        assert!(!incident.is_at_door());
        assert_eq!(incident.started(), Ms::from_seconds(100));
    }

    #[test]
    fn raid_is_repelled_by_the_residents_of_the_entrance() {
        let mut sim = raid(&[3, 4, 5, 6]);
        // Door down at 100 s. Then 4 × (1 + 10 × 0.1) = 8 per second against 150:
        // 150 − 18 × 8 = 6 left at 118 s, resolved at 119 s.
        sim.advance(Ms::from_seconds(118));
        assert_eq!(sim.state().incident(RoomId(1)).unwrap().health(), units(6));
        sim.drain_events();
        sim.advance(Ms::from_seconds(1));
        assert!(sim.drain_events().contains(&SimEvent::IncidentResolved {
            room: RoomId(1),
            incident: id("test:raiders")
        }));
        assert!(!sim.state().has_incident(RoomId(1)));
        // 18 fights of 3 damage: 100 − 54 = 46; xp_reward 30. Nothing stolen in the
        // entrance (no production): 1 000 − 100 − 100 = 800 cells (each type's first room costs 100).
        assert_eq!(health_of(&sim, 3), units(46));
        assert_eq!(sim.state().resident(ResidentId(6)).unwrap().xp(), 30);
        assert_eq!(cells(&sim), units(800));
    }

    #[test]
    fn raiders_of_a_resource_take_it_and_leave_the_currency() {
        let mut sim = raid(&[]);
        std::sync::Arc::make_mut(sim.registry_mut())
            .incident_mut(&id("test:raiders"))
            .steal_resource = Some(id("test:food"));
        // In the generator from 115 s (see below).
        sim.advance(Ms::from_seconds(120));
        let events = sim.drain_events();
        assert!(events.contains(&SimEvent::ResourceStolen {
            room: RoomId(9),
            resource: id("test:food"),
            amount: units(2)
        }));
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, SimEvent::CurrencyStolen { .. }))
        );
        assert_eq!(cells(&sim), units(800));
    }

    #[test]
    fn unopposed_raiders_go_from_room_to_room_and_steal() {
        let mut sim = raid(&[]);
        // 1 000 − 100 (generator) − 100 (kitchen) = 800.
        assert_eq!(cells(&sim), units(800));
        // Door down at 100 s; the empty entrance is left 15 s later, for the nearest room:
        // the generator (2 cells away through the elevator) before the kitchen (5).
        sim.advance(Ms::from_seconds(115));
        let events = sim.drain_events();
        assert!(events.contains(&SimEvent::RaidersMoved {
            room: RoomId(9),
            from: RoomId(1),
            incident: id("test:raiders")
        }));
        assert!(!sim.state().has_incident(RoomId(1)));
        // 2 cells stolen each second in the production room, from the second they enter
        // (moves come before the fight in a step): 115 s to 125 s, 800 − 11 × 2 = 778.
        sim.advance(Ms::from_seconds(10));
        assert_eq!(cells(&sim), units(778));
        assert!(sim.drain_events().contains(&SimEvent::CurrencyStolen {
            room: RoomId(9),
            amount: units(2)
        }));
        // 15 s in the generator: on to the kitchen at 130 s. Stolen: 115 s to 129 s in the
        // generator, 130 s in the kitchen: 800 − 16 × 2 = 768.
        sim.advance(Ms::from_seconds(5));
        assert!(sim.state().has_incident(RoomId(10)));
        assert_eq!(cells(&sim), units(768));
        // Every room visited: they stay in the kitchen and keep stealing.
        sim.advance(Ms::from_seconds(60));
        assert!(sim.state().has_incident(RoomId(10)));
        assert_eq!(cells(&sim), units(768 - 60 * 2));
        let raid = sim.state().incident(RoomId(10)).unwrap().raid().unwrap();
        assert_eq!(raid.visited().len(), 3);
    }

    #[test]
    fn raiders_defeat_weak_residents_and_take_no_more_than_the_stock() {
        let mut sim = raid(&[]);
        sim.advance(Ms::from_seconds(115)); // in the generator
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        sim.state_mut()
            .residents
            .get_mut(&ResidentId(3))
            .unwrap()
            .health = units(5);
        sim.state_mut()
            .stocks
            .insert(id("test:cells"), Milli::from_millis(500));
        // 5 − 3 = 2 at 116 s, 0 at 117 s: dead. Stolen: the 0.5 left, then nothing.
        sim.advance(Ms::from_seconds(2));
        assert!(sim.state().resident(ResidentId(3)).is_none());
        assert_eq!(cells(&sim), Milli::ZERO);
        // The resident kept them 2 s: they leave 15 s after entering, at 130 s.
        sim.advance(Ms::from_seconds(13));
        assert!(sim.state().has_incident(RoomId(10)));
    }

    /// Adds copies of resident 3 until the population is `population`.
    fn grow(sim: &mut Simulation, population: u32) {
        let model = sim.state().resident(ResidentId(3)).unwrap().clone();
        while sim.state().population() < population {
            let mut resident = model.clone();
            resident.id = ResidentId(sim.state_mut().next_id());
            sim.state_mut().add_resident(resident);
        }
    }

    /// Runs `hours`, feeding the shelter, and returns the times of the raids started.
    fn raid_starts(sim: &mut Simulation, hours: u64) -> Vec<Ms> {
        let mut starts = Vec::new();
        for _ in 0..hours * 60 {
            for resource in ["test:food", "test:water"] {
                sim.state_mut().stocks.insert(id(resource), units(100));
            }
            sim.advance(Ms::from_seconds(60));
            for event in sim.drain_events() {
                if let SimEvent::IncidentStarted { room, incident } = event
                    && incident == id("test:raiders")
                {
                    assert_eq!(room, RoomId(1));
                    starts.push(sim.state().time());
                }
            }
        }
        starts
    }

    #[test]
    fn raids_need_the_population() {
        let mut sim = fixture_sim("test_minimal");
        // raid_min_population 12; the shelter has 6.
        assert_eq!(raid_starts(&mut sim, 10), []);
    }

    #[test]
    fn raids_start_at_the_entrance_at_check_times_one_at_a_time() {
        let mut sim = fixture_sim("test_minimal");
        grow(&mut sim, 12);
        let starts = raid_starts(&mut sim, 20);
        assert_ne!(starts, []);
        for time in &starts {
            // Checks every 1 800 s.
            assert_eq!(time.as_millis() % 1_800_000, 0);
        }
        // Unopposed raiders never leave (nobody fights them): only one raid ever starts.
        assert_eq!(starts.len(), 1);
        let raids = sim
            .state()
            .incidents()
            .filter(|(_, incident)| incident.origin() == IncidentOrigin::Raid)
            .count();
        assert_eq!(raids, 1);
    }
}
