//! `simulate --player`: a long game played by [`crate::autoplay`], measured for
//! docs/BALANCE.md. Prints one CSV line per sample and a `#` line per total.

use std::collections::BTreeMap;

use openshelter_core::offline::QuestResult;
use openshelter_core::units::{Milli, Ms};
use openshelter_core::{SimEvent, Simulation};

use crate::autoplay::Player;

/// Time between two rounds of actions while the player is there.
const ACTION_PERIOD: Ms = Ms::from_seconds(10);
/// One day of game time.
const DAY: Ms = Ms::from_seconds(86_400);

/// How the player is there.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub(crate) enum Profile {
    /// Always there.
    Continuous,
    /// Three sessions of 20 minutes a day, away in between.
    Sessions,
}

impl Profile {
    /// Length of a session and of the absence that follows it.
    const fn rhythm(self) -> (Ms, Ms) {
        match self {
            Self::Continuous => (DAY, Ms::ZERO),
            Self::Sessions => (Ms::from_seconds(1_200), Ms::from_seconds(8 * 3_600 - 1_200)),
        }
    }
}

/// Counters of a game.
#[derive(Debug, Default)]
struct Totals {
    events: BTreeMap<&'static str, u64>,
    deaths: u64,
    /// Rounds of actions, and those where food, water or power were at zero.
    rounds: u64,
    empty: BTreeMap<String, u64>,
    /// Time of presence since the last progress, and the longest one.
    quiet: Ms,
    longest_quiet: Ms,
    /// Rounds of presence without anything new for 10 minutes.
    dead_rounds: u64,
}

impl Totals {
    fn record(&mut self, events: &[SimEvent]) -> bool {
        let mut progress = false;
        for event in events {
            let (name, new) = match event {
                SimEvent::ResidentDied { .. } => {
                    self.deaths += 1;
                    ("death", false)
                }
                // Also a `ResidentDied`: already counted.
                SimEvent::ExplorerFell { .. } => ("explorer_fell", false),
                SimEvent::RoomBuilt { .. } => ("build", true),
                SimEvent::RoomUpgraded { .. } => ("upgrade", true),
                SimEvent::RoomUnlocked { .. } => ("unlock", true),
                SimEvent::ResidentArrived { .. } => ("arrival", true),
                SimEvent::ExplorerReturned { .. } => ("explorer_back", true),
                SimEvent::QuestCompleted { .. } => ("quest_done", true),
                SimEvent::QuestFailed { .. } => ("quest_failed", false),
                SimEvent::ObjectiveClaimed { .. } => ("objective", true),
                SimEvent::IncidentStarted { .. } => ("incident", false),
                SimEvent::StorageFull { .. } => ("storage_full", false),
                _ => continue,
            };
            *self.events.entry(name).or_default() += 1;
            progress |= new;
        }
        progress
    }

    fn count(&mut self, name: &'static str, times: u64) {
        *self.events.entry(name).or_default() += times;
    }

    fn observe(&mut self, sim: &Simulation, progress: bool) {
        self.rounds += 1;
        let rules = sim.registry().rules();
        for resource in [
            &rules.power_resource,
            &rules.water_resource,
            &rules.food_resource,
        ] {
            if sim.state().stock(resource) == Milli::ZERO {
                *self.empty.entry(resource.to_string()).or_default() += 1;
            }
        }
        self.quiet = if progress {
            Ms::ZERO
        } else {
            self.quiet + ACTION_PERIOD
        };
        self.longest_quiet = self.longest_quiet.max(self.quiet);
        if self.quiet >= Ms::from_seconds(600) {
            self.dead_rounds += 1;
        }
    }
}

