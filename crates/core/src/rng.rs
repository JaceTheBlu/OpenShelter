//! `SimRng`, the only random generator allowed in the simulation (docs/ARCHITECTURE.md § 3.6).
//!
//! It wraps a `ChaCha8Rng`. Its state (seed and stream position) is serializable, so a
//! saved game resumes the exact same sequence of draws.

use rand_chacha::ChaCha8Rng;
use rand_core::{Rng, SeedableRng};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::units::Bp;

/// Exclusive upper bound of the draw made by [`SimRng::roll_bp`]: 10 000 basis points.
const BP_DRAW_BOUND: i64 = 10_000;

/// Deterministic random generator of the simulation.
///
/// Same seed and same sequence of calls give the same results on every platform.
#[derive(Debug, Clone)]
pub struct SimRng {
    seed: u64,
    inner: ChaCha8Rng,
}

/// Serialized form of a [`SimRng`]: its seed and its position in the stream.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SimRngState {
    seed: u64,
    /// Position in the `ChaCha8` stream, in 32-bit words.
    word_pos: u128,
}

impl SimRng {
    /// Creates a generator from a seed.
    #[must_use]
    pub fn from_seed(seed: u64) -> Self {
        Self {
            seed,
            inner: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// Seed the generator was created with.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Uniform integer in `[min, max_exclusive)`, without modulo bias.
    ///
    /// An empty range (`max_exclusive <= min`) returns `min` and consumes no draw.
    pub fn range(&mut self, min: i64, max_exclusive: i64) -> i64 {
        if max_exclusive <= min {
            return min;
        }
        // INVARIANT: min < max_exclusive, so the span is between 1 and 2^64 - 1.
        let span = max_exclusive.abs_diff(min);
        min.wrapping_add_unsigned(self.below(span))
    }

    /// True with probability `chance` (GAME_RULES § 0): `range(0, 10 000) < chance`.
    ///
    /// Always consumes exactly one draw, even for 0 % and 100 %.
    pub fn roll_bp(&mut self, chance: Bp) -> bool {
        self.range(0, BP_DRAW_BOUND) < i64::from(chance.as_bp())
    }

    /// Uniformly chosen element of `items`, or `None` if `items` is empty.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        let len = u64::try_from(items.len()).ok()?;
        if len == 0 {
            return None;
        }
        let index = usize::try_from(self.below(len)).ok()?;
        items.get(index)
    }

    /// Index chosen with a probability proportional to its weight.
    ///
    /// Returns `None` if `weights` is empty or if every weight is zero. A zero weight is
    /// never chosen.
    pub fn pick_weighted(&mut self, weights: &[u32]) -> Option<usize> {
        let items = weights.iter().copied().enumerate();
        self.pick_weighted_by(items, |&(_, weight)| weight)
            .map(|(index, _)| index)
    }

    /// [`SimRng::pick_weighted`] over `items`, each of the weight `weight` gives, without
    /// collecting them: the item chosen, with the same draw.
    pub(crate) fn pick_weighted_by<I: Iterator + Clone>(
        &mut self,
        items: I,
        weight: impl Fn(&I::Item) -> u32,
    ) -> Option<I::Item> {
        let total: u64 = items.clone().map(|item| u64::from(weight(&item))).sum();
        if total == 0 {
            return None;
        }
        let mut draw = self.below(total);
        for item in items {
            let weight = u64::from(weight(&item));
            if draw < weight {
                return Some(item);
            }
            draw -= weight;
        }
        None
    }

    /// Uniform integer in `[0, span)` by rejection sampling. `span` must not be zero.
    fn below(&mut self, span: u64) -> u64 {
        // Values above `zone` are rejected so that every result has the same number of
        // antecedents: 2^64 - (2^64 mod span) accepted values. Fewer than `span` values
        // are rejected: a value at least that far from the top is accepted without
        // computing the zone, which spares two divisions (docs/PERFORMANCE.md § 9).
        let zone = || {
            let rejected = (u64::MAX % span).wrapping_add(1) % span;
            u64::MAX - rejected
        };
        loop {
            let value = self.inner.next_u64();
            if value <= u64::MAX - span || value <= zone() {
                return value % span;
            }
        }
    }
}

impl PartialEq for SimRng {
    /// Two generators are equal if they will produce the same draws.
    fn eq(&self, other: &Self) -> bool {
        self.seed == other.seed && self.inner == other.inner
    }
}

impl Eq for SimRng {}

impl Serialize for SimRng {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let state = SimRngState {
            seed: self.seed,
            word_pos: self.inner.get_word_pos(),
        };
        state.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SimRng {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let state = SimRngState::deserialize(deserializer)?;
        let mut rng = Self::from_seed(state.seed);
        rng.inner.set_word_pos(state.word_pos);
        Ok(rng)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAWS: usize = 10_000;

    #[test]
    fn same_seed_gives_same_draws() {
        let mut a = SimRng::from_seed(7);
        let mut b = SimRng::from_seed(7);
        for _ in 0..DRAWS {
            assert_eq!(a.range(-1_000, 1_000_000), b.range(-1_000, 1_000_000));
        }
    }

    #[test]
    fn different_seeds_give_different_draws() {
        let mut a = SimRng::from_seed(1);
        let mut b = SimRng::from_seed(2);
        let draws_a: Vec<i64> = (0..10).map(|_| a.range(0, i64::MAX)).collect();
        let draws_b: Vec<i64> = (0..10).map(|_| b.range(0, i64::MAX)).collect();
        assert_ne!(draws_a, draws_b);
    }

    #[test]
    fn reference_draws_of_seed_42_are_frozen() {
        // Frozen output of this algorithm (ChaCha8, seed_from_u64, rejection sampling).
        // A change here means saved games and replays would diverge: it needs an ADR.
        let mut rng = SimRng::from_seed(42);
        let draws: Vec<i64> = (0..5).map(|_| rng.range(0, 1_000_000_000)).collect();
        assert_eq!(draws, REFERENCE_SEED_42);
    }

    const REFERENCE_SEED_42: [i64; 5] = [
        318_200_737,
        874_322_312,
        807_131_020,
        476_374_866,
        756_461_744,
    ];

    #[test]
    fn sequence_resumes_identically_after_deserialization() {
        let mut original = SimRng::from_seed(42);
        for _ in 0..137 {
            original.range(0, 1_000);
        }
        let json = serde_json::to_string(&original).unwrap();
        let mut restored: SimRng = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, original);
        for _ in 0..DRAWS {
            assert_eq!(restored.range(0, 1_000_000), original.range(0, 1_000_000));
        }
    }

