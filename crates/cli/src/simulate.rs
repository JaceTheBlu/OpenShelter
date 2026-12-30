//! `simulate` subcommand: runs a new game without display and prints a summary of the state.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Result, anyhow};
use openshelter_core::Simulation;
use openshelter_core::data::load_packs;
use openshelter_core::units::{Milli, Ms};

/// Seconds in one hour.
const SECONDS_PER_HOUR: u64 = 3_600;
/// Milli-units in one unit, to print quantities.
const MILLI_PER_UNIT: i64 = 1_000;

/// Loads the packs of `packs`, simulates `hours` of a new game with `seed`, prints a summary.
pub(crate) fn run(packs: &Path, hours: u64, seed: u64) -> Result<ExitCode> {
    let loaded = match load_packs(packs) {
        Ok(loaded) => loaded,
        Err(errors) => {
            for error in &errors {
                println!("{error}");
            }
            eprintln!("{} error(s) in {}.", errors.len(), packs.display());
            return Ok(ExitCode::FAILURE);
        }
    };
    let ids: Vec<String> = loaded
        .registry
        .packs()
        .iter()
        .map(|p| p.id.clone())
        .collect();
    let mut sim = Simulation::new_game(Arc::new(loaded.registry), seed)
        .map_err(|error| anyhow!("cannot start a game: {error}"))?;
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
    fn quantities_are_printed_in_units() {
        assert_eq!(format_units(Milli::from_millis(12_500)), "12.500");
        assert_eq!(format_units(Milli::from_millis(-1_005)), "-1.005");
        assert_eq!(format_units(Milli::ZERO), "0.000");
    }
}
