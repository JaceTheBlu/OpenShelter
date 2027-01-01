//! A resident of the shelter (GAME_RULES § 3).

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::data::defs::AptitudeBounds;
use crate::ids::{ContentId, ItemId, ResidentId, RoomId};
use crate::model::{Away, Bond, EquipSlot, Gear, Look, Pregnancy, Stage};
use crate::units::{Bp, Milli, Ms};

/// Morale factor of a resident at morale 0 (GAME_RULES § 3.4: `0.5 + morale / 200`).
const MORALE_FACTOR_AT_ZERO: Bp = Bp::from_bp(5_000);
/// Morale factor added by each point of morale: 1 / 200 = 50 basis points.
const MORALE_FACTOR_PER_POINT: u32 = 50;

/// Sex of a resident, drawn 50/50 (GAME_RULES § 3.2; used by the couples of phase 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    /// Female: first name from `first_names.female`.
    Female,
    /// Male: first name from `first_names.male`.
    Male,
}

/// A resident of the shelter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resident {
    pub(crate) id: ResidentId,
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) sex: Sex,
    pub(crate) level: u8,
    pub(crate) xp: u32,
    /// Base value of each aptitude, by identifier.
    pub(crate) aptitudes: AptitudeValues,
    /// Morale, 0 to 100 (GAME_RULES § 3.4).
    pub(crate) morale: u8,
    /// Health, in milli-points.
    pub(crate) health: Milli,
    /// Radiation, in milli-points.
    pub(crate) radiation: Milli,
    /// Room the resident works in; `None`: waiting in the entrance (GAME_RULES § 3.3).
    pub(crate) room: Option<RoomId>,
    /// Maximum health gained by the levels, in milli-points (GAME_RULES § 9.1).
    pub(crate) health_gained: Milli,
    /// Rarity; `None` is the default rarity of the packs (GAME_RULES § 9.2).
    pub(crate) rarity: Option<ContentId>,
    /// Advance toward the next point of the aptitude trained (GAME_RULES § 9.3).
    pub(crate) training_elapsed: Ms,
    /// Adult or child (GAME_RULES § 9.4).
    pub(crate) stage: Stage,
    /// Mother and father of a resident born in the shelter.
    pub(crate) parents: Option<(ResidentId, ResidentId)>,
    /// Bond of the couple in progress.
    pub(crate) bond: Option<Bond>,
    /// Pregnancy in progress.
    pub(crate) pregnancy: Option<Pregnancy>,
    /// Weapon equipped (GAME_RULES § 10.3).
    pub(crate) weapon: Option<ItemId>,
    /// Outfit equipped.
    pub(crate) outfit: Option<ItemId>,
    /// Pet (GAME_RULES § 12.1).
    pub(crate) pet: Option<ItemId>,
    /// Why the resident is out of the shelter (§ 11.0); `None`: inside.
    pub(crate) away: Option<Away>,
    /// The legendary resident this one is (§ 13.4); `None`: an ordinary one.
    pub(crate) unique: Option<ContentId>,
    /// Appearance (§ 14.2).
    pub(crate) look: Look,
    /// What the equipment gives, derived from the items, never saved.
    #[serde(skip)]
    pub(crate) gear: Gear,
}

/// Where a new resident comes from (GAME_RULES § 9.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrivalSource {
    /// Born in the shelter.
    Birth,
    /// Called by the radio.
    Radio,
    /// Came to the door by themselves.
    Wanderer,
    /// Found in a crate.
    Crate,
}

impl ArrivalSource {
    /// Name of the source, as in the counters (`arrivals:<source>`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Birth => "birth",
            Self::Radio => "radio",
            Self::Wanderer => "wanderer",
            Self::Crate => "crate",
        }
    }
}

/// Base value of each aptitude of a resident, sorted by identifier, at most one per
/// aptitude. Saved as a JSON object, exactly like a `BTreeMap`; held in a sorted `Vec`
/// because the systems read it at each step and a pack has few aptitudes
/// (docs/PERFORMANCE.md § 4.7, measured by `bench_offline`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AptitudeValues(Vec<(ContentId, u32)>);

impl AptitudeValues {
    /// Base value of `aptitude`, if the resident has it.
    #[inline]
    #[must_use]
    pub fn get(&self, aptitude: &ContentId) -> Option<u32> {
        // The copy shared with the registry first (pointer comparison), then by text.
        self.0
            .iter()
            .find(|(id, _)| id.is_same(aptitude))
            .or_else(|| self.0.iter().find(|(id, _)| id == aptitude))
            .map(|&(_, value)| value)
    }