    #[test]
    fn serialized_state_holds_seed_and_position() {
        let mut rng = SimRng::from_seed(42);
        // One draw of a u64 consumes two 32-bit words.
        rng.range(0, 10);
        let value = serde_json::to_value(&rng).unwrap();
        assert_eq!(value, serde_json::json!({ "seed": 42, "word_pos": 2 }));
    }

    #[test]
    fn unknown_fields_in_serialized_state_are_refused() {
        let json = r#"{ "seed": 42, "word_pos": 2, "extra": 1 }"#;
        assert!(serde_json::from_str::<SimRng>(json).is_err());
    }

    #[test]
    fn range_stays_within_bounds() {
        let mut rng = SimRng::from_seed(3);
        for _ in 0..DRAWS {
            let value = rng.range(-5, 5);
            assert!((-5..5).contains(&value));
        }
    }

    #[test]
    fn range_covers_the_full_i64_span() {
        let mut rng = SimRng::from_seed(3);
        for _ in 0..100 {
            let value = rng.range(i64::MIN, i64::MAX);
            assert!(value < i64::MAX);
        }
    }

    #[test]
    fn empty_range_returns_min() {
        let mut rng = SimRng::from_seed(3);
        assert_eq!(rng.range(5, 5), 5);
        assert_eq!(rng.range(5, 1), 5);
    }

    #[test]
    fn roll_zero_is_always_false() {
        let mut rng = SimRng::from_seed(11);
        assert!((0..DRAWS).all(|_| !rng.roll_bp(Bp::ZERO)));
    }

    #[test]
    fn roll_ten_thousand_is_always_true() {
        let mut rng = SimRng::from_seed(11);
        assert!((0..DRAWS).all(|_| rng.roll_bp(Bp::ONE)));
    }

    #[test]
    fn pick_returns_an_element_or_none() {
        let mut rng = SimRng::from_seed(5);
        let items = ["a", "b", "c"];
        for _ in 0..100 {
            assert!(items.contains(rng.pick(&items).unwrap()));
        }
        let empty: [u8; 0] = [];
        assert_eq!(rng.pick(&empty), None);
    }

    #[test]
    fn pick_weighted_follows_the_weights() {
        // Weights 1, 0, 2, 7 out of 10: expected shares 10 %, 0 %, 20 %, 70 %.
        let mut rng = SimRng::from_seed(9);
        let weights = [1, 0, 2, 7];
        let total_draws = 100_000;
        let mut counts = [0_u32; 4];
        for _ in 0..total_draws {
            counts[rng.pick_weighted(&weights).unwrap()] += 1;
        }
        assert_eq!(counts[1], 0);
        // Deviation below 1 %: |count - expected| < 1 000 draws out of 100 000.
        for (count, expected) in counts.iter().zip([10_000_i64, 0, 20_000, 70_000]) {
            let deviation = (i64::from(*count) - expected).abs();
            assert!(deviation < 1_000, "count {count}, expected {expected}");
        }
    }

    #[test]
    fn pick_weighted_without_weight_returns_none() {
        let mut rng = SimRng::from_seed(9);
        assert_eq!(rng.pick_weighted(&[]), None);
        assert_eq!(rng.pick_weighted(&[0, 0]), None);
    }
}
