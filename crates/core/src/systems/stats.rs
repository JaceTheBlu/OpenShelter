//! Counters of what the objectives measure (GAME_RULES § 12.4), read from the events: the
//! events of a step at slot 12, those of a command just after it.

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::model::{Room, StatKey, StatKind};
use crate::state::GameState;

/// Counts the `events` into the counters. Nothing is counted for a content without
/// objective.
pub(crate) fn count(state: &mut GameState, registry: &Registry, events: &[SimEvent]) {
    if events.is_empty() || !registry.has_objectives() {
        return;
    }
    let mut counter = Counter {
        stats: &mut state.stats,
        key: String::with_capacity(64),
    };
    // The collections and the rounds outside are summed and counted once: the offline
    // progression has dozens of them per step (docs/PERFORMANCE.md).
    let (mut rounds, mut victories) = (0, 0);
    let mut collected: Vec<(&ContentId, u64)> = Vec::new();
    for (index, event) in events.iter().enumerate() {
        if let SimEvent::ProductionCollected {
            resource, amount, ..
        } = event
        {
            let units = u64::try_from(amount.whole_units()).unwrap_or(0);
            match collected.iter_mut().find(|(id, _)| id.is_same(resource)) {
                Some((_, total)) => *total = total.saturating_add(units),
                None => collected.push((resource, units)),
            }
            continue;
        }
        if let SimEvent::ExplorationRoundPlayed { victory, .. } = event {
            rounds += 1;
            victories += u64::from(*victory);
            continue;
        }
        let later = events.get(index + 1..).unwrap_or_default();
        counter.event(&state.rooms, event, later);
    }
    counter.add(StatKind::ExploreRounds, None, rounds);
    counter.add(StatKind::EnemiesDefeated, None, victories);
    for (resource, units) in collected {
        counter.add(StatKind::Collected, Some(resource.as_str()), units);
    }
}

/// The counters and a buffer for the keys, so that counting an event allocates nothing once
/// its counters exist: the offline progression counts tens of thousands of them.
struct Counter<'a> {
    stats: &'a mut BTreeMap<StatKey, u64>,
    key: String,
}

impl Counter<'_> {
    /// Adds `amount` to the counter of `kind` and, with a `detail`, to the limited one.
    fn add(&mut self, kind: StatKind, detail: Option<&str>, amount: u64) {
        if amount == 0 {
            return;
        }
        self.key.clear();
        self.key.push_str(kind.name());
        self.bump(amount);
        if let Some(detail) = detail {
            self.key.push(':');
            self.key.push_str(detail);
            self.bump(amount);
        }
    }

    fn bump(&mut self, amount: u64) {
        if let Some(value) = self.stats.get_mut(self.key.as_str()) {
            *value = value.saturating_add(amount);
        } else {
            self.stats.insert(StatKey::from_text(&self.key), amount);
        }
    }

    fn one(&mut self, kind: StatKind, detail: Option<&ContentId>) {
        self.add(kind, detail.map(ContentId::as_str), 1);
    }

    fn event(&mut self, rooms: &BTreeMap<RoomId, Room>, event: &SimEvent, later: &[SimEvent]) {
        match event {
            SimEvent::RoomBuilt { room } => {
                let def = room_def(rooms, *room, later);
                self.one(StatKind::RoomsBuilt, def);
            }
            SimEvent::RoomUpgraded { room, .. } => {
                let def = room_def(rooms, *room, later);
                self.one(StatKind::RoomsUpgraded, def);
            }
            SimEvent::IncidentResolved { incident, .. } => {
                self.one(StatKind::IncidentsResolved, Some(incident));
            }
            SimEvent::RushSucceeded { .. } => self.one(StatKind::RushesSucceeded, None),
            SimEvent::ResidentLeveledUp { .. } => self.one(StatKind::LevelUps, None),
            SimEvent::ResidentArrived { source, .. } => {
                self.add(StatKind::Arrivals, Some(source.name()), 1);
            }
            SimEvent::AptitudeTrained { aptitude, .. } => {
                self.one(StatKind::AptitudePoints, Some(aptitude));
            }
            SimEvent::MedkitUsed { .. } => self.one(StatKind::MedkitsUsed, None),
            SimEvent::ResidentRevived { .. } => self.one(StatKind::Revives, None),
            SimEvent::CraftCollected { .. } => self.one(StatKind::ItemsCrafted, None),
            SimEvent::ItemScrapped { .. } => self.one(StatKind::ItemsScrapped, None),
            &SimEvent::CombatEnded {
                victory: true,
                enemies,
                ..
            } => self.add(StatKind::EnemiesDefeated, None, enemies.into()),
            SimEvent::QuestCompleted { quest, .. } => {
                self.one(StatKind::QuestsCompleted, Some(quest));
            }
            SimEvent::CrateOpened { .. } => self.one(StatKind::CratesOpened, None),
            SimEvent::VisitorCaught { .. } => self.one(StatKind::VisitorsCaught, None),
            _ => {}
        }
    }
}

/// The type of `room`, or of the room it merged into (`later` events).
fn room_def<'a>(
    rooms: &'a BTreeMap<RoomId, Room>,
    room: RoomId,
    later: &[SimEvent],
) -> Option<&'a ContentId> {
    let mut id = room;
    for event in later {
        match event {
            SimEvent::RoomMerged { room, absorbed } if *absorbed == id => id = *room,
            _ => {}
        }
    }
    rooms.get(&id).map(Room::def)
}
