//! State of the couples of a housing room, for its panel (GAME_RULES § 9.4): courtship in
//! progress, bonds, pregnancies, and why nothing happens.

use crate::data::Registry;
use crate::data::defs::{FamilyDef, RoomCategory};
use crate::ids::{ResidentId, RoomId};
use crate::model::{Resident, Sex};
use crate::state::GameState;
use crate::systems::family::{COURTSHIP_GOAL, are_related, is_candidate, speed};
use crate::systems::production;
use crate::units::Ms;

/// Percent of a finished courtship.
const FULL_PERCENT: u64 = 100;

/// Why no courtship advances in a housing room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CourtshipBlocker {
    /// The room has no power: a courtship in progress is kept, paused.
    Unpowered,
    /// A blocking incident is in the room: a courtship in progress is kept, paused.
    Incident,
    /// Nobody in the room.
    Empty,
    /// A single adult in the room.
    Alone,
    /// Every adult of the room has the same sex.
    SameSex,
    /// Women and men are there, but bonds and pregnancies leave no possible pair.
    Taken,
    /// Every possible woman and man are relatives.
    Related,
}

impl CourtshipBlocker {
    /// Stable `snake_case` code for the interface.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unpowered => "unpowered",
            Self::Incident => "incident",
            Self::Empty => "empty",
            Self::Alone => "alone",
            Self::SameSex => "same_sex",
            Self::Taken => "taken",
            Self::Related => "related",
        }
    }
}

/// Why no new pregnancy can start anywhere in the shelter (GAME_RULES § 3.3 and § 9.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceLimit {
    /// Residents and pregnancies fill the places: a dormitory would add some.
    ShelterFull,
    /// The ceiling of the population is reached (`rules.max_population`).
    PopulationLimit,
}

impl PlaceLimit {
    /// Stable `snake_case` code for the interface.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::ShelterFull => "shelter_full",
            Self::PopulationLimit => "population_limit",
        }
    }
}

/// The courtship of a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CourtshipProgress {
    /// The woman.
    pub female: ResidentId,
    /// The man.
    pub male: ResidentId,
    /// Advance, 0 to 99 %.
    pub percent: u32,
    /// Time left at the current speed; `None` while paused.
    pub remaining: Option<Ms>,
}

/// A couple with a running bond, at least one partner being in the room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoupleBond {
    /// The woman.
    pub female: ResidentId,
    /// The man.
    pub male: ResidentId,
    /// Time before the bond ends.
    pub remaining: Ms,
}

/// A pregnant resident of the room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PregnancyStatus {
    /// The mother.
    pub mother: ResidentId,
    /// Time before the birth; 0 when it waits for a place.
    pub remaining: Ms,
}

/// What happens to the couples of a housing room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoupleStatus {
    /// The courtship in progress or paused.
    pub courtship: Option<CourtshipProgress>,
    /// Bonded couples, by identifier of the woman.
    pub bonds: Vec<CoupleBond>,
    /// Pregnancies, by identifier of the mother.
    pub pregnancies: Vec<PregnancyStatus>,
    /// Why no courtship advances, if none does.
    pub blocker: Option<CourtshipBlocker>,
    /// Why a new couple would have no pregnancy.
    pub place_limit: Option<PlaceLimit>,
}

/// Couples of `room`; `None` for an unknown room, one that is not a dormitory, or a content
/// without `rules.family`.
#[must_use]
pub fn couple_status(state: &GameState, registry: &Registry, room: RoomId) -> Option<CoupleStatus> {
    let family = registry.rules().family.as_ref()?;
    let instance = state.room(room)?;
    if registry.room(instance.def())?.category != RoomCategory::Housing {
        return None;
    }
    let residents: Vec<&Resident> = instance
        .residents()
        .iter()
        .filter_map(|id| state.resident(*id))
        .collect();
    let pause = if !instance.is_powered() {
        Some(CourtshipBlocker::Unpowered)
    } else if production::is_blocked_by_incident(state, registry, room) {
        Some(CourtshipBlocker::Incident)
    } else {
        None
    };
    let courtship = progress(state, registry, family, room, pause.is_some());
    let blocker = pause.or_else(|| match courtship {
        Some(_) => None,
        None => missing_pair(&residents),
    });
    Some(CoupleStatus {
        courtship,
        bonds: bonds(state, &residents),
        pregnancies: pregnancies(state, &residents),
        blocker,
        place_limit: place_limit(state, registry),
    })
}

