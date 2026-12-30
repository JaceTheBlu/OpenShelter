//! Test-only command: starts an incident in a room, to drive the tests of the incidents.

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::{ContentId, RoomId};
use crate::model::IncidentOrigin;
use crate::state::GameState;
use crate::systems::{TickContext, incidents};

/// Checks, in this order: the room exists, the incident type exists, the room has no
/// incident.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    incident: &ContentId,
) -> Result<(), CommandError> {
    if state.room(room).is_none() {
        return Err(CommandError::UnknownRoom { room });
    }
    if registry.incident(incident).is_none() {
        let incident = incident.clone();
        return Err(CommandError::UnknownIncident { incident });
    }
    if state.has_incident(room) {
        return Err(CommandError::IncidentInProgress { room });
    }
    Ok(())
}

/// Starts the incident, as a failed rush would (`IncidentStarted`).
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId, incident: &ContentId) {
    incidents::start(ctx, room, incident, IncidentOrigin::Rush);
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::RoomId;
    use crate::test_support::{fixture_sim, id};

    fn start(room: u32, incident: &str) -> Command {
        Command::TestStartIncident {
            room: RoomId(room),
            incident: id(incident),
        }
    }

    #[test]
    fn incident_starts_in_the_room() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(start(1, "test:rats")).unwrap();
        assert_eq!(
            sim.drain_events(),
            [SimEvent::IncidentStarted {
                room: RoomId(1),
                incident: id("test:rats")
            }]
        );
        // Rats: health 80 × 1 module.
        let incident = sim.state().incident(RoomId(1)).unwrap();
        assert_eq!(incident.health(), crate::test_support::units(80));
    }

    #[test]
    fn unknown_room_or_incident_and_second_incident_are_refused() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(start(99, "test:fire")).unwrap_err();
        assert_eq!(error, CommandError::UnknownRoom { room: RoomId(99) });
        let error = sim.apply(start(1, "test:flood")).unwrap_err();
        assert_eq!(
            error,
            CommandError::UnknownIncident {
                incident: id("test:flood")
            }
        );
        assert_eq!(error.code(), "unknown_incident");
        sim.apply(start(1, "test:fire")).unwrap();
        let error = sim.apply(start(1, "test:fire")).unwrap_err();
        assert_eq!(error, CommandError::IncidentInProgress { room: RoomId(1) });
        assert_eq!(error.code(), "incident_in_progress");
    }
}
