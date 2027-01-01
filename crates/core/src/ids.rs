//! Typed identifiers: content identifiers read from the packs (`pack_id:thing_id`) and
//! identifiers of the instances of a game (`RoomId`, `ElevatorId`, `ResidentId`, `ItemId`,
//! `TeamId`).
//!
//! See docs/CONVENTIONS.md § 2.4.

use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::IdError;

/// Separator between the pack part and the thing part of a content identifier.
const SEPARATOR: char = ':';
/// Minimum length of a pack identifier.
const PACK_ID_MIN_LEN: usize = 3;
/// Maximum length of a pack identifier.
const PACK_ID_MAX_LEN: usize = 32;

/// Identifier of a piece of content, always complete: `pack_id:thing_id` (`base:generator`).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ContentId {
    /// The complete identifier.
    text: Arc<str>,
    /// Its first 8 bytes, big-endian, padded with 0 (identifiers hold no 0 byte): comparing
    /// two keys orders most identifiers without comparing their text (docs/PERFORMANCE.md
    /// § 4.2, measured by `bench_offline`).
    key: u64,
}

impl ContentId {
    /// `text`, already checked, with its sort key.
    fn new(text: Arc<str>) -> Self {
        let mut bytes = [0; 8];
        for (byte, &value) in bytes.iter_mut().zip(text.as_bytes()) {
            *byte = value;
        }
        Self {
            key: u64::from_be_bytes(bytes),
            text,
        }
    }

    /// Reads a complete identifier (`base:generator`).
    ///
    /// # Errors
    /// Returns an [`IdError`] if the text is not `pack_id:thing_id` with a valid pack part
    /// (`[a-z][a-z0-9_]*`, 3 to 32 characters) and a valid thing part (`[a-z][a-z0-9_]*`).
    pub fn parse(text: &str) -> Result<Self, IdError> {
        let Some((pack, thing)) = text.split_once(SEPARATOR) else {
            return Err(IdError::InvalidFormat {
                text: text.to_owned(),
            });
        };
        if thing.contains(SEPARATOR) {
            return Err(IdError::InvalidFormat {
                text: text.to_owned(),
            });
        }
        check_pack_id(pack)?;
        check_thing_id(thing)?;
        Ok(Self::new(Arc::from(text)))
    }

    /// Reads an identifier found in pack `pack`: a missing prefix is completed with `pack`
    /// (`"generator"` in pack `base` is `base:generator`).
    ///
    /// # Errors
    /// Returns an [`IdError`] if the identifier or `pack` is invalid.
    pub fn parse_in_pack(text: &str, pack: &str) -> Result<Self, IdError> {
        if text.contains(SEPARATOR) {
            return Self::parse(text);
        }
        check_pack_id(pack)?;
        check_thing_id(text)?;
        Ok(Self::new(Arc::from(format!("{pack}{SEPARATOR}{text}"))))
    }

    /// True if `other` is the same copy of this identifier (not only the same text): a
    /// pointer comparison, used by the lookups read at each step after
    /// `Registry::share_ids` and `GameState::share_ids` (docs/PERFORMANCE.md § 4.2).
    pub(crate) fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.text, &other.text)
    }

    /// Complete identifier (`base:generator`).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Pack part (`base`).
    #[must_use]
    pub fn pack(&self) -> &str {
        self.text.split_once(SEPARATOR).map_or("", |(pack, _)| pack)
    }

    /// Thing part (`generator`).
    #[must_use]
    pub fn thing(&self) -> &str {
        self.text
            .split_once(SEPARATOR)
            .map_or("", |(_, thing)| thing)
    }
}

// The order of the text of the identifiers (the keys order their first 8 bytes); two
// copies of one identifier are equal without comparing their text (docs/PERFORMANCE.md
// § 4.2, measured by `bench_offline`).
impl Ord for ContentId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.is_same(other) {
            return std::cmp::Ordering::Equal;
        }
        self.key
            .cmp(&other.key)
            .then_with(|| self.text.cmp(&other.text))
    }
}

impl PartialOrd for ContentId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Debug for ContentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ContentId").field(&&*self.text).finish()
    }
}

impl fmt::Display for ContentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Serialize for ContentId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text)
    }
}