fn progress(
    state: &GameState,
    registry: &Registry,
    family: &FamilyDef,
    room: RoomId,
    paused: bool,
) -> Option<CourtshipProgress> {
    let courtship = state.courtship(room)?;
    let female = state.resident(courtship.female)?;
    let male = state.resident(courtship.male)?;
    let rate = speed(registry, family, [female, male]);
    let left = COURTSHIP_GOAL.saturating_sub(courtship.progress);
    let percent = courtship.progress.saturating_mul(FULL_PERCENT) / COURTSHIP_GOAL;
    Some(CourtshipProgress {
        female: courtship.female,
        male: courtship.male,
        percent: u32::try_from(percent).unwrap_or(u32::MAX),
        remaining: (!paused && rate > 0).then(|| Ms::from_millis(left.div_ceil(rate))),
    })
}

/// Why no pair can be chosen among `residents`; `None` if one can (it is at the next step).
fn missing_pair(residents: &[&Resident]) -> Option<CourtshipBlocker> {
    let adults: Vec<&&Resident> = residents.iter().filter(|r| r.is_adult()).collect();
    match adults.len() {
        0 => return Some(CourtshipBlocker::Empty),
        1 => return Some(CourtshipBlocker::Alone),
        _ => {}
    }
    let mixed = adults.iter().any(|r| r.sex() == Sex::Female)
        && adults.iter().any(|r| r.sex() == Sex::Male);
    if !mixed {
        return Some(CourtshipBlocker::SameSex);
    }
    let free = |sex: Sex| {
        adults
            .iter()
            .filter(move |r| r.sex() == sex && is_candidate(r))
    };
    if free(Sex::Female).next().is_none() || free(Sex::Male).next().is_none() {
        return Some(CourtshipBlocker::Taken);
    }
    let pair = free(Sex::Female).any(|woman| free(Sex::Male).any(|man| !are_related(woman, man)));
    (!pair).then_some(CourtshipBlocker::Related)
}

fn bonds(state: &GameState, residents: &[&Resident]) -> Vec<CoupleBond> {
    let mut couples: Vec<CoupleBond> = residents
        .iter()
        .filter_map(|resident| {
            let bond = resident.bond()?;
            let (female, male) = match resident.sex() {
                Sex::Female => (resident.id(), bond.partner),
                Sex::Male => (bond.partner, resident.id()),
            };
            Some(CoupleBond {
                female,
                male,
                remaining: bond.until.checked_sub(state.time()).unwrap_or(Ms::ZERO),
            })
        })
        .collect();
    couples.sort_by_key(|couple| couple.female);
    couples.dedup_by_key(|couple| couple.female);
    couples
}

fn pregnancies(state: &GameState, residents: &[&Resident]) -> Vec<PregnancyStatus> {
    let mut list: Vec<PregnancyStatus> = residents
        .iter()
        .filter_map(|resident| {
            let pregnancy = resident.pregnancy()?;
            Some(PregnancyStatus {
                mother: resident.id(),
                remaining: pregnancy.due.checked_sub(state.time()).unwrap_or(Ms::ZERO),
            })
        })
        .collect();
    list.sort_by_key(|pregnancy| pregnancy.mother);
    list
}

