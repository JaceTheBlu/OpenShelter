//! Report of the offline progression (GAME_RULES § 8, docs/ARCHITECTURE.md § 3.9).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId, RoomId};
use crate::model::ArrivalSource;
use crate::state::GameState;
use crate::units::{Milli, Ms};

/// What happened during the offline progression, shown by Godot on return.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OfflineReport {
    /// Game time simulated: the time away, capped at `rules.max_offline_hours`.
    pub duration: Ms,
    /// Quantity stored by the collections, by resource (bonus currency included). The part
    /// lost to a full storage is not counted.
    pub produced: BTreeMap<ContentId, Milli>,
    /// Quantity consumed, by resource: stock before + produced − stock after. Only the
    /// resources with a non-zero consumption are listed.
    pub consumed: BTreeMap<ContentId, Milli>,
    /// Residents who died, in the order of their identifiers.
    pub deaths: Vec<OfflineDeath>,
    /// Residents who arrived, by source.
    pub arrivals: BTreeMap<ArrivalSource, u32>,
    /// Workshops whose craft is ready on return (GAME_RULES § 10.5).
    pub crafts_ready: Vec<RoomId>,
    /// Explorers who came home, in the order of their arrivals (§ 11.5).
    pub explorers_returned: Vec<ReturnedExplorer>,
    /// Explorers who fell outside, in the order of their falls.
    pub explorers_fallen: Vec<ResidentId>,
    /// Quests over during the absence, in the order of their ends.
    pub quests: Vec<OfflineQuest>,
}

/// A quest over during the offline progression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfflineQuest {
    /// The quest.
    pub quest: ContentId,
    /// How it ended.
    pub result: QuestResult,
}

/// How a quest ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestResult {
    /// Done, rewards received.
    Completed,
    /// Turned back.
    Abandoned,
    /// Every member fell.
    Failed,
}

/// An explorer who came home during the offline progression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReturnedExplorer {
    /// Identifier of the resident.
    pub resident: ResidentId,
    /// Currency brought back.
    pub cells: Milli,
    /// Item types brought back.
    pub items: Vec<ContentId>,
}

/// A resident who died during the offline progression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfflineDeath {
    /// Identifier of the resident.
    pub resident: ResidentId,
    /// First name.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
}

/// Builds the report while the offline steps run.
pub(crate) struct ReportBuilder {
    stocks: BTreeMap<ContentId, Milli>,
    residents: Vec<OfflineDeath>,
    report: OfflineReport,
}

impl ReportBuilder {
    /// Starts a report from the state before the offline progression.
    pub(crate) fn start(state: &GameState, duration: Ms) -> Self {
        Self {
            stocks: state
                .stocks()
                .map(|(id, stock)| (id.clone(), stock))
                .collect(),
            residents: state
                .residents()
                .map(|resident| OfflineDeath {
                    resident: resident.id(),
                    first_name: resident.first_name().to_owned(),
                    last_name: resident.last_name().to_owned(),
                })
                .collect(),
            report: OfflineReport {
                duration,
                ..OfflineReport::default()
            },
        }
    }

    /// Counts the collections and the arrivals among `events`, the events of one step.
    pub(crate) fn record(&mut self, events: &[SimEvent], currency: &ContentId) {
        for event in events {
            if let SimEvent::ExplorerFell { resident } = event {
                self.report.explorers_fallen.push(*resident);
            }
            if let SimEvent::ExplorerReturned { resident } = event {
                // The loot is read at the end: nothing erases the report offline.
                self.report.explorers_returned.push(ReturnedExplorer {
                    resident: *resident,
                    cells: Milli::ZERO,
                    items: Vec::new(),
                });
            }
            let ended = match event {
                SimEvent::QuestCompleted { quest, .. } => Some((quest, QuestResult::Completed)),
                SimEvent::QuestAbandoned { quest, .. } => Some((quest, QuestResult::Abandoned)),
                SimEvent::QuestFailed { quest, .. } => Some((quest, QuestResult::Failed)),
                _ => None,
            };
            if let Some((quest, result)) = ended {
                let quest = quest.clone();
                self.report.quests.push(OfflineQuest { quest, result });
            }
            if let SimEvent::ResidentArrived { source, .. } = event {
                let count = self.report.arrivals.entry(*source).or_default();
                *count = count.saturating_add(1);
            }
            if let SimEvent::ProductionCollected {
                resource,
                amount,
                bonus,
                ..
            } = event
            {
                self.add(resource, *amount);
                self.add(currency, *bonus);
            }
        }
    }