    /// Replaces each identifier by the copy `shared` gives (same text), if any.
    pub(crate) fn share_ids<'a>(&mut self, shared: impl Fn(&ContentId) -> Option<&'a ContentId>) {
        for (id, _) in &mut self.0 {
            if let Some(copy) = shared(id) {
                *id = copy.clone();
            }
        }
    }

    /// Sets the base value of `aptitude`; returns the previous one.
    pub(crate) fn insert(&mut self, aptitude: ContentId, value: u32) -> Option<u32> {
        match self.0.binary_search_by(|(id, _)| id.cmp(&aptitude)) {
            Ok(index) => self
                .0
                .get_mut(index)
                .map(|entry| std::mem::replace(&mut entry.1, value)),
            Err(index) => {
                self.0.insert(index, (aptitude, value));
                None
            }
        }
    }

    /// Number of aptitudes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// True if the resident has no aptitude.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Every aptitude and its base value, sorted by identifier.
    pub fn iter(&self) -> impl Iterator<Item = (&ContentId, &u32)> {
        self.0.iter().map(|(id, value)| (id, value))
    }

    /// Every aptitude and its base value, sorted by identifier, as a slice.
    pub(crate) fn as_slice(&self) -> &[(ContentId, u32)] {
        &self.0
    }

    /// Every base value, sorted by aptitude identifier.
    pub fn values(&self) -> impl Iterator<Item = &u32> {
        self.0.iter().map(|(_, value)| value)
    }
}

impl FromIterator<(ContentId, u32)> for AptitudeValues {
    /// Same result as collecting into a `BTreeMap`: sorted, the last value of an
    /// identifier wins.
    fn from_iter<I: IntoIterator<Item = (ContentId, u32)>>(iter: I) -> Self {
        let map: BTreeMap<ContentId, u32> = iter.into_iter().collect();
        Self(map.into_iter().collect())
    }
}

impl Serialize for AptitudeValues {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter())
    }
}

impl<'de> Deserialize<'de> for AptitudeValues {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let map = BTreeMap::<ContentId, u32>::deserialize(deserializer)?;
        Ok(map.into_iter().collect())
    }
}

/// Effective value, without equipment, of an aptitude whose base value is `base`: the base
/// bounded to `[base_min, base_max]` (see [`Resident::effective_aptitude`]).
pub(crate) fn effective_value(base: u32, bounds: &AptitudeBounds) -> u32 {
    base.clamp(bounds.base_min, bounds.base_max)
}

impl Resident {
    /// Identifier.
    #[must_use]
    pub const fn id(&self) -> ResidentId {
        self.id
    }

    /// First name.
    #[must_use]
    pub fn first_name(&self) -> &str {
        &self.first_name
    }

    /// Last name.
    #[must_use]
    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    /// The legendary resident this one is, if any.
    #[must_use]
    pub const fn legend(&self) -> Option<&ContentId> {
        self.unique.as_ref()
    }

