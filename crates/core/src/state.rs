//! `GameState`: everything a saved game holds (docs/ARCHITECTURE.md § 3 and § 5).
//!
//! Collections are ordered (`BTreeMap`), so the JSON serialization is canonical and
//! [`GameState::hash`] is stable across runs and platforms.

use std::collections::BTreeMap;
use std::io;

use serde::{Deserialize, Serialize};

use crate::data::Registry;
use crate::ids::ContentId;
use crate::units::{Milli, Ms};

/// FNV-1a 64-bit offset basis.
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// The whole state of a game. Instances never copy the values of their definitions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameState {
    /// Game time elapsed since the start of the game.
    pub(crate) time: Ms,
    /// Next instance identifier to hand out ([`GameState::next_id`]).
    pub(crate) next_id: u32,
    /// Stock of each resource; a resource absent from the map has a stock of 0.
    pub(crate) stocks: BTreeMap<ContentId, Milli>,
}

impl GameState {
    /// State at the start of a game: starting stocks and currency (GAME_RULES § 5).
    pub(crate) fn new(registry: &Registry) -> Self {
        let rules = registry.rules();
        let mut stocks = rules.starting_stock.clone();
        stocks.insert(rules.currency.clone(), rules.starting_cells);
        Self {
            time: Ms::ZERO,
            next_id: 1,
            stocks,
        }
    }

    /// Game time elapsed since the start of the game.
    #[must_use]
    pub const fn time(&self) -> Ms {
        self.time
    }

    /// Stock of `resource` (0 if the shelter never had any).
    #[must_use]
    pub fn stock(&self, resource: &ContentId) -> Milli {
        self.stocks.get(resource).copied().unwrap_or(Milli::ZERO)
    }

    /// Every stock held, by resource identifier.
    pub fn stocks(&self) -> impl Iterator<Item = (&ContentId, Milli)> {
        self.stocks.iter().map(|(id, stock)| (id, *stock))
    }

    /// Hands out a new instance identifier: strictly increasing, never reused.
    // Called by the creation of rooms and residents (T1.01, T1.05); only tested until then.
    #[allow(dead_code)]
    pub(crate) fn next_id(&mut self) -> u32 {
        let id = self.next_id;
        // INVARIANT: 4 billion instances are never created in one game; saturating keeps
        // the function total without a panic.
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    /// Stable hash of the state: FNV-1a 64 of its JSON serialization.
    ///
    /// Same state, same hash, on every platform. Used by the determinism tests.
    #[must_use]
    pub fn hash(&self) -> u64 {
        let mut hasher = Fnv1a(FNV_OFFSET_BASIS);
        // INVARIANT: the state only holds integers, strings and maps with string keys,
        // which `serde_json` always serializes; the writer never fails either.
        if serde_json::to_writer(&mut hasher, self).is_err() {
            return 0;
        }
        hasher.0
    }
}

/// FNV-1a 64-bit hash, fed as an [`io::Write`] sink.
struct Fnv1a(u64);

impl io::Write for Fnv1a {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;
    use crate::test_support::{fixture_registry, id, units};

    fn fnv(bytes: &[u8]) -> u64 {
        let mut hasher = Fnv1a(FNV_OFFSET_BASIS);
        hasher.write_all(bytes).unwrap();
        hasher.0
    }

    #[test]
    fn fnv1a_matches_the_reference_values() {
        // Reference values of the FNV-1a 64-bit specification.
        assert_eq!(fnv(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn new_state_holds_the_starting_stocks_and_currency() {
        let state = GameState::new(&fixture_registry("valid_single"));
        assert_eq!(state.time(), Ms::ZERO);
        assert_eq!(state.stock(&id("test:food")), units(20));
        assert_eq!(state.stock(&id("test:cells")), units(500));
        assert_eq!(state.stock(&id("test:unknown")), Milli::ZERO);
    }

    #[test]
    fn next_id_is_strictly_increasing() {
        let mut state = GameState::new(&fixture_registry("valid_single"));
        let ids: Vec<u32> = (0..5).map(|_| state.next_id()).collect();
        assert_eq!(ids, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn hash_is_the_fnv1a_of_the_json_serialization() {
        let state = GameState::new(&fixture_registry("valid_single"));
        let json = serde_json::to_vec(&state).unwrap();
        assert_eq!(state.hash(), fnv(&json));
        assert_eq!(state.clone().hash(), state.hash());
    }

    #[test]
    fn hash_changes_with_the_state() {
        let state = GameState::new(&fixture_registry("valid_single"));
        let mut other = state.clone();
        other.time = Ms::from_millis(100);
        assert_ne!(state.hash(), other.hash());
    }

    #[test]
    fn serialization_is_canonical_json() {
        let mut state = GameState::new(&fixture_registry("valid_single"));
        state.stocks.clear();
        state.stocks.insert(id("test:water"), units(2));
        state.stocks.insert(id("test:food"), units(1));
        let json = serde_json::to_string(&state).unwrap();
        assert_eq!(
            json,
            r#"{"time":0,"next_id":1,"stocks":{"test:food":1000,"test:water":2000}}"#
        );
    }
}
