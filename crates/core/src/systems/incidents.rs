//! Incidents of the rooms: the random check and the spreading (GAME_RULES § 6.1 and § 6.2).
//!
//! The fight against an incident is the `combat` system. An incident also starts when a
//! rush fails (`commands/rush.rs`, through [`start`]). Raids: `systems/raids.rs`.

use crate::data::Registry;
use crate::data::defs::{IncidentDef, IncidentKind, WeightedIncident};
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::model::{Incident, IncidentOrigin, Occupant};
use crate::state::GameState;
use crate::systems::modes;
use crate::systems::{TickContext, infestation, raids};
use crate::units::Milli;

/// Runs the random and raid checks when they are due, then spreads the incidents whose
/// delay is over and moves the raiders.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    random_check(ctx);
    infestation::check(ctx);
    raids::check(ctx);
    spread(ctx);
    raids::advance(ctx);
}

/// Starts an incident of type `def` in `room` and reports it (`IncidentStarted`). Does
/// nothing if the room is unknown, already has an incident, or `def` is unknown.
pub(crate) fn start(
    ctx: &mut TickContext<'_>,
    room: RoomId,
    def: &ContentId,
    origin: IncidentOrigin,
) {
    if insert(ctx.state, ctx.registry, room, def, origin) {
        let incident = def.clone();
        ctx.events
            .push(SimEvent::IncidentStarted { room, incident });
    }
}

/// Puts a new incident in `room`: health `health × modules` (GAME_RULES § 6.2), started
/// now. Raiders (kind `invader`) always have the origin `raid` and attack the door first
/// if `room` is the entrance (GAME_RULES § 6.3). Returns false (and changes nothing) if the room is unknown, already has an
/// incident, or `def` is unknown.
fn insert(
    state: &mut GameState,
    registry: &Registry,
    room: RoomId,
    def: &ContentId,
    origin: IncidentOrigin,
) -> bool {
    let (Some(instance), Some(incident)) = (state.room(room), registry.incident(def)) else {
        return false;
    };
    if state.has_incident(room) {
        return false;
    }
    let health = start_health(incident, instance.modules());
    let (origin, raid) = match incident.kind {
        IncidentKind::Room => (origin, None),
        IncidentKind::Invader => (
            IncidentOrigin::Raid,
            Some(raids::new_raid(state, registry, room)),
        ),
    };
    let incident = Incident {
        def: def.clone(),
        origin,
        health,
        started: state.time,
        spread: false,
        raid,
    };
    state.incidents.insert(room, incident);
    true
}

/// Health of a new incident of type `def` in a room of `modules` modules (GAME_RULES § 6.2):
/// `health × modules`.
pub(crate) fn start_health(def: &IncidentDef, modules: u8) -> Milli {
    def.health * i64::from(modules)
}

/// Random check (GAME_RULES § 6.1): at each multiple of `incident_check_interval` after the
/// grace delay, if no incident of random origin is active, a draw of `incident_chance`
/// starts an incident in an occupied room drawn at random, of a type drawn in its
/// `random_incidents` table filtered by `min_population`.
fn random_check(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let rules = registry.rules();
    let now = ctx.state.time;
    let interval = rules.incident_check_interval.as_millis();
    if now <= rules.incident_grace || !now.as_millis().is_multiple_of(interval) {
        return;
    }
    let random_active = ctx
        .state
        .incidents
        .values()
        .any(|incident| incident.origin == IncidentOrigin::Random);
    let multiplier = modes::of(ctx.state, registry).incident_chance;
    let chance = modes::chance(rules.incident_chance, multiplier);
    if random_active || !ctx.rng.roll_bp(chance) {
        return;
    }
    let candidates = candidates(ctx.state, registry);
    let Some((room, table)) = ctx.rng.pick(&candidates) else {
        return;
    };
    let weights: Vec<u32> = table.iter().map(|entry| entry.weight).collect();
    let Some(entry) = ctx.rng.pick_weighted(&weights).and_then(|i| table.get(i)) else {
        return;
    };
    let (room, def) = (*room, entry.incident.clone());
    start(ctx, room, &def, IncidentOrigin::Random);
}

