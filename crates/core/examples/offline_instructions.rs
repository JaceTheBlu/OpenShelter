//! Runs one 24 h offline catch-up of the reference shelter, for `tools/bench_instructions.sh`
//! (docs/PERFORMANCE.md § 9). Takes the path of another save as an optional argument.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use openshelter_core::data::load_packs;
use openshelter_core::units::Ms;
use openshelter_core::{Simulation, save};

/// 24 hours away.
const DAY: Ms = Ms::from_seconds(24 * 3_600);

/// The only function whose instructions are counted (`--toggle-collect`).
#[inline(never)]
fn measured_catch_up(sim: &mut Simulation) {
    std::hint::black_box(sim.catch_up(std::hint::black_box(DAY)));
}

fn load(path: &Path) -> Result<Simulation, Box<dyn std::error::Error>> {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let registry = load_packs(&packs)
        .map_err(|errors| format!("{errors:?}"))?
        .registry;
    let text = std::fs::read_to_string(path)?;
    let file = save::from_json(&text)?;
    Ok(Simulation::from_save(Arc::new(registry), file)?)
}

fn main() -> ExitCode {
    let default =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("benches/fixtures/reference_save.json");
    let path = std::env::args_os().nth(1).map_or(default, Into::into);
    match load(&path) {
        Ok(mut sim) => {
            measured_catch_up(&mut sim);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("cannot load {}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}