    fn add(&mut self, resource: &ContentId, amount: Milli) {
        if amount == Milli::ZERO {
            return;
        }
        // No copy of the identifier once the resource is in the report (every step).
        if let Some(total) = self.report.produced.get_mut(resource) {
            *total += amount;
        } else {
            self.report.produced.insert(resource.clone(), amount);
        }
    }

    /// Ends the report with the state after the offline progression; `gains` is what
    /// entered the stocks from outside.
    pub(crate) fn finish(
        self,
        state: &GameState,
        gains: &BTreeMap<ContentId, Milli>,
        currency: &ContentId,
    ) -> OfflineReport {
        let mut report = self.report;
        let mut resources: Vec<&ContentId> = self.stocks.keys().collect();
        resources.extend(report.produced.keys());
        resources.extend(gains.keys());
        resources.sort();
        resources.dedup();
        let mut consumed = BTreeMap::new();
        for resource in resources {
            let before = self.stocks.get(resource).copied().unwrap_or(Milli::ZERO);
            let produced = report
                .produced
                .get(resource)
                .copied()
                .unwrap_or(Milli::ZERO);
            let gained = gains.get(resource).copied().unwrap_or(Milli::ZERO);
            let amount = before + produced + gained - state.stock(resource);
            if amount != Milli::ZERO {
                consumed.insert(resource.clone(), amount);
            }
        }
        report.consumed = consumed;
        report.crafts_ready = state
            .crafts()
            .filter_map(|(room, craft)| craft.is_ready().then_some(room))
            .collect();
        for returned in &mut report.explorers_returned {
            if let Some(expedition) = state.expedition(returned.resident) {
                let loot = expedition.loot();
                returned.cells = loot.resources().get(currency).copied().unwrap_or_default();
                returned.items = loot.items().to_vec();
            }
        }
        report.deaths = self
            .residents
            .into_iter()
            .filter(|death| state.resident(death.resident).is_none())
            .collect();
        report
    }
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::ids::{ResidentId, RoomId};
    use crate::model::RoomState;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::{Milli, Ms};

    use super::*;

    const HOUR: Ms = Ms::from_seconds(3_600);