/// Rooms where a random incident can start, by identifier, each with its table: occupied,
/// without incident, with at least one entry of kind `room` allowed by the population.
fn candidates<'r>(
    state: &GameState,
    registry: &'r Registry,
) -> Vec<(RoomId, Vec<&'r WeightedIncident>)> {
    let population = state.population();
    state
        .rooms()
        .filter(|room| !room.residents().is_empty() && !state.has_incident(room.id()))
        .filter_map(|room| {
            let def = registry.room(room.def())?;
            let table: Vec<&WeightedIncident> = def
                .random_incidents
                .iter()
                .filter(|entry| {
                    registry.incident(&entry.incident).is_some_and(|incident| {
                        incident.kind == IncidentKind::Room && incident.min_population <= population
                    })
                })
                .collect();
            (!table.is_empty()).then_some((room.id(), table))
        })
        .collect()
}

/// Spreads every incident whose `spread_after` delay is over and that has not spread yet
/// to the rooms touching its room on the floor that have no incident (GAME_RULES § 6.2).
/// A spread incident keeps the origin of its source and spreads in turn after its delay.
fn spread(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let now = ctx.state.time;
    let due: Vec<RoomId> = ctx
        .state
        .incidents
        .iter()
        .filter(|(_, incident)| {
            let delay = registry
                .incident(&incident.def)
                .and_then(|d| d.spread_after);
            let elapsed = now.checked_sub(incident.started).unwrap_or_default();
            !incident.spread && delay.is_some_and(|delay| elapsed >= delay)
        })
        .map(|(room, _)| *room)
        .collect();
    for from in due {
        let Some(incident) = ctx.state.incidents.get_mut(&from) else {
            continue;
        };
        incident.spread = true;
        let (def, origin) = (incident.def.clone(), incident.origin);
        for occupant in ctx.state.neighbors(from) {
            let Occupant::Room(room) = occupant else {
                continue;
            };
            if insert(ctx.state, registry, room, &def, origin) {
                let incident = def.clone();
                ctx.events.push(SimEvent::IncidentSpread {
                    room,
                    from,
                    incident,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::events::SimEvent;
    use crate::ids::{ResidentId, RoomId};
    use crate::model::{Incident, IncidentOrigin};
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::Ms;

    fn build(sim: &mut Simulation, def: &str, column: u8) {
        sim.apply(Command::BuildRoom {
            def: id(def),
            floor: 0,
            column,
        })
        .unwrap();
    }

    fn assign(sim: &mut Simulation, resident: u32, room: u32) {
        sim.apply(Command::AssignResident {
            resident: ResidentId(resident),
            room: Some(RoomId(room)),
        })
        .unwrap();
    }

    fn started(events: &[SimEvent]) -> Vec<RoomId> {
        events
            .iter()
            .filter_map(|event| match *event {
                SimEvent::IncidentStarted { room, .. } => Some(room),
                _ => None,
            })
            .collect()
    }

    /// Runs `seconds` of game time; returns the game times and rooms of the incidents
    /// started at random, and checks that none starts while an incident of random origin
    /// (spread ones included) is active.
    fn random_starts(sim: &mut Simulation, seconds: u64) -> Vec<(Ms, RoomId)> {
        let mut starts = Vec::new();
        for _ in 0..seconds * 10 {
            let random_active = sim
                .state()
                .incidents()
                .any(|(_, incident)| incident.origin() == IncidentOrigin::Random);
            sim.advance(Ms::from_millis(100));
            let events = sim.drain_events();
            for room in started(&events) {
                assert!(!random_active, "second random incident at {room:?}");
                starts.push((sim.state().time(), room));
            }
        }
        starts
    }

    #[test]
    fn random_incidents_start_in_occupied_rooms_at_check_times_after_the_grace() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // room 9
        build(&mut sim, "test:kitchen", 7); // room 10, no random table
        for resident in 3..=8 {
            let instance = sim
                .state_mut()
                .residents
                .get_mut(&ResidentId(resident))
                .unwrap();
            instance.aptitudes.insert(id("test:stamina"), 10);
            instance.aptitudes.insert(id("test:vigor"), 10);
        }
        assign(&mut sim, 3, 9);
        assign(&mut sim, 4, 9);
        assign(&mut sim, 5, 10);
        let starts = random_starts(&mut sim, 6 * 3_600);
        assert_ne!(starts, []);
        for (time, room) in starts {
            // Checks every 600 s, none during the first 600 s (the grace).
            assert!(time > Ms::from_seconds(600), "{time:?}");
            assert_eq!(time.as_millis() % 600_000, 0);
            // Only the generator has a random table.
            assert_eq!(room, RoomId(9));
        }
    }

    #[test]
    fn no_random_incident_while_one_of_random_origin_is_active() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // room 9
        sim.apply(Command::BuildElevator {
            floor: 0,
            column: 7,
        })
        .unwrap(); // elevator 10
        build(&mut sim, "test:generator", 8); // room 11, not adjacent to room 9
        assign(&mut sim, 3, 11);
        assign(&mut sim, 4, 11);
        // A random fire nobody fights in room 9 (empty; nothing to spread to).
        let fire = Incident {
            def: id("test:fire"),
            origin: IncidentOrigin::Random,
            health: units(60),
            started: Ms::ZERO,
            spread: false,
            raid: None,
        };
        sim.state_mut().incidents.insert(RoomId(9), fire.clone());
        assert_eq!(random_starts(&mut sim, 3 * 3_600), []);
        // The same fire started by a rush does not block the random incidents.
        let fire = Incident {
            origin: IncidentOrigin::Rush,
            ..fire
        };
        sim.state_mut().incidents.insert(RoomId(9), fire);
        let starts = random_starts(&mut sim, 6 * 3_600);
        assert!(starts.iter().all(|(_, room)| *room == RoomId(11)));
        assert_ne!(starts, []);
    }

    #[test]
    fn unresolved_incident_spreads_once_to_the_adjacent_rooms_after_its_delay() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // room 9
        build(&mut sim, "test:kitchen", 7); // room 10, on its right
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        sim.drain_events();
        // spread_after 20 s: not at 19.9 s, at 20 s.
        sim.advance(Ms::from_millis(19_900));
        assert!(!sim.state().has_incident(RoomId(10)));
        sim.advance(Ms::from_millis(100));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::IncidentSpread {
                room: RoomId(10),
                from: RoomId(9),
                incident: id("test:fire")
            }]
        );
        let spread = sim.state().incident(RoomId(10)).unwrap();
        assert_eq!(spread.health(), units(60));
        assert_eq!(spread.started(), Ms::from_seconds(20));
        assert_eq!(spread.origin(), IncidentOrigin::Rush);
        assert!(sim.state().incident(RoomId(9)).unwrap().has_spread());
        // The kitchen's fire spreads 20 s later: back to the generator (on fire), and to
        // nothing on its right; the entrance, behind the elevator, is not adjacent.
        sim.advance(Ms::from_seconds(30));
        assert_eq!(sim.drain_events(), []);
        assert!(!sim.state().has_incident(RoomId(1)));
    }

    #[test]
    fn spread_incident_takes_the_modules_of_its_new_room() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // room 9
        build(&mut sim, "test:kitchen", 7); // room 10
        build(&mut sim, "test:kitchen", 10); // merged into room 10: 2 modules
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:rats"),
        })
        .unwrap();
        // Rats spread after 25 s; 80 × 2 modules = 160.
        sim.advance(Ms::from_seconds(25));
        assert_eq!(
            sim.state().incident(RoomId(10)).unwrap().health(),
            units(160)
        );
    }

    #[test]
    fn rooms_with_an_incident_do_not_merge() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4); // room 9
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        build(&mut sim, "test:generator", 7); // room 10, not merged
        assert_eq!(sim.state().room(RoomId(9)).unwrap().modules(), 1);
        assert_eq!(sim.state().room(RoomId(10)).unwrap().modules(), 1);
    }
}
