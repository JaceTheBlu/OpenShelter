//! `simulate` subcommand: runs a new game without display and prints a summary of the state.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Result, anyhow};
use openshelter_core::NewGameOptions;
use openshelter_core::data::load_packs;
use openshelter_core::model::Resident;
use openshelter_core::units::{Milli, Ms};
use openshelter_core::{Command, Simulation};

use crate::balance::{self, Profile};

/// Seconds in one hour.
const SECONDS_PER_HOUR: u64 = 3_600;
/// Milli-units in one unit, to print quantities.
const MILLI_PER_UNIT: i64 = 1_000;

/// Sends the first `count` residents exploring, without care.
fn send_explorers(sim: &mut Simulation, count: u32) -> Result<()> {
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    let residents: Vec<_> = sim
        .state()
        .residents()
        .map(Resident::id)
        .take(count)
        .collect();
    if residents.len() < count {
        return Err(anyhow!("only {} resident(s) to send", residents.len()));
    }
    for resident in residents {
        let command = Command::StartExploration {
            resident,
            medkits: 0,
            antirads: 0,
        };
        sim.apply(command)
            .map_err(|error| anyhow!("cannot send resident {}: {error}", resident.0))?;
    }
    Ok(())
}

/// Loads the packs of `packs` and starts a new game with `seed`; `None` if they have errors,
/// which are printed.
fn new_game(packs: &Path, seed: u64) -> Result<Option<Simulation>> {
    let loaded = match load_packs(packs) {
        Ok(loaded) => loaded,
        Err(errors) => {
            for error in &errors {
                println!("{error}");
            }
            eprintln!("{} error(s) in {}.", errors.len(), packs.display());
            return Ok(None);
        }
    };
    Simulation::new_game(Arc::new(loaded.registry), seed, NewGameOptions::default())
        .map(Some)
        .map_err(|error| anyhow!("cannot start a game: {error}"))
}

/// Plays `days` of a new game with the automatic player and prints its measures.
pub(crate) fn play(packs: &Path, days: u64, seed: u64, profile: Profile) -> Result<ExitCode> {
    let Some(mut sim) = new_game(packs, seed)? else {
        return Ok(ExitCode::FAILURE);
    };
    balance::play(&mut sim, days, profile);
    Ok(ExitCode::SUCCESS)
}

/// Loads the packs of `packs`, simulates `hours` of a new game with `seed`, prints a summary.
pub(crate) fn run(packs: &Path, hours: u64, seed: u64, explorers: u32) -> Result<ExitCode> {
    let Some(mut sim) = new_game(packs, seed)? else {
        return Ok(ExitCode::FAILURE);
    };
    let ids: Vec<String> = sim
        .registry()
        .packs()
        .iter()
        .map(|p| p.id.clone())
        .collect();
    send_explorers(&mut sim, explorers)?;
    let duration = Ms::from_seconds(hours.saturating_mul(SECONDS_PER_HOUR));
    sim.advance(duration);
    let events = sim.drain_events();
    let state = sim.state();
    println!("Packs: {}", ids.join(", "));
    println!("Seed: {seed}");
    println!("Game time: {} s", state.time().as_millis() / 1_000);
    println!("Events: {}", events.len());
    println!("Stocks:");
    for (resource, stock) in state.stocks() {
        println!("  {resource}: {}", format_units(stock));
    }
    if explorers > 0 {
        println!("Expeditions:");
        for expedition in state.expeditions() {
            println!(
                "  resident {}: {} round(s), {:?}",
                expedition.resident().0,
                expedition.rounds(),
                expedition.phase()
            );
        }
    }
    println!("State hash: {:016x}", state.hash());
    Ok(ExitCode::SUCCESS)
}

/// Quantity in units with 3 decimals (`12.500`).
fn format_units(quantity: Milli) -> String {
    let millis = quantity.as_millis();
    let sign = if millis < 0 { "-" } else { "" };
    let abs = millis.unsigned_abs();
    let per_unit = MILLI_PER_UNIT.unsigned_abs();
    format!("{sign}{}.{:03}", abs / per_unit, abs % per_unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_residents_are_sent_exploring() {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
        let registry = load_packs(&packs).unwrap().registry;
        let mut sim =
            Simulation::new_game(Arc::new(registry), 0, NewGameOptions::default()).unwrap();
        assert!(send_explorers(&mut sim.clone(), 99).is_err());
        send_explorers(&mut sim, 2).unwrap();
        assert_eq!(sim.state().expeditions().count(), 2);
    }

    #[test]
    fn quantities_are_printed_in_units() {
        assert_eq!(format_units(Milli::from_millis(12_500)), "12.500");
        assert_eq!(format_units(Milli::from_millis(-1_005)), "-1.005");
        assert_eq!(format_units(Milli::ZERO), "0.000");
    }
}
