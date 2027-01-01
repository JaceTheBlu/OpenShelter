//! `forbidden` subcommand: searches the repository for the terms of CLAUDE.md § 2.
//!
//! The rules are read from `tools/forbidden_terms.txt` (its header documents the format).
//! File contents and file names are checked; the documentation is excluded.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Paths, relative to the root, that are never scanned: the documentation, generated
/// directories (builds, Godot cache, Android build template of Godot and its Gradle output),
/// and the unmodified license texts of others, whose legal wording contains a forbidden word:
/// the license of the project, the license of a third-party font and the third-party notices
/// written by `tools/make_notices.py`.
const EXCLUDED: [&str; 14] = [
    "LICENSE",
    "CLAUDE.md",
    "README.md",
    "docs",
    "tools/forbidden_terms.txt",
    "target",
    ".git",
    "godot/.godot",
    "godot/android/build",
    "godot/android/.build_version",
    "build",
    "godot/addons/gut/fonts/OFL.txt",
    "THIRD_PARTY_NOTICES.md",
    "godot/legal/notices.txt",
];
/// Characters of a term that also match the other separators, or no separator at all.
const SEPARATORS: [&str; 4] = [" ", "-", "_", ""];
/// Plural endings accepted after a whole-word match.
const PLURAL_SUFFIXES: [&str; 3] = ["", "s", "es"];

/// How a term is searched for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Case-insensitive whole word.
    Word,
    /// Case-sensitive whole word.
    Exact,
    /// Case-insensitive, anywhere.
    Substring,
}

/// One line of the terms file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rule {
    /// Term as written in the file.
    term: String,
    mode: Mode,
    /// Spellings searched for (lowercased unless the mode is `Exact`).
    variants: Vec<String>,
}

/// A forbidden term found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Finding {
    /// Path relative to the scanned root.
    pub(crate) path: PathBuf,
    /// Line number (from 1), or `None` when the term is in the file name.
    pub(crate) line: Option<usize>,
    /// Term of the rule that matched.
    pub(crate) term: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path.display();
        match self.line {
            Some(line) => write!(f, "{path}:{line}: forbidden term `{}`", self.term),
            None => write!(f, "{path}: forbidden term `{}` in the file name", self.term),
        }
    }
}

/// Reads the rules of a terms file.
///
/// # Errors
/// Fails on a line whose mode is unknown or whose term is empty.
pub(crate) fn parse_rules(text: &str) -> Result<Vec<Rule>> {
    let mut rules = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (mode, term) = line.split_once(' ').unwrap_or((line, ""));
        let term = term.trim();
        let mode = match mode {
            "word" => Mode::Word,
            "exact" => Mode::Exact,
            "substring" => Mode::Substring,
            other => bail!("line {}: unknown mode `{other}`", index + 1),
        };
        if term.is_empty() {
            bail!("line {}: missing term", index + 1);
        }
        rules.push(Rule {
            term: term.to_owned(),
            mode,
            variants: variants(term, mode),
        });
    }
    Ok(rules)
}

/// Scans every file under `root`, except the excluded paths, in a stable order.
///
/// # Errors
/// Fails if a directory or a file cannot be read.
pub(crate) fn scan(root: &Path, rules: &[Rule]) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let directory = root.join(&relative);
        let mut entries = fs::read_dir(&directory)
            .with_context(|| format!("cannot read directory {}", directory.display()))?
            .collect::<Result<Vec<_>, _>>()
            .with_context(|| format!("cannot list directory {}", directory.display()))?;
        entries.sort_by_key(fs::DirEntry::file_name);
        // Directories are pushed in reverse so that they are popped in alphabetical order.
        let mut subdirectories = Vec::new();
        for entry in entries {
            let path = relative.join(entry.file_name());
            if is_excluded(&path) {
                continue;
            }
            check_name(&path, rules, &mut findings);
            let file_type = entry
                .file_type()
                .with_context(|| format!("cannot stat {}", path.display()))?;
            if file_type.is_dir() {
                subdirectories.push(path);
            } else if file_type.is_file() {
                check_content(root, &path, rules, &mut findings)?;
            }
        }
        pending.extend(subdirectories.into_iter().rev());
    }
    Ok(findings)
}

