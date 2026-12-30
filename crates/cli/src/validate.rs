//! `validate` subcommand: loads a packs directory and lists every problem found.

use std::path::Path;
use std::process::ExitCode;

use openshelter_core::data::load_packs;

/// Loads the packs of `dir`; prints warnings and errors, fails if there is any error.
pub(crate) fn run(dir: &Path) -> ExitCode {
    match load_packs(dir) {
        Ok(loaded) => {
            for warning in &loaded.warnings {
                println!("warning: {warning}");
            }
            let packs = loaded.registry.packs();
            let ids: Vec<&str> = packs.iter().map(|p| p.id.as_str()).collect();
            println!("{} pack(s) valid: {}", packs.len(), ids.join(", "));
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in &errors {
                println!("{error}");
            }
            eprintln!("{} error(s) in {}.", errors.len(), dir.display());
            ExitCode::FAILURE
        }
    }
}