fn sample(sim: &Simulation, totals: &Totals) {
    let state = sim.state();
    let rules = sim.registry().rules();
    let units = |id| state.stock(id).as_millis() / 1_000;
    let medkit = rules
        .healing
        .as_ref()
        .map_or(0, |h| units(&h.medkit_resource));
    let residents = i64::from(state.population());
    let morale: i64 = state.residents().map(|r| i64::from(r.morale())).sum();
    let levels: i64 = state.residents().map(|r| i64::from(r.level())).sum();
    println!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{}",
        state.time().as_millis() / 3_600_000,
        state.population(),
        state.population_capacity(),
        units(&rules.power_resource),
        units(&rules.water_resource),
        units(&rules.food_resource),
        units(&rules.currency),
        medkit,
        state.rooms().count(),
        totals.deaths,
        totals.events.get("incident").copied().unwrap_or(0),
        morale / residents.max(1),
        levels / residents.max(1),
    );
}

/// Plays `days` of game time and prints the measures.
pub(crate) fn play(sim: &mut Simulation, days: u64, profile: Profile) {
    println!(
        "hour,population,capacity,power,water,food,cells,medkit,rooms,deaths,incidents,morale,level"
    );
    let end = Ms::from_seconds(days.saturating_mul(86_400));
    let (session, away) = profile.rhythm();
    let mut player = Player::default();
    let mut totals = Totals::default();
    let mut next_sample = Ms::ZERO;
    while sim.state().time() < end {
        let until = sim.state().time() + session;
        while sim.state().time() < until.min(end) {
            if sim.state().time() >= next_sample {
                sample(sim, &totals);
                let hours = sim.state().time().as_millis() / 3_600_000;
                next_sample = Ms::from_seconds((hours + 1) * 3_600);
            }
            player.act(sim);
            sim.advance(ACTION_PERIOD);
            let events = sim.drain_events();
            for event in &events {
                if let SimEvent::QuestFailed { quest, .. } = event {
                    player.quest_failed(quest);
                }
            }
            let progress = totals.record(&events);
            totals.observe(sim, progress);
        }
        if away > Ms::ZERO && sim.state().time() < end {
            let report = sim.catch_up(away);
            totals.deaths += u64::try_from(report.deaths.len()).unwrap_or(u64::MAX);
            let arrivals: u32 = report.arrivals.values().sum();
            totals.count("arrival", u64::from(arrivals));
            totals.count(
                "explorer_back",
                u64::try_from(report.explorers_returned.len()).unwrap_or(u64::MAX),
            );
            for quest in &report.quests {
                match quest.result {
                    QuestResult::Completed => totals.count("quest_done", 1),
                    QuestResult::Failed => {
                        totals.count("quest_failed", 1);
                        player.quest_failed(&quest.quest);
                    }
                    QuestResult::Abandoned => {}
                }
            }
        }
    }
    sample(sim, &totals);
    for (name, count) in &totals.events {
        println!("# event,{name},{count}");
    }
    for (resource, rounds) in &totals.empty {
        println!("# empty,{resource},{}", rounds * 100 / totals.rounds.max(1));
    }
    for (reason, rounds) in &player.blocked {
        println!("# blocked,{reason},{}", rounds * 100 / totals.rounds.max(1));
    }
    println!(
        "# quiet,longest_minutes,{}",
        totals.longest_quiet.as_millis() / 60_000
    );
    println!(
        "# quiet,percent,{}",
        totals.dead_rounds * 100 / totals.rounds.max(1)
    );
    println!("# hash,state,{:016x}", sim.state().hash());
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use openshelter_core::NewGameOptions;
    use openshelter_core::data::load_packs;

    use super::*;

    #[test]
    fn the_automatic_player_builds_a_shelter_that_lives() {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
        let registry = load_packs(&packs).unwrap().registry;
        let mut sim =
            Simulation::new_game(Arc::new(registry), 0, NewGameOptions::default()).unwrap();
        let mut player = Player::default();
        for _ in 0..60 {
            player.act(&mut sim);
            sim.advance(ACTION_PERIOD);
        }
        assert!(sim.state().rooms().count() >= 4);
        assert!(sim.state().residents().all(|r| r.room().is_some()));
    }
}
