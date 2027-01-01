//! What will happen if nothing changes (GAME_RULES § 12.9): the host schedules the system
//! notifications from it. Nothing here changes the game.

use crate::data::Registry;
use crate::ids::{ResidentId, RobotId, RoomId, TeamId};
use crate::model::{ExpeditionPhase, QuestPhase, RobotPhase, RobotPlace, RoomState, Stage};
use crate::state::GameState;
use crate::systems::{crafting, exploration, production};
use crate::units::Ms;

/// Kind of a forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ForecastKind {
    /// The cycle of a production room ends.
    ProductionReady,
    /// The craft of a workshop ends.
    CraftReady,
    /// An explorer comes home.
    ExplorerReturned,
    /// A quest team ends its way, to the location or home.
    QuestArrived,
    /// A child is born.
    Birth,
    /// A child grows up.
    ChildGrown,
    /// A new objective can be asked.
    ObjectiveRerollReady,
    /// A robot comes home.
    RobotReturned,
}

impl ForecastKind {
    /// Stable `snake_case` name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ProductionReady => "production_ready",
            Self::CraftReady => "craft_ready",
            Self::ExplorerReturned => "explorer_returned",
            Self::QuestArrived => "quest_arrived",
            Self::Birth => "birth",
            Self::ChildGrown => "child_grown",
            Self::ObjectiveRerollReady => "objective_reroll_ready",
            Self::RobotReturned => "robot_returned",
        }
    }
}

/// What a forecast is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ForecastSubject {
    /// Production room or workshop.
    Room(RoomId),
    /// Explorer, mother or child.
    Resident(ResidentId),
    /// Quest team.
    Team(TeamId),
    /// Robot.
    Robot(RobotId),
}

/// One thing that will happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Forecast {
    /// Game time from now.
    pub delay: Ms,
    /// What happens.
    pub kind: ForecastKind,
    /// About whom; `None` for the objectives.
    pub subject: Option<ForecastSubject>,
}

fn forecast(delay: Ms, kind: ForecastKind, subject: ForecastSubject) -> Forecast {
    Forecast {
        delay,
        kind,
        subject: Some(subject),
    }
}

/// Every forecast, by delay, then kind and subject.
#[must_use]
pub fn notification_forecast(state: &GameState, registry: &Registry) -> Vec<Forecast> {
    let mut list = Vec::new();
    rooms(state, registry, &mut list);
    trips(state, registry, &mut list);
    family(state, &mut list);
    let ready_at = state.objective_reroll_ready_at;
    if registry.rules().objectives.is_some() && ready_at > state.time {
        list.push(Forecast {
            delay: until(state, ready_at),
            kind: ForecastKind::ObjectiveRerollReady,
            subject: None,
        });
    }
    list.sort_unstable();
    list
}

/// Game time left before `time`; 0 once passed.
fn until(state: &GameState, time: Ms) -> Ms {
    time.checked_sub(state.time).unwrap_or(Ms::ZERO)
}

/// The cycles and crafts that advance now, with their present crew.
fn rooms(state: &GameState, registry: &Registry, list: &mut Vec<Forecast>) {
    for room in state.rooms() {
        let subject = ForecastSubject::Room(room.id());
        let produces = registry
            .room(room.def())
            .is_some_and(|def| def.production.is_some());
        if produces
            && let RoomState::Producing { elapsed, cycle } = room.state()
            && production::pause(state, registry, room).is_none()
            && let Some(now) = production::current_cycle(state, registry, room)
        {
            let done = production::rescale(elapsed, cycle, now);
            let delay = now.checked_sub(done).unwrap_or(Ms::ZERO);
            list.push(forecast(delay, ForecastKind::ProductionReady, subject));
        }
        if let Some(craft) = state.craft(room.id())
            && let Some(now) = crafting::running_duration(state, registry, room.id())
        {
            let done = production::rescale(craft.elapsed(), craft.cycle(), now);
            let delay = now.checked_sub(done).unwrap_or(Ms::ZERO);
            list.push(forecast(delay, ForecastKind::CraftReady, subject));
        }
    }
}

/// The ways of the explorers, quest teams and robots.
fn trips(state: &GameState, registry: &Registry, list: &mut Vec<Forecast>) {
    for expedition in state.expeditions.values() {
        if let ExpeditionPhase::Returning { arrives_at } = expedition.phase() {
            let subject = ForecastSubject::Resident(expedition.resident());
            let kind = ForecastKind::ExplorerReturned;
            list.push(forecast(until(state, arrives_at), kind, subject));
        }
    }
    for team in state.quest_teams.values() {
        if let QuestPhase::Outbound { arrives_at } | QuestPhase::Returning { arrives_at, .. } =
            team.phase
        {
            let subject = ForecastSubject::Team(team.id());
            let kind = ForecastKind::QuestArrived;
            list.push(forecast(until(state, arrives_at), kind, subject));
        }
    }
    for robot in state.robots() {
        let RobotPlace::Exploring { started, phase, .. } = robot.place else {
            continue;
        };
        let arrives_at = match phase {
            RobotPhase::Returning { arrives_at } => Some(arrives_at),
            // A robot left alone turns back after its longest time out.
            RobotPhase::Outbound => registry
                .robot(&robot.def)
                .and_then(|def| def.explore)
                .zip(registry.rules().outside.as_ref())
                .map(|(explore, rules)| {
                    let back = exploration::return_duration(explore.max_time, rules.return_ratio);
                    started + explore.max_time + back
                }),
        };
        if let Some(arrives_at) = arrives_at {
            let subject = ForecastSubject::Robot(robot.id());
            let kind = ForecastKind::RobotReturned;
            list.push(forecast(until(state, arrives_at), kind, subject));
        }
    }
}

/// Births, if there is a place, and children growing up.
fn family(state: &GameState, list: &mut Vec<Forecast>) {
    let place = state.population() < state.population_capacity();
    for resident in state.residents() {
        let subject = ForecastSubject::Resident(resident.id());
        if let Some(pregnancy) = resident.pregnancy()
            && place
        {
            let delay = until(state, pregnancy.due);
            list.push(forecast(delay, ForecastKind::Birth, subject));
        }
        if let Stage::Child { grows_at } = resident.stage {
            let delay = until(state, grows_at);
            list.push(forecast(delay, ForecastKind::ChildGrown, subject));
        }
    }
}

#[cfg(test)]
#[path = "notifications_tests.rs"]
mod tests;
