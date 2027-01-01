//! `openshelter-cli`: validates packs, generates schemas, simulates without display.
//!
//! Subcommands are added with their ROADMAP task; see `docs/ARCHITECTURE.md` § 2.

#![forbid(unsafe_code)]

mod autoplay;
mod balance;
mod forbidden;
mod schema;
mod simulate;
mod validate;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

/// Default location of the terms file, relative to the scanned root.
const DEFAULT_TERMS_FILE: &str = "tools/forbidden_terms.txt";
/// Default packs directory.
const DEFAULT_PACKS_DIR: &str = "packs";
/// Default directory of the generated JSON Schemas.
const DEFAULT_SCHEMA_DIR: &str = "schemas";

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
    /// Writes the JSON Schemas of the pack files (`docs/DATA_FORMAT.md`).
    Schema {
        /// Output directory.
        #[arg(long, default_value = DEFAULT_SCHEMA_DIR)]
        dir: PathBuf,
        /// Writes nothing; fails if a schema of the directory is not up to date.
        #[arg(long)]
        check: bool,
    },
    /// Simulates a new game without display and prints a summary of the state.
    Simulate {
        /// Game hours to simulate.
        #[arg(long, default_value_t = 1)]
        hours: u64,
        /// Random seed of the game.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Packs directory.
        #[arg(long, default_value = DEFAULT_PACKS_DIR)]
        packs: PathBuf,
        /// Residents sent exploring at the start, the first ones by identifier.
        #[arg(long, default_value_t = 0)]
        explorers: u32,
        /// Lets an automatic player play and prints measures as CSV (docs/BALANCE.md).
        #[arg(long)]
        player: Option<balance::Profile>,
        /// Game days played by the automatic player.
        #[arg(long, default_value_t = 1, requires = "player")]
        days: u64,
    },
    /// Loads a packs directory and lists every problem (`docs/DATA_FORMAT.md`). Fails on error.
    Validate {
        /// Packs directory (one sub-directory per pack).
        dir: PathBuf,
    },
}

fn main() -> Result<ExitCode> {
    match Cli::parse().command {
        Command::Forbidden { root, terms } => run_forbidden(&root, terms),
        Command::Schema { dir, check } => run_schema(&dir, check),
        Command::Validate { dir } => Ok(validate::run(&dir)),
        Command::Simulate {
            hours,
            seed,
            packs,
            explorers,
            player,
            days,
        } => match player {
            Some(profile) => simulate::play(&packs, days, seed, profile),
            None => simulate::run(&packs, hours, seed, explorers),
        },
    }
}

/// Runs the `schema` subcommand.
fn run_schema(dir: &std::path::Path, check: bool) -> Result<ExitCode> {
    if !check {
        schema::write(dir)?;
        println!("Schemas written to {}.", dir.display());
        return Ok(ExitCode::SUCCESS);
    }
    let problems = schema::check(dir)?;
    if problems.is_empty() {
        println!("Schemas are up to date.");
        return Ok(ExitCode::SUCCESS);
    }
    for problem in &problems {
        println!("{problem}");
    }
    eprintln!("Schemas are not up to date: run `openshelter-cli schema`.");
    Ok(ExitCode::FAILURE)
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