/// True if `path` (relative to the root) is one of the excluded paths.
fn is_excluded(path: &Path) -> bool {
    EXCLUDED.iter().any(|excluded| path == Path::new(excluded))
}

/// Records the rules matched by the last component of `path`.
fn check_name(path: &Path, rules: &[Rule], findings: &mut Vec<Finding>) {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return;
    };
    for rule in rules.iter().filter(|rule| rule.matches(name)) {
        findings.push(Finding {
            path: path.to_owned(),
            line: None,
            term: rule.term.clone(),
        });
    }
}

/// Records the rules matched by each line of a text file. Binary files are skipped.
fn check_content(
    root: &Path,
    path: &Path,
    rules: &[Rule],
    findings: &mut Vec<Finding>,
) -> Result<()> {
    let bytes =
        fs::read(root.join(path)).with_context(|| format!("cannot read {}", path.display()))?;
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(());
    };
    for (index, line) in text.lines().enumerate() {
        for rule in rules.iter().filter(|rule| rule.matches(line)) {
            findings.push(Finding {
                path: path.to_owned(),
                line: Some(index + 1),
                term: rule.term.clone(),
            });
        }
    }
    Ok(())
}

impl Rule {
    /// True if `text` contains the term, according to the mode.
    fn matches(&self, text: &str) -> bool {
        let haystack = if self.mode == Mode::Exact {
            text.to_owned()
        } else {
            text.to_ascii_lowercase()
        };
        self.variants.iter().any(|variant| match self.mode {
            Mode::Substring => haystack.contains(variant.as_str()),
            Mode::Word | Mode::Exact => haystack
                .match_indices(variant.as_str())
                .any(|(start, found)| is_whole_word(text, &haystack, start, start + found.len())),
        })
    }
}

/// Every spelling of `term` where each separator is replaced by each of [`SEPARATORS`].
fn variants(term: &str, mode: Mode) -> Vec<String> {
    let term = if mode == Mode::Exact {
        term.to_owned()
    } else {
        term.to_ascii_lowercase()
    };
    let mut spellings = vec![String::new()];
    for character in term.chars() {
        let options: Vec<String> = if SEPARATORS.contains(&character.to_string().as_str()) {
            SEPARATORS
                .iter()
                .map(|separator| (*separator).to_owned())
                .collect()
        } else {
            vec![character.to_string()]
        };
        spellings = spellings
            .iter()
            .flat_map(|prefix| {
                options
                    .iter()
                    .map(move |option| format!("{prefix}{option}"))
            })
            .collect();
    }
    spellings.sort();
    spellings.dedup();
    spellings
}

/// True if `original[start..end]`, optionally followed by a plural ending, is a whole word.
///
/// `haystack` is `original`, possibly lowercased (ASCII only, so offsets are the same).
fn is_whole_word(original: &str, haystack: &str, start: usize, end: usize) -> bool {
    let bytes = original.as_bytes();
    let starts_word = start == 0
        || bytes
            .get(start - 1)
            .zip(bytes.get(start))
            .is_some_and(|(&before, &first)| {
                !before.is_ascii_alphabetic()
                    || (before.is_ascii_lowercase() && first.is_ascii_uppercase())
            });
    starts_word
        && PLURAL_SUFFIXES.iter().any(|suffix| {
            let word_end = end + suffix.len();
            haystack.get(end..word_end) == Some(*suffix) && ends_word(bytes, word_end)
        })
}