    /// Appearance.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.look
    }

    /// Sex.
    #[must_use]
    pub const fn sex(&self) -> Sex {
        self.sex
    }

    /// Level.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Experience points.
    #[must_use]
    pub const fn xp(&self) -> u32 {
        self.xp
    }

    /// Rarity drawn at the arrival; `None` is the default rarity
    /// ([`crate::queries::resident_rarity`]).
    #[must_use]
    pub const fn rarity(&self) -> Option<&ContentId> {
        self.rarity.as_ref()
    }

    /// Why the resident is out of the shelter; `None`: inside.
    #[must_use]
    pub const fn away(&self) -> Option<Away> {
        self.away
    }

    /// Stage of life.
    #[must_use]
    pub const fn stage(&self) -> Stage {
        self.stage
    }

    /// True for an adult: only adults work, train, fight and gain experience.
    #[must_use]
    pub const fn is_adult(&self) -> bool {
        matches!(self.stage, Stage::Adult)
    }

    /// Mother and father, for a resident born in the shelter.
    #[must_use]
    pub const fn parents(&self) -> Option<(ResidentId, ResidentId)> {
        self.parents
    }

    /// Bond of the couple in progress.
    #[must_use]
    pub const fn bond(&self) -> Option<Bond> {
        self.bond
    }

    /// Pregnancy in progress.
    #[must_use]
    pub const fn pregnancy(&self) -> Option<&Pregnancy> {
        self.pregnancy.as_ref()
    }

    /// True for a resident who takes no part in the fights and whom hunger and radiation
    /// cannot kill: a child or a pregnant woman (GAME_RULES § 9.4).
    #[must_use]
    pub(crate) const fn is_protected(&self) -> bool {
        !self.is_adult() || self.pregnancy.is_some()
    }

    /// Advance toward the next point of the aptitude trained; 0 outside a training room.
    #[must_use]
    pub const fn training_elapsed(&self) -> Ms {
        self.training_elapsed
    }

    /// Maximum health gained by the levels, in milli-points.
    #[must_use]
    pub const fn health_gained(&self) -> Milli {
        self.health_gained
    }

    /// Maximum health (GAME_RULES § 9.1): `base_max_health` of the rules plus the gains of
    /// the levels.
    #[must_use]
    pub fn max_health(&self, base_max_health: Milli) -> Milli {
        base_max_health + self.health_gained
    }

    /// Base value of `aptitude` (0 if the resident has none for it).
    #[must_use]
    pub fn base_aptitude(&self, aptitude: &ContentId) -> u32 {
        self.aptitudes.get(aptitude).unwrap_or(0)
    }

    /// Effective value of `aptitude` (GAME_RULES § 3.1): base value bounded to
    /// `[base_min, base_max]`, plus the equipment bonus bounded to `bonus_max`.
    #[inline]
    #[must_use]
    pub fn effective_aptitude(&self, aptitude: &ContentId, bounds: &AptitudeBounds) -> u32 {
        let value = effective_value(self.base_aptitude(aptitude), bounds);
        if self.gear.bonus.is_empty() {
            return value;
        }
        let bonus = self.gear.bonus.get(aptitude).unwrap_or(0);
        value.saturating_add(bonus.min(bounds.bonus_max))
    }

    /// Item equipped in `slot`.
    #[must_use]
    pub const fn equipped(&self, slot: EquipSlot) -> Option<ItemId> {
        match slot {
            EquipSlot::Weapon => self.weapon,
            EquipSlot::Outfit => self.outfit,
            EquipSlot::Pet => self.pet,
        }
    }

    /// Base value of each aptitude, sorted by identifier.
    pub(crate) const fn aptitudes(&self) -> &AptitudeValues {
        &self.aptitudes
    }

    /// Morale, 0 to 100.
    #[must_use]
    pub const fn morale(&self) -> u8 {
        self.morale
    }

    /// Morale factor used by the production (GAME_RULES § 3.4): `0.5 + morale / 200`,
    /// from 5 000 to 10 000 basis points. Exact in basis points.
    #[must_use]
    pub fn morale_factor(&self) -> Bp {
        let points = u32::from(self.morale).saturating_mul(MORALE_FACTOR_PER_POINT);
        MORALE_FACTOR_AT_ZERO + Bp::from_bp(points)
    }

    /// Health, in milli-points.
    #[must_use]
    pub const fn health(&self) -> Milli {
        self.health
    }

    /// Radiation, in milli-points.
    #[must_use]
    pub const fn radiation(&self) -> Milli {
        self.radiation
    }

    /// Room the resident works in; `None` if waiting in the entrance.
    #[must_use]
    pub const fn room(&self) -> Option<RoomId> {
        self.room
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::fixture_sim;

    #[test]
    fn morale_factor_goes_from_one_half_to_one() {
        let sim = fixture_sim("test_minimal");
        let mut resident = sim.state().resident(ResidentId(3)).unwrap().clone();
        // 0.5 + 0 / 200 = 0.5 = 5 000 bp.
        resident.morale = 0;
        assert_eq!(resident.morale_factor(), Bp::from_bp(5_000));
        // 0.5 + 50 / 200 = 0.75 = 7 500 bp.
        resident.morale = 50;
        assert_eq!(resident.morale_factor(), Bp::from_bp(7_500));
        // 0.5 + 37 / 200 = 0.685 = 6 850 bp.
        resident.morale = 37;
        assert_eq!(resident.morale_factor(), Bp::from_bp(6_850));
        // 0.5 + 100 / 200 = 1.0 = 10 000 bp.
        resident.morale = 100;
        assert_eq!(resident.morale_factor(), Bp::ONE);
    }
}