    /// Kitchen (room 9) on columns 4 to 6, with residents 3 and 4: every aptitude at 1 but
    /// dexterity at 10, morale 80 (their target: 50 + 10 assigned + 20 best aptitude).
    /// Cycle: 32 000 × 100 / (100 + 20 × 10 × 0.9) = 11 428.6, rounded up to 11 429 ms.
    fn kitchen() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:kitchen"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        let aptitudes: Vec<ContentId> = sim.registry().aptitudes().map(|a| a.id.clone()).collect();
        for resident in [3, 4] {
            sim.apply(Command::AssignResident {
                resident: ResidentId(resident),
                room: Some(RoomId(9)),
            })
            .unwrap();
            let instance = sim
                .state_mut()
                .residents
                .get_mut(&ResidentId(resident))
                .unwrap();
            for aptitude in &aptitudes {
                instance.aptitudes.insert(aptitude.clone(), 1);
            }
            instance.aptitudes.insert(id("test:dexterity"), 10);
            instance.morale = 80;
        }
        sim.state_mut().stocks.insert(id("test:food"), units(10));
        sim.drain_events();
        sim
    }

    #[test]
    fn ready_productions_are_collected_and_cycles_chain_in_a_coarse_step() {
        let mut sim = kitchen();
        let report = sim.catch_up(Ms::from_seconds(120));
        // Two steps of 60 s. Step 1: 5 cycles (5 × 11 429 = 57 145), 2 855 ms left; step 2:
        // 2 855 + 60 000 = 62 855, 5 cycles, 5 710 ms left. 10 collections of 9 food.
        assert_eq!(sim.state().time(), Ms::from_seconds(120));
        assert_eq!(
            sim.state().room(RoomId(9)).unwrap().state(),
            RoomState::Producing {
                elapsed: Ms::from_millis(5_710),
                cycle: Ms::from_millis(11_429)
            }
        );
        // Food: 10 + 45 − 0.3 (18 per hour over 60 s) + 45 − 0.3 = 99.4. Water: 50 − 0.6.
        // Power: 3 per hour for the kitchen over 120 s = 0.1.
        assert_eq!(
            sim.state().stock(&id("test:food")),
            Milli::from_millis(99_400)
        );
        assert_eq!(
            report,
            OfflineReport {
                duration: Ms::from_seconds(120),
                produced: BTreeMap::from([(id("test:food"), units(90))]),
                consumed: BTreeMap::from([
                    (id("test:food"), Milli::from_millis(600)),
                    (id("test:power"), Milli::from_millis(100)),
                    (id("test:water"), Milli::from_millis(600)),
                ]),
                deaths: Vec::new(),
                arrivals: BTreeMap::new(),
                crafts_ready: Vec::new(),
                explorers_returned: Vec::new(),
                explorers_fallen: Vec::new(),
                quests: Vec::new(),
            }
        );
        // 10 collections × 10 xp.
        assert_eq!(sim.state().resident(ResidentId(3)).unwrap().xp(), 100);
        // The events of the offline steps are not kept.
        assert_eq!(sim.drain_events(), []);
    }

    #[test]
    fn a_ready_room_is_collected_at_the_first_offline_step() {
        let mut sim = kitchen();
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Ready;
        let report = sim.catch_up(Ms::from_seconds(60));
        // The waiting production, then 60 000 ms: 5 cycles, 2 855 ms left. 6 × 9 = 54.
        assert_eq!(report.produced[&id("test:food")], units(54));
        assert_eq!(
            sim.state().room(RoomId(9)).unwrap().state(),
            RoomState::Producing {
                elapsed: Ms::from_millis(2_855),
                cycle: Ms::from_millis(11_429)
            }
        );
    }

    #[test]
    fn fine_steps_until_the_minute_then_coarse_steps_and_the_rest_is_kept() {
        let mut sim = kitchen();
        sim.advance(Ms::from_millis(100));
        sim.drain_events();
        // From 100 ms: 599 steps of 100 ms up to 60 s, one step of 60 s, one of 100 ms;
        // 50 ms are kept for `advance`.
        sim.catch_up(Ms::from_millis(120_050));
        assert_eq!(sim.state().time(), Ms::from_millis(120_100));
        sim.advance(Ms::from_millis(50));
        assert_eq!(sim.state().time(), Ms::from_millis(120_200));
        // The cycles add up as in the coarse case: 120 200 ms = 10 cycles + 5 910 ms.
        assert_eq!(
            sim.state().room(RoomId(9)).unwrap().state(),
            RoomState::Producing {
                elapsed: Ms::from_millis(5_910),
                cycle: Ms::from_millis(11_429)
            }
        );
    }

    #[test]
    fn consumption_is_the_same_as_online() {
        let mut offline = fixture_sim("test_minimal");
        let mut online = fixture_sim("test_minimal");
        offline.without_wanderers();
        online.without_wanderers();
        offline.catch_up(HOUR);
        online.advance(HOUR);
        assert_eq!(offline.state().time(), online.state().time());
        // 6 residents × 3 per hour: 50 − 18 = 32 food and water.
        for resource in ["test:food", "test:water", "test:power"] {
            let resource = id(resource);
            assert_eq!(
                offline.state().stock(&resource),
                online.state().stock(&resource)
            );
        }
        assert_eq!(offline.state().stock(&id("test:food")), units(32));
    }

    #[test]
    fn the_duration_is_capped_and_deaths_are_reported() {
        let mut sim = fixture_sim("test_minimal");
        sim.without_wanderers();
        let names: Vec<(String, String)> = sim
            .state()
            .residents()
            .map(|r| (r.first_name().to_owned(), r.last_name().to_owned()))
            .collect();
        let report = sim.catch_up(HOUR * 48);
        // max_offline_hours 24.
        assert_eq!(report.duration, HOUR * 24);
        assert_eq!(sim.state().time(), HOUR * 24);
        // Food runs out after 50 / 18 h (2.8 h); 5 damage per hour then kill the residents
        // (none assigned, so no regeneration) 20 h later, before the end of the 24 h.
        assert_eq!(sim.state().population(), 0);
        let died: Vec<(String, String)> = report
            .deaths
            .iter()
            .map(|d| (d.first_name.clone(), d.last_name.clone()))
            .collect();
        assert_eq!(died, names);
        assert_eq!(report.consumed[&id("test:food")], units(50));
        assert_eq!(report.produced, BTreeMap::new());
    }

    #[test]
    fn report_of_a_day_away_from_a_small_shelter() {
        // Fixed scenario: the kitchen of `kitchen`, a generator (room 10) with residents 5
        // and 6, seed 42, 24 h away.
        let mut sim = kitchen();
        sim.without_wanderers();
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 7,
        })
        .unwrap();
        for resident in [5, 6] {
            sim.apply(Command::AssignResident {
                resident: ResidentId(resident),
                room: Some(RoomId(10)),
            })
            .unwrap();
        }
        let report = sim.catch_up(HOUR * 24);
        let json = serde_json::to_string_pretty(&report).unwrap();
        insta::assert_snapshot!(json);
    }

    #[test]
    fn incidents_are_frozen_and_none_starts_offline() {
        let mut sim = kitchen();
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        let fire = sim.state().incident(RoomId(9)).unwrap().clone();
        // Enough population for the raids.
        let model = sim.state().resident(ResidentId(5)).unwrap().clone();
        while sim.state().population() < 12 {
            let mut resident = model.clone();
            resident.id = ResidentId(sim.state_mut().next_id());
            sim.state_mut().add_resident(resident);
        }
        let report = sim.catch_up(HOUR * 12);
        // Same fire, no other incident (12 incident checks and 6 raid checks went by).
        assert_eq!(sim.state().incidents().count(), 1);
        assert_eq!(sim.state().incident(RoomId(9)), Some(&fire));
        // The fire pauses the kitchen: nothing produced.
        assert_eq!(report.produced, BTreeMap::new());
        // No fight: residents 3 and 4 only lost health to the hunger (10 food for 12
        // residents eating 36 per hour: out of food after 1 000 s, then 5 per hour).
        let health = sim.state().resident(ResidentId(3)).unwrap().health();
        assert!(health > units(40), "{health:?}");
        assert_eq!(report.deaths, []);
    }
}
#[cfg(test)]
mod outside_tests {
    use crate::Command;
    use crate::ids::ResidentId;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::Ms;

    #[test]
    fn report_of_a_night_with_an_explorer_called_back() {
        // Fixed scenario: `test_minimal`, seed 42, resident 3 out for 1 h then recalled; the
        // 8 h night sees it come home (30 min of way back).
        let mut sim = fixture_sim("test_minimal");
        sim.without_wanderers();
        sim.state_mut().stocks.insert(id("test:medkit"), units(5));
        sim.state_mut().stocks.insert(id("test:food"), units(100));
        sim.state_mut().stocks.insert(id("test:water"), units(100));
        sim.apply(Command::StartExploration {
            resident: ResidentId(3),
            medkits: 3,
            antirads: 0,
        })
        .unwrap();
        sim.catch_up(Ms::from_seconds(3_600));
        sim.apply(Command::RecallExplorer {
            resident: ResidentId(3),
        })
        .unwrap();
        let report = sim.catch_up(Ms::from_seconds(8 * 3_600));
        assert_eq!(report.explorers_returned.len(), 1);
        insta::assert_snapshot!(serde_json::to_string_pretty(&report).unwrap());
    }
}
