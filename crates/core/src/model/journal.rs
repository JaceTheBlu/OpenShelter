//! The journal of an exploration (GAME_RULES § 11.6): localization keys and values only,
//! no text.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::data::Registry;
use crate::data::defs::JournalKind;
use crate::ids::ContentId;
use crate::rng::SimRng;
use crate::units::Milli;

/// What an entry tells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    /// An event of the exploration.
    Event(ContentId),
    /// A kind of `journal.json`, saved as its name.
    #[serde(untagged)]
    Model(JournalKind),
}

/// The values to put in the sentence.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalParams {
    /// First name of the explorer.
    pub resident: String,
    /// Whole hours spent outside.
    pub hours: u32,
    /// Name key of the enemy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enemy: Option<String>,
    /// Name key of the item (or of what a plan makes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    /// Name key of the resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    /// Quantity found, healed or removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Milli>,
}

/// One line of the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalEntry {
    /// Round of the exploration it happened in (0: before the first).
    pub round: u32,
    /// What it tells.
    pub kind: EntryKind,
    /// Which sentence of the kind.
    pub variant: u32,
    /// The values of the sentence.
    pub params: JournalParams,
}

impl JournalEntry {
    /// The localization key of the sentence, if the content still has it.
    #[must_use]
    pub fn text_key<'a>(&self, registry: &'a Registry) -> Option<&'a str> {
        let variants = variants(registry, &self.kind)?;
        let index = usize::try_from(self.variant).ok()?;
        variants.get(index).map(String::as_str)
    }

    /// A new entry, its variant drawn with `rng`; `None` without any sentence for `kind`.
    pub(crate) fn draw(
        registry: &Registry,
        rng: &mut SimRng,
        round: u32,
        kind: EntryKind,
        params: JournalParams,
    ) -> Option<Self> {
        let count = i64::try_from(variants(registry, &kind)?.len()).ok()?;
        if count == 0 {
            return None;
        }
        let variant = u32::try_from(rng.range(0, count)).ok()?;
        Some(Self {
            round,
            kind,
            variant,
            params,
        })
    }
}

fn variants<'a>(registry: &'a Registry, kind: &EntryKind) -> Option<&'a [String]> {
    match kind {
        EntryKind::Model(kind) => {
            let journal = registry.journal()?;
            journal.entries.get(kind).map(Vec::as_slice)
        }
        EntryKind::Event(id) => {
            let events = &registry.exploration()?.events;
            let event = events.iter().find(|event| &event.id == id)?;
            Some(&event.journal)
        }
    }
}

/// The entries of an exploration, the oldest removed beyond the maximum.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journal {
    /// A queue: dropping the oldest entry of a full journal moves nothing (a day outside
    /// writes far more entries than it keeps). Saved as a list.
    pub(crate) entries: VecDeque<JournalEntry>,
    /// Number of entries removed.
    pub(crate) dropped: u32,
}

impl Journal {
    /// The entries kept, oldest first.
    #[must_use]
    pub const fn entries(&self) -> &VecDeque<JournalEntry> {
        &self.entries
    }

    /// Number of older entries removed.
    #[must_use]
    pub const fn dropped(&self) -> u32 {
        self.dropped
    }

    /// Adds `entry`, then removes the oldest beyond `max`.
    pub(crate) fn push(&mut self, entry: JournalEntry, max: u32) {
        self.entries.push_back(entry);
        let max = usize::try_from(max).unwrap_or(usize::MAX);
        let excess = self.entries.len().saturating_sub(max);
        if excess > 0 {
            self.entries.drain(..excess);
            let excess = u32::try_from(excess).unwrap_or(u32::MAX);
            self.dropped = self.dropped.saturating_add(excess);
        }
    }
}