/// True if a word may end just before `bytes[end]`.
fn ends_word(bytes: &[u8], end: usize) -> bool {
    match (
        end.checked_sub(1).and_then(|last| bytes.get(last)),
        bytes.get(end),
    ) {
        (_, None) => true,
        (Some(&last), Some(&next)) => {
            !next.is_ascii_alphabetic() || (last.is_ascii_lowercase() && next.is_ascii_uppercase())
        }
        (None, Some(_)) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test terms are made-up words, so that this file holds no real forbidden term.
    fn rules() -> Vec<Rule> {
        parse_rules("# comment\n\nword zorblax\nword glim-tok\nexact QUIX\nsubstring fr.o.b\n")
            .unwrap()
    }

    fn matched(text: &str) -> Vec<String> {
        rules()
            .into_iter()
            .filter(|rule| rule.matches(text))
            .map(|rule| rule.term)
            .collect()
    }

    #[test]
    fn rules_are_parsed_with_their_mode() {
        let rules = rules();
        assert_eq!(rules.len(), 4);
        assert_eq!(rules[0].mode, Mode::Word);
        assert_eq!(rules[2].mode, Mode::Exact);
        assert_eq!(rules[3].mode, Mode::Substring);
    }

    #[test]
    fn unknown_mode_is_an_error() {
        assert!(parse_rules("fuzzy zorblax").is_err());
    }

    #[test]
    fn missing_term_is_an_error() {
        assert!(parse_rules("word").is_err());
        assert!(parse_rules("word   ").is_err());
    }

    #[test]
    fn word_matches_case_insensitively() {
        assert_eq!(matched("The ZORBLAX room"), ["zorblax"]);
        assert_eq!(matched("Zorblax"), ["zorblax"]);
    }

    #[test]
    fn word_matches_inside_identifiers() {
        assert_eq!(matched("zorblax_door = 1"), ["zorblax"]);
        assert_eq!(matched("\"base:zorblax\""), ["zorblax"]);
        assert_eq!(matched("myZorblaxDoor"), ["zorblax"]);
        assert_eq!(matched("room2zorblax"), ["zorblax"]);
    }

    #[test]
    fn word_matches_plurals() {
        assert_eq!(matched("two zorblaxes"), ["zorblax"]);
        assert_eq!(matched("glimtoks"), ["glim-tok"]);
    }

    #[test]
    fn word_does_not_match_inside_a_longer_word() {
        assert_eq!(matched("zorblaxed"), Vec::<String>::new());
        assert_eq!(matched("unzorblax"), Vec::<String>::new());
    }

    #[test]
    fn separators_in_a_term_are_interchangeable() {
        for text in ["glim-tok", "glim tok", "glim_tok", "glimtok", "GlimTok"] {
            assert_eq!(matched(text), ["glim-tok"], "{text}");
        }
    }

    #[test]
    fn exact_is_case_sensitive() {
        assert_eq!(matched("a QUIX value"), ["QUIX"]);
        assert_eq!(matched("a quix value"), Vec::<String>::new());
        assert_eq!(matched("QUIXOTIC"), Vec::<String>::new());
    }

    #[test]
    fn substring_matches_anywhere() {
        assert_eq!(matched("xxFR.O.Byy"), ["fr.o.b"]);
    }

    #[test]
    fn findings_are_displayed_as_file_and_line() {
        let finding = Finding {
            path: PathBuf::from("a/b.json"),
            line: Some(3),
            term: "zorblax".to_owned(),
        };
        assert_eq!(finding.to_string(), "a/b.json:3: forbidden term `zorblax`");
        let finding = Finding {
            path: PathBuf::from("a/zorblax.png"),
            line: None,
            term: "zorblax".to_owned(),
        };
        assert_eq!(
            finding.to_string(),
            "a/zorblax.png: forbidden term `zorblax` in the file name"
        );
    }

    #[test]
    fn repository_terms_file_is_valid() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/forbidden_terms.txt");
        let rules = parse_rules(&fs::read_to_string(path).unwrap()).unwrap();
        assert!(rules.len() >= 20);
    }
}
