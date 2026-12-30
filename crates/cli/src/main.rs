//! `openshelter-cli`: validates packs, generates schemas, simulates without display.
//!
//! Subcommands are added with their ROADMAP task; see `docs/ARCHITECTURE.md` § 2.

#![forbid(unsafe_code)]

mod forbidden;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

// Linked now so that the dependency graph is fixed; the next subcommands use it (T0.07).
use openshelter_core as _;

/// Default location of the terms file, relative to the scanned root.
const DEFAULT_TERMS_FILE: &str = "tools/forbidden_terms.txt";

/// Command-line tool of the shelter engine.
#[derive(Debug, Parser)]
#[command(name = "openshelter-cli", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Subcommands.
#[derive(Debug, Subcommand)]
enum Command {
    /// Searches the repository for forbidden terms (CLAUDE.md § 2). Fails if one is found.
    Forbidden {
        /// Root of the scanned tree.
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Terms file. Default: `<root>/tools/forbidden_terms.txt`.
        #[arg(long)]
        terms: Option<PathBuf>,
    },
}

fn main() -> Result<ExitCode> {
    match Cli::parse().command {
        Command::Forbidden { root, terms } => run_forbidden(&root, terms),
    }
}

/// Runs the `forbidden` subcommand: prints one line per finding, fails if there is any.
fn run_forbidden(root: &std::path::Path, terms: Option<PathBuf>) -> Result<ExitCode> {
    let terms = terms.unwrap_or_else(|| root.join(DEFAULT_TERMS_FILE));
    let text = fs::read_to_string(&terms)
        .with_context(|| format!("cannot read the terms file {}", terms.display()))?;
    let rules = forbidden::parse_rules(&text)
        .with_context(|| format!("invalid terms file {}", terms.display()))?;
    let findings = forbidden::scan(root, &rules)?;
    if findings.is_empty() {
        println!("No forbidden term found.");
        return Ok(ExitCode::SUCCESS);
    }
    for finding in &findings {
        println!("{finding}");
    }
    eprintln!("{} forbidden term(s) found.", findings.len());
    Ok(ExitCode::FAILURE)
}