fn place_limit(state: &GameState, registry: &Registry) -> Option<PlaceLimit> {
    if state.occupancy() < state.population_capacity() {
        return None;
    }
    let ceiling = registry.rules().max_population;
    Some(match ceiling {
        Some(max) if state.population_capacity() >= max => PlaceLimit::PopulationLimit,
        _ => PlaceLimit::ShelterFull,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::constants::TICK;
    use crate::model::Stage;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id};

    const DORMITORY: RoomId = RoomId(9);

    /// `test_minimal` with a dormitory holding nobody; residents 3 (female) and 4 (male).
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:dormitory"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        for resident in sim.state_mut().residents.values_mut() {
            resident.aptitudes.insert(id("test:charm"), 2);
            resident.sex = Sex::Female;
        }
        set_sex(&mut sim, 4, Sex::Male);
        sim
    }

    fn set_sex(sim: &mut Simulation, resident: u32, sex: Sex) {
        let state = sim.state_mut();
        state.residents.get_mut(&ResidentId(resident)).unwrap().sex = sex;
    }

    fn assign(sim: &mut Simulation, resident: u32) {
        sim.apply(Command::AssignResident {
            resident: ResidentId(resident),
            room: Some(DORMITORY),
        })
        .unwrap();
    }

    fn status(sim: &Simulation) -> CoupleStatus {
        couple_status(sim.state(), sim.registry(), DORMITORY).unwrap()
    }

    #[test]
    fn a_dormitory_says_why_nothing_happens() {
        let mut sim = sim();
        assert_eq!(status(&sim).blocker, Some(CourtshipBlocker::Empty));
        assign(&mut sim, 3);
        assert_eq!(status(&sim).blocker, Some(CourtshipBlocker::Alone));
        assign(&mut sim, 5);
        assert_eq!(status(&sim).blocker, Some(CourtshipBlocker::SameSex));
        assert_eq!(status(&sim).courtship, None);
        // A room that is not a dormitory has no status.
        assert_eq!(couple_status(sim.state(), sim.registry(), RoomId(1)), None);
    }

    #[test]
    fn a_courtship_shows_its_advance_and_the_time_left() {
        let mut sim = sim();
        assign(&mut sim, 3);
        assign(&mut sim, 4);
        // Charm 2 + 2: 20 + 4 × 6 = 44 bp/s.
        sim.advance(Ms::from_millis(100_000));
        let courtship = status(&sim).courtship.unwrap();
        // 44 × 100 000 = 4 400 000 of 10 000 000: 44 %; 5 600 000 / 44 = 127 272.7 ms.
        assert_eq!(courtship.percent, 44);
        assert_eq!(courtship.remaining, Some(Ms::from_millis(127_273)));
        assert_eq!(status(&sim).blocker, None);
    }

    #[test]
    fn a_couple_shows_its_bond_and_its_pregnancy() {
        let mut sim = sim();
        assign(&mut sim, 3);
        assign(&mut sim, 4);
        sim.advance(Ms::from_millis(228_000));
        let now = status(&sim);
        assert_eq!(now.courtship, None);
        assert_eq!(now.bonds.len(), 1);
        assert_eq!(now.bonds[0].female, ResidentId(3));
        assert_eq!(now.bonds[0].male, ResidentId(4));
        assert_eq!(now.pregnancies[0].mother, ResidentId(3));
        assert!(now.pregnancies[0].remaining > TICK);
        assert_eq!(now.blocker, Some(CourtshipBlocker::Taken));
        assert_eq!(now.place_limit, None);
    }

    #[test]
    fn relatives_and_a_full_shelter_are_told() {
        let mut sim = sim();
        assign(&mut sim, 3);
        assign(&mut sim, 4);
        let mother = (ResidentId(100), ResidentId(101));
        for resident in [3, 4] {
            let state = sim.state_mut();
            state
                .residents
                .get_mut(&ResidentId(resident))
                .unwrap()
                .parents = Some(mother);
        }
        assert_eq!(status(&sim).blocker, Some(CourtshipBlocker::Related));
        // A child is not an adult: one adult is left.
        let grows_at = Ms::from_millis(1_000_000);
        let child = sim.state_mut().residents.get_mut(&ResidentId(4)).unwrap();
        child.stage = Stage::Child { grows_at };
        assert_eq!(status(&sim).blocker, Some(CourtshipBlocker::Alone));
        // Places 14, residents 6: fill the shelter.
        sim.state_mut().cache.population_capacity = 6;
        assert_eq!(status(&sim).place_limit, Some(PlaceLimit::ShelterFull));
    }

    #[test]
    fn a_paused_courtship_keeps_its_advance() {
        let mut sim = sim();
        assign(&mut sim, 3);
        assign(&mut sim, 4);
        sim.advance(Ms::from_millis(100_000));
        let state = sim.state_mut();
        let room = state.rooms.get_mut(&DORMITORY).unwrap();
        room.powered = false;
        let now = status(&sim);
        assert_eq!(now.blocker, Some(CourtshipBlocker::Unpowered));
        assert_eq!(now.courtship.unwrap().percent, 44);
        assert_eq!(now.courtship.unwrap().remaining, None);
    }
}