impl<'de> Deserialize<'de> for ContentId {
    /// Reads a complete identifier; an invalid one is a deserialization error.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

/// Identifier of a room of a game: handed out by `GameState::next_id`, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RoomId(pub u32);

/// Identifier of an elevator of a game: handed out by `GameState::next_id`, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ElevatorId(pub u32);

/// Identifier of an item of a game: handed out by `GameState::next_id`, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ItemId(pub u32);

/// Identifier of a quest team of a game: handed out by `GameState::next_id`, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TeamId(pub u32);

/// Identifier of a robot of a game: handed out by `GameState::next_id`, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RobotId(pub u32);

/// Identifier of a resident of a game: handed out by `GameState::next_id`, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ResidentId(pub u32);

/// True if `pack` is a valid pack identifier: `[a-z][a-z0-9_]*`, 3 to 32 characters.
#[must_use]
pub fn is_valid_pack_id(pack: &str) -> bool {
    check_pack_id(pack).is_ok()
}

/// Checks a pack identifier: `[a-z][a-z0-9_]*`, 3 to 32 characters.
fn check_pack_id(pack: &str) -> Result<(), IdError> {
    let is_valid_len = (PACK_ID_MIN_LEN..=PACK_ID_MAX_LEN).contains(&pack.len());
    if is_valid_len && is_snake_case(pack) {
        Ok(())
    } else {
        Err(IdError::InvalidPackId {
            text: pack.to_owned(),
        })
    }
}

/// Checks a thing identifier: `snake_case` ASCII, `[a-z][a-z0-9_]*`.
fn check_thing_id(thing: &str) -> Result<(), IdError> {
    if is_snake_case(thing) {
        Ok(())
    } else {
        Err(IdError::InvalidThingId {
            text: thing.to_owned(),
        })
    }
}

/// True if `text` matches `[a-z][a-z0-9_]*`.
fn is_snake_case(text: &str) -> bool {
    let mut bytes = text.bytes();
    let starts_with_letter = bytes.next().is_some_and(|b| b.is_ascii_lowercase());
    starts_with_letter && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_identifier_is_parsed() {
        let id = ContentId::parse("base:generator").unwrap();
        assert_eq!(id.as_str(), "base:generator");
        assert_eq!(id.pack(), "base");
        assert_eq!(id.thing(), "generator");
        assert_eq!(id.to_string(), "base:generator");
    }

    #[test]
    fn identifier_with_digits_and_underscores_is_parsed() {
        let id = ContentId::parse("pack_2:living_quarters_1").unwrap();
        assert_eq!(id.thing(), "living_quarters_1");
    }

    #[test]
    fn identifier_without_prefix_is_completed() {
        let id = ContentId::parse_in_pack("generator", "base").unwrap();
        assert_eq!(id, ContentId::parse("base:generator").unwrap());
    }

    #[test]
    fn identifier_with_prefix_keeps_its_pack() {
        let id = ContentId::parse_in_pack("other:fire", "base").unwrap();
        assert_eq!(id.as_str(), "other:fire");
    }

    #[test]
    fn identifier_without_prefix_is_refused_by_parse() {
        assert_eq!(
            ContentId::parse("generator"),
            Err(IdError::InvalidFormat {
                text: "generator".to_owned()
            })
        );
    }

    #[test]
    fn identifier_with_two_separators_is_refused() {
        assert_eq!(
            ContentId::parse("base:room:generator"),
            Err(IdError::InvalidFormat {
                text: "base:room:generator".to_owned()
            })
        );
    }

    #[test]
    fn invalid_pack_part_is_refused() {
        let too_long = format!("{}:generator", "a".repeat(33));
        for text in [
            "ba:generator",
            ":generator",
            "Base:generator",
            "1base:generator",
            too_long.as_str(),
        ] {
            assert!(
                matches!(ContentId::parse(text), Err(IdError::InvalidPackId { .. })),
                "{text}"
            );
        }
        assert!(ContentId::parse(&format!("{}:generator", "a".repeat(32))).is_ok());
    }

    #[test]
    fn invalid_thing_part_is_refused() {
        for text in [
            "base:",
            "base:Generator",
            "base:2rooms",
            "base:gén",
            "base:a-b",
            "base:a b",
        ] {
            assert!(
                matches!(ContentId::parse(text), Err(IdError::InvalidThingId { .. })),
                "{text}"
            );
        }
    }

    #[test]
    fn pack_identifier_is_checked_alone() {
        assert!(is_valid_pack_id("base"));
        assert!(is_valid_pack_id("my_pack_2"));
        assert!(!is_valid_pack_id("ab"));
        assert!(!is_valid_pack_id("Base"));
        assert!(!is_valid_pack_id(&"a".repeat(33)));
    }

    #[test]
    fn invalid_default_pack_is_refused() {
        assert_eq!(
            ContentId::parse_in_pack("generator", "x"),
            Err(IdError::InvalidPackId {
                text: "x".to_owned()
            })
        );
    }

    #[test]
    fn identifiers_are_ordered_by_text() {
        let a = ContentId::parse("base:a").unwrap();
        let b = ContentId::parse("base:b").unwrap();
        assert!(a < b);
    }

    #[test]
    fn instance_identifiers_serialize_as_integers() {
        assert_eq!(serde_json::to_string(&RoomId(12)).unwrap(), "12");
        assert_eq!(
            serde_json::from_str::<ElevatorId>("3").unwrap(),
            ElevatorId(3)
        );
        assert_eq!(serde_json::to_string(&ResidentId(7)).unwrap(), "7");
    }

    #[test]
    fn identifier_serializes_as_a_string() {
        let id = ContentId::parse("base:fire").unwrap();
        assert_eq!(serde_json::to_string(&id).unwrap(), "\"base:fire\"");
        assert_eq!(
            serde_json::from_str::<ContentId>("\"base:fire\"").unwrap(),
            id
        );
        assert!(serde_json::from_str::<ContentId>("\"fire\"").is_err());
    }
}
