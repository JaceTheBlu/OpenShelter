//! Queries that only serve the display: what can be built and where, bars, previews
//! (docs/ARCHITECTURE.md § 3.10 and § 6, « Manques pour l'interface »).
//!
//! Each one reuses the function of the rule it shows, so a rule stays in one place.

use crate::commands::{
    assign_resident, build_elevator, build_room, collect, revive_resident, swap_resident,
    use_antirad, use_medkit,
};
use crate::data::Registry;
use crate::data::defs::{ItemKind, RarityDef, RoomCategory};
use crate::ids::{ContentId, ItemId, ResidentId, RoomId};
use crate::model::{Cell, RoomState};
use crate::state::{GameState, refresh_gear};
use crate::systems::production::{self, Pause};
use crate::systems::{health, incidents, morale, raids, steady, training};
use crate::units::{Bp, Milli, Ms};

/// What the build menu shows for one room type or for the elevator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildOptions {
    /// Cost of the next one (GAME_RULES § 1.4).
    pub cost: Milli,
    /// The type is unlocked (GAME_RULES § 7); always true for the elevator.
    pub unlocked: bool,
    /// The player has at least `cost`.
    pub affordable: bool,
    /// Cells where the build would be accepted now (leftmost cell of the module), all the
    /// conditions of GAME_RULES § 1.2 included: empty if the type is locked, cannot be paid
    /// or cannot be built by the player.
    pub cells: Vec<Cell>,
}

/// What the next collection of a production room gives (GAME_RULES § 4.2 and § 4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectPreview {
    /// Resource produced.
    pub resource: ContentId,
    /// Quantity produced: `output(level) × modules` (before the storage limit).
    pub amount: Milli,
    /// Bonus currency that the draw may give: `bonus_cells(level)`.
    pub bonus: Milli,
    /// Chance of the bonus with the residents present now.
    pub bonus_chance: Bp,
    /// The other resources of the same collection, each with its quantity.
    pub extras: Vec<(ContentId, Milli)>,
}

/// Effective aptitudes `resident` would have with `item` in the slot of its kind, by
/// aptitude identifier, to compare before equipping (GAME_RULES § 10.3). `None` for an
/// unknown resident or item, an item that cannot be equipped, or packs without aptitudes.
#[must_use]
pub fn equip_preview(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    item: ItemId,
) -> Option<Vec<(ContentId, u32)>> {
    let bounds = registry.aptitude_bounds()?;
    let kind = registry.item(state.item(item)?.def())?.kind();
    let mut preview = state.resident(resident)?.clone();
    match kind {
        ItemKind::Weapon => preview.weapon = Some(item),
        ItemKind::Outfit => preview.outfit = Some(item),
        // A pet changes no aptitude: its preview lets the interface list who can have it.
        ItemKind::Pet => preview.pet = Some(item),
        ItemKind::Junk => return None,
    }
    refresh_gear(&state.items, registry, &mut preview);
    Some(
        registry
            .aptitudes()
            .map(|a| (a.id.clone(), preview.effective_aptitude(&a.id, bounds)))
            .collect(),
    )
}

/// State of the cycle of a production room, as shown to the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleStatus {
    /// The cycle advances.
    Running,
    /// The production waits for the collection.
    Ready,
    /// Paused: no resident in the room.
    NoResident,
    /// Paused: the room is disabled by a power shortage.
    Unpowered,
    /// Paused: an incident that blocks the production is in progress.
    Incident,
}

impl CycleStatus {
    /// Stable `snake_case` name, used by the bridge.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Ready => "ready",
            Self::NoResident => "no_resident",
            Self::Unpowered => "unpowered",
            Self::Incident => "incident",
        }
    }
}

/// How a resident fits the work of a room: what the interface highlights next to a resident
/// shown with a room (docs/ROADMAP.md T1.30).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AptitudeFit {
    /// Main aptitude of the room type (GAME_RULES § 4.1); `None` for a room without one.
    pub aptitude: Option<ContentId>,
    /// Effective value of the resident for `aptitude` (GAME_RULES § 3.1); `None` without
    /// aptitude.
    pub value: Option<u32>,
    /// `aptitude` is the best aptitude of the resident, ties included: working there gives
    /// the + 20 of the morale target (GAME_RULES § 3.4). `false` without aptitude.
    pub best: bool,
}

/// How `resident` fits the work of `room` (whether it is assigned there or not). `None` for
/// an unknown resident or room.
#[must_use]
pub fn aptitude_fit(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    room: RoomId,
) -> Option<AptitudeFit> {
    let person = state.resident(resident)?;
    let def = registry.room(state.room(room)?.def())?;
    let Some(aptitude) = def.aptitude.clone() else {
        return Some(AptitudeFit {
            aptitude: None,
            value: None,
            best: false,
        });
    };
    let value = crate::queries::effective_aptitude(state, registry, resident, &aptitude);
    let best = morale::is_best_aptitude(registry, person, &aptitude);
    Some(AptitudeFit {
        aptitude: Some(aptitude),
        value,
        best,
    })
}

/// A room where a resident can be assigned now, as the list of the residents offers it
/// (docs/ROADMAP.md T1.31).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentOption {
    /// Room.
    pub room: RoomId,
    /// Fit of the resident for the room ([`aptitude_fit`]).
    pub fit: AptitudeFit,
    /// Residents in the room now.
    pub residents: u32,
    /// Capacity of the room (GAME_RULES § 3.3); an incident lets residents in beyond it
    /// (§ 6.2).
    pub capacity: u32,
}

/// Rooms where `AssignResident` of `resident` would be accepted now, but its own room: best
/// fit first (highest effective value of the aptitude of the room, a room without aptitude
/// last), then the best aptitude of the resident first, then by identifier. Empty for an
/// unknown resident.
#[must_use]
pub fn assignment_options(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Vec<AssignmentOption> {
    let Some(person) = state.resident(resident) else {
        return Vec::new();
    };
    let mut options: Vec<AssignmentOption> = state
        .rooms
        .values()
        .filter(|room| Some(room.id) != person.room())
        .filter(|room| assign_resident::validate(state, registry, resident, Some(room.id)).is_ok())
        .filter_map(|room| {
            Some(AssignmentOption {
                room: room.id,
                fit: aptitude_fit(state, registry, resident, room.id)?,
                residents: u32::try_from(room.residents().len()).unwrap_or(u32::MAX),
                capacity: crate::queries::room_capacity(state, registry, room.id)?,
            })
        })
        .collect();
    options.sort_by(|a, b| {
        let value = |option: &AssignmentOption| option.fit.value.map_or(-1, i64::from);
        value(b)
            .cmp(&value(a))
            .then(b.fit.best.cmp(&a.fit.best))
            .then(a.room.cmp(&b.room))
    });
    options
}

/// What a drop of a resident on a full room would do (GAME_RULES § 3.3, « Échange »): who
/// would leave the room and where it would go (docs/ROADMAP.md T1.32).
pub type SwapPreview = swap_resident::Swap;

/// The swap that `SwapResident` of `resident` into `room` would make now, or `None` if the
/// command would be refused (no swap: free place, same room, unknown resident or room…).
#[must_use]
pub fn swap_preview(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    room: RoomId,
) -> Option<SwapPreview> {
    swap_resident::plan(state, registry, resident, room).ok()
}

/// True if the player can build rooms of type `def`: every type but the entrance, which is
/// created with the game (`not_buildable`). `None` for an unknown room type.
#[must_use]
pub fn is_room_buildable(registry: &Registry, def: &ContentId) -> Option<bool> {
    Some(registry.room(def)?.category != RoomCategory::Entrance)
}

/// Build options of room type `def`: cost, unlocking, and the cells where `BuildRoom` would
/// be accepted now (the same checks as the command). `None` for an unknown room type.
#[must_use]
pub fn room_build_options(
    state: &GameState,
    registry: &Registry,
    def: &ContentId,
) -> Option<BuildOptions> {
    let cost = super::build_cost(state, registry, def)?;
    let unlocked = super::is_room_unlocked(state, registry, def)?;
    let cells = super::room_placements(state)
        .into_iter()
        .filter(|cell| build_room::validate(state, registry, def, cell.column, cell.floor).is_ok())
        .collect();
    Some(BuildOptions {
        cost,
        unlocked,
        affordable: super::check_currency(state, registry, cost).is_ok(),
        cells,
    })
}

/// Build options of an elevator: cost and the cells where `BuildElevator` would be accepted
/// now (the same checks as the command).
#[must_use]
pub fn elevator_build_options(state: &GameState, registry: &Registry) -> BuildOptions {
    let cost = super::elevator_cost(registry);
    let cells = super::elevator_placements(state)
        .into_iter()
        .filter(|cell| build_elevator::validate(state, registry, cell.column, cell.floor).is_ok())
        .collect();
    BuildOptions {
        cost,
        unlocked: true,
        affordable: super::check_currency(state, registry, cost).is_ok(),
        cells,
    }
}

/// Effective maximum health of `resident` (GAME_RULES § 3.5): `max_health − radiation`.
/// `None` for an unknown resident.
#[must_use]
pub fn resident_max_health(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Option<Milli> {
    Some(health::effective_max_health(
        registry,
        state.resident(resident)?,
    ))
}

/// Rarity of `resident`, the default one if it has none (GAME_RULES § 9.2). `None` for an
/// unknown resident or without `rarities.json`.
#[must_use]
pub fn resident_rarity<'a>(
    state: &GameState,
    registry: &'a Registry,
    resident: ResidentId,
) -> Option<&'a RarityDef> {
    state
        .resident(resident)?
        .rarity()
        .and_then(|id| registry.rarity(id))
        .or_else(|| registry.default_rarity())
}

/// Price to revive the fallen `resident` (GAME_RULES § 9.8). `None` for a resident who is
/// not fallen or without `rules.revive`.
#[must_use]
pub fn revive_cost(state: &GameState, registry: &Registry, resident: ResidentId) -> Option<Milli> {
    let revive = registry.rules().revive.as_ref()?;
    let fallen = state.fallen_resident(resident)?;
    Some(revive_resident::cost_of(revive, fallen))
}

/// Health a medkit would give `resident` now, 0 at full health (GAME_RULES § 9.7). `None`
/// for an unknown resident or without `rules.healing`. The stock is not checked.
#[must_use]
pub fn medkit_preview(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Option<Milli> {
    let (person, healing) = use_medkit::patient(state, registry, resident).ok()?;
    Some(use_medkit::healed_by(registry, healing, person))
}

/// Radiation an anti-rad would remove from `resident` now (GAME_RULES § 9.7). `None` for an
/// unknown resident or without `rules.healing`. The stock is not checked.
#[must_use]
pub fn antirad_preview(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Option<Milli> {
    let (person, healing) = use_medkit::patient(state, registry, resident).ok()?;
    Some(use_antirad::removed_by(registry, healing, person))
}

/// Training of a resident (GAME_RULES § 9.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainingStatus {
    /// Aptitude trained by its room.
    pub aptitude: ContentId,
    /// Base value of the resident.
    pub value: u32,
    /// Time before the next point, with the current morale and room level; `None` at the
    /// highest value or while the room is disabled or in an incident.
    pub remaining: Option<Ms>,
}

/// Training of `resident`; `None` for an unknown resident or outside a training room.
#[must_use]
pub fn training_status(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Option<TrainingStatus> {
    let person = state.resident(resident)?;
    let lesson = training::lesson(state, registry, person.room()?)?;
    let (value, grows) = training::trainable_value(registry, person, lesson.aptitude)?;
    let remaining = (grows && lesson.active).then(|| {
        let duration = training::lesson_duration(lesson.time_per_point, value, person);
        duration
            .checked_sub(person.training_elapsed())
            .unwrap_or(Ms::ZERO)
    });
    Some(TrainingStatus {
        aptitude: lesson.aptitude.clone(),
        value,
        remaining,
    })
}

/// Experience of a resident toward its next level (GAME_RULES § 9.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XpProgress {
    /// Current level.
    pub level: u8,
    /// Total experience.
    pub xp: u32,
    /// Total experience of the current level.
    pub current: u32,
    /// Total experience of the next level; `None` at the highest one.
    pub next: Option<u32>,
}

/// Experience of `resident` and the thresholds of its level. `None` for an unknown resident
/// or without `rules.progression`.
#[must_use]
pub fn xp_progress(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
) -> Option<XpProgress> {
    let person = state.resident(resident)?;
    let progression = registry.rules().progression.as_ref()?;
    let level = person.level();
    Some(XpProgress {
        level,
        xp: person.xp(),
        current: progression.threshold(level)?,
        next: level
            .checked_add(1)
            .and_then(|next| progression.threshold(next)),
    })
}

/// Health of the incident of `room` when it started (GAME_RULES § 6.2): `health × modules`
/// of its room, or of the entrance for raiders (their health is kept from room to room,
/// § 6.3). `None` if `room` has no incident.
#[must_use]
pub fn incident_max_health(state: &GameState, registry: &Registry, room: RoomId) -> Option<Milli> {
    let incident = state.incident(room)?;
    let def = registry.incident(incident.def())?;
    let start_room = if incident.raid().is_some() {
        raids::entrance(state, registry)?
    } else {
        room
    };
    Some(incidents::start_health(
        def,
        state.room(start_room)?.modules(),
    ))
}

/// Health of the door of the entrance at the start of a raid (GAME_RULES § 6.3 and
/// § 12.7).
#[must_use]
pub fn door_max_health(state: &GameState, registry: &Registry) -> Milli {
    raids::door_health(state, registry)
}

/// What the next collection of `room` gives, with the residents present now. `None` for
/// an unknown room or one without production.
#[must_use]
pub fn collect_preview(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Option<CollectPreview> {
    let instance = state.room(room)?;
    let production = registry.room(instance.def())?.production.as_ref()?;
    let level = instance.level();
    let output = production.output.get(level).copied().unwrap_or_default();
    Some(CollectPreview {
        resource: production.resource.clone(),
        amount: output * i64::from(instance.modules()),
        bonus: production
            .bonus_cells
            .get(level)
            .copied()
            .unwrap_or_default(),
        bonus_chance: collect::bonus_chance(state, registry, room),
        extras: steady::extra_quantities(production, level, i64::from(instance.modules())),
    })
}

/// State of the cycle of `room`: ready, paused (and why) or running. `None` for an unknown
/// room or one without production or recruitment.
#[must_use]
pub fn cycle_status(state: &GameState, registry: &Registry, room: RoomId) -> Option<CycleStatus> {
    let instance = state.room(room)?;
    let def = registry.room(instance.def())?;
    if def.production.is_none() && def.recruitment.is_none() {
        return None;
    }
    if instance.state() == RoomState::Ready {
        return Some(CycleStatus::Ready);
    }
    Some(match production::pause(state, registry, instance) {
        None => CycleStatus::Running,
        Some(Pause::NoResident) => CycleStatus::NoResident,
        Some(Pause::Unpowered) => CycleStatus::Unpowered,
        Some(Pause::Incident) => CycleStatus::Incident,
    })
}

/// Duration of a cycle of `room` if `resident` joined its residents (GAME_RULES § 4.1): the
/// effect of an assignment, before it is made. A resident already in the room counts once.
/// The capacity is not checked. `None` for an unknown room or resident, or a room without
/// production.
#[must_use]
pub fn cycle_preview(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    resident: ResidentId,
) -> Option<Ms> {
    let instance = state.room(room)?;
    state.resident(resident)?;
    let mut residents = instance.residents().clone();
    residents.insert(resident);
    production::cycle_with(state, registry, instance, residents.into_iter())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_registry, fixture_sim, id, units};

    /// New game of `test_minimal` with a generator (room 9) right of the first elevator.
    fn with_generator() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim
    }

    fn assign(sim: &mut Simulation, resident: u32, room: u32) {
        sim.apply(Command::AssignResident {
            resident: ResidentId(resident),
            room: Some(RoomId(room)),
        })
        .unwrap();
    }

    /// Gives resident 3 every aptitude at 1 but the ones of `values`.
    fn set_aptitudes(sim: &mut Simulation, values: &[(&str, u32)]) {
        let aptitudes: Vec<_> = sim.registry().aptitudes().map(|a| a.id.clone()).collect();
        let resident = sim.state_mut().residents.get_mut(&ResidentId(3)).unwrap();
        for aptitude in aptitudes {
            resident.aptitudes.insert(aptitude, 1);
        }
        for (aptitude, value) in values {
            resident.aptitudes.insert(id(aptitude), *value);
        }
    }

    #[test]
    fn aptitude_fit_gives_the_aptitude_of_the_room_and_the_value() {
        let mut sim = with_generator();
        // The generator works with vigor; vigor 4 is the best aptitude.
        set_aptitudes(&mut sim, &[("test:vigor", 4), ("test:dexterity", 2)]);
        let fit = aptitude_fit(sim.state(), sim.registry(), ResidentId(3), RoomId(9)).unwrap();
        assert_eq!(fit.aptitude, Some(id("test:vigor")));
        assert_eq!(fit.value, Some(4));
        assert!(fit.best);
        // A tie still counts as the best aptitude (GAME_RULES § 3.4).
        set_aptitudes(&mut sim, &[("test:vigor", 4), ("test:dexterity", 4)]);
        let fit = aptitude_fit(sim.state(), sim.registry(), ResidentId(3), RoomId(9)).unwrap();
        assert!(fit.best);
        // Dexterity 5 is above: not the best any more. Not assigned there: same answer.
        set_aptitudes(&mut sim, &[("test:vigor", 4), ("test:dexterity", 5)]);
        let fit = aptitude_fit(sim.state(), sim.registry(), ResidentId(3), RoomId(9)).unwrap();
        assert_eq!(fit.value, Some(4));
        assert!(!fit.best);
    }

    #[test]
    fn aptitude_fit_of_a_room_without_aptitude_or_unknown() {
        let sim = with_generator();
        // The entrance (room 1) has no aptitude.
        let fit = aptitude_fit(sim.state(), sim.registry(), ResidentId(3), RoomId(1)).unwrap();
        assert_eq!(
            fit,
            AptitudeFit {
                aptitude: None,
                value: None,
                best: false
            }
        );
        assert_eq!(
            aptitude_fit(sim.state(), sim.registry(), ResidentId(99), RoomId(9)),
            None
        );
        assert_eq!(
            aptitude_fit(sim.state(), sim.registry(), ResidentId(3), RoomId(99)),
            None
        );
    }

    #[test]
    fn assignment_options_list_the_rooms_with_a_place_best_fit_first() {
        let mut sim = with_generator(); // room 9: vigor, 2 places
        sim.apply(Command::BuildRoom {
            def: id("test:kitchen"),
            floor: 0,
            column: 7,
        })
        .unwrap(); // room 10: dexterity, 2 places
        set_aptitudes(&mut sim, &[("test:vigor", 2), ("test:dexterity", 5)]);
        let options = assignment_options(sim.state(), sim.registry(), ResidentId(3));
        let rooms: Vec<_> = options.iter().map(|option| option.room).collect();
        // Kitchen (dexterity 5), generator (vigor 2), then the entrance (no aptitude).
        assert_eq!(rooms, [RoomId(10), RoomId(9), RoomId(1)]);
        assert_eq!(options[0].fit.value, Some(5));
        assert!(options[0].fit.best);
        assert_eq!((options[0].residents, options[0].capacity), (0, 2));
        // In the kitchen, it is not offered the kitchen any more.
        assign(&mut sim, 3, 10);
        let options = assignment_options(sim.state(), sim.registry(), ResidentId(3));
        let rooms: Vec<_> = options.iter().map(|option| option.room).collect();
        assert_eq!(rooms, [RoomId(9), RoomId(1)]);
        // A full room is not offered.
        assign(&mut sim, 4, 9);
        assign(&mut sim, 5, 9);
        let options = assignment_options(sim.state(), sim.registry(), ResidentId(3));
        let rooms: Vec<_> = options.iter().map(|option| option.room).collect();
        assert_eq!(rooms, [RoomId(1)]);
        assert_eq!(
            assignment_options(sim.state(), sim.registry(), ResidentId(99)),
            []
        );
    }

    #[test]
    fn swap_preview_names_the_resident_who_would_leave() {
        let mut sim = with_generator(); // room 9: vigor, 2 places
        let aptitudes: Vec<_> = sim.registry().aptitudes().map(|a| a.id.clone()).collect();
        for (resident, vigor) in [(3, 4), (4, 1), (5, 6)] {
            let person = sim
                .state_mut()
                .residents
                .get_mut(&ResidentId(resident))
                .unwrap();
            for aptitude in &aptitudes {
                person.aptitudes.insert(aptitude.clone(), 1);
            }
            person.aptitudes.insert(id("test:vigor"), vigor);
        }
        // A free place: no swap.
        assign(&mut sim, 3, 9);
        assert_eq!(
            swap_preview(sim.state(), sim.registry(), ResidentId(5), RoomId(9)),
            None
        );
        assign(&mut sim, 4, 9);
        let before = sim.state().hash();
        // Resident 4 (vigor 1) would leave for the entrance (resident 5 has no room).
        assert_eq!(
            swap_preview(sim.state(), sim.registry(), ResidentId(5), RoomId(9)),
            Some(SwapPreview {
                evicted: ResidentId(4),
                destination: None
            })
        );
        assert_eq!(sim.state().hash(), before);
    }

    #[test]
    fn only_the_entrance_cannot_be_built() {
        let registry = fixture_registry("test_minimal");
        assert_eq!(
            is_room_buildable(&registry, &id("test:entrance")),
            Some(false)
        );
        assert_eq!(
            is_room_buildable(&registry, &id("test:generator")),
            Some(true)
        );
        assert_eq!(is_room_buildable(&registry, &id("test:castle")), None);
    }

    #[test]
    fn build_options_list_the_cells_where_the_command_passes() {
        let sim = fixture_sim("test_minimal");
        let generator = room_build_options(sim.state(), sim.registry(), &id("test:generator"));
        // 1 000 cells, a generator costs 100: right of the first elevator only.
        assert_eq!(
            generator,
            Some(BuildOptions {
                cost: units(100),
                unlocked: true,
                affordable: true,
                cells: vec![Cell::new(4, 0)],
            })
        );
        // Storage: locked until a population of 10 (6 reached), so no cell.
        let storage = room_build_options(sim.state(), sim.registry(), &id("test:storage")).unwrap();
        assert!(!storage.unlocked);
        assert_eq!(storage.cells, Vec::<Cell>::new());
        // The entrance is not buildable: no cell either.
        let entrance =
            room_build_options(sim.state(), sim.registry(), &id("test:entrance")).unwrap();
        assert_eq!(entrance.cells, Vec::<Cell>::new());
        assert_eq!(
            room_build_options(sim.state(), sim.registry(), &id("test:castle")),
            None
        );
    }

    #[test]
    fn build_options_are_empty_when_the_player_cannot_pay() {
        let mut sim = fixture_sim("test_minimal");
        // 1 000 − 950 = 50 cells left: an elevator (50) is affordable, a generator (100) not.
        sim.apply(Command::TestAdjustStock {
            resource: id("test:cells"),
            amount: units(-950),
        })
        .unwrap();
        let generator =
            room_build_options(sim.state(), sim.registry(), &id("test:generator")).unwrap();
        assert!(!generator.affordable);
        assert_eq!(generator.cells, Vec::<Cell>::new());
        let elevator = elevator_build_options(sim.state(), sim.registry());
        assert_eq!(elevator.cost, units(50));
        assert!(elevator.affordable && elevator.unlocked);
        assert_eq!(elevator.cells, [Cell::new(4, 0), Cell::new(3, 1)]);
    }

    #[test]
    fn resident_max_health_is_lowered_by_the_radiation() {
        let mut sim = fixture_sim("test_minimal");
        // base_max_health 100 − 30 radiation = 70.
        sim.state_mut()
            .residents
            .get_mut(&ResidentId(3))
            .unwrap()
            .radiation = units(30);
        assert_eq!(
            resident_max_health(sim.state(), sim.registry(), ResidentId(3)),
            Some(units(70))
        );
        assert_eq!(
            resident_max_health(sim.state(), sim.registry(), ResidentId(99)),
            None
        );
    }

    #[test]
    fn incident_max_health_is_the_health_times_the_modules() {
        let mut sim = with_generator();
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 7,
        })
        .unwrap();
        // Merged generator of 2 modules (room 9); fire: 60 × 2 = 120.
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        assert_eq!(
            incident_max_health(sim.state(), sim.registry(), RoomId(9)),
            Some(units(120))
        );
        // Raiders: 150 × 1 module of the entrance; the door: door_health 300.
        sim.apply(Command::TestStartIncident {
            room: RoomId(1),
            incident: id("test:raiders"),
        })
        .unwrap();
        assert_eq!(
            incident_max_health(sim.state(), sim.registry(), RoomId(1)),
            Some(units(150))
        );
        assert_eq!(door_max_health(sim.state(), sim.registry()), units(300));
        assert_eq!(
            incident_max_health(sim.state(), sim.registry(), RoomId(2)),
            None
        );
    }

    #[test]
    fn collect_preview_gives_the_output_and_the_bonus_chance() {
        let mut sim = with_generator();
        for resident in [3, 4] {
            let fortune = &mut sim
                .state_mut()
                .residents
                .get_mut(&ResidentId(resident))
                .unwrap()
                .aptitudes;
            fortune.insert(id("test:fortune"), 3);
        }
        assign(&mut sim, 3, 9);
        assign(&mut sim, 4, 9);
        // Level 1: 10 × 1 module; bonus 5; chance (3 + 3) × 100 / 2 = 300 bp.
        let preview = collect_preview(sim.state(), sim.registry(), RoomId(9)).unwrap();
        assert_eq!(preview.resource, id("test:power"));
        assert_eq!(preview.amount, units(10));
        assert_eq!(preview.bonus, units(5));
        assert_eq!(preview.bonus_chance, Bp::from_bp(300));
        assert_eq!(
            collect_preview(sim.state(), sim.registry(), RoomId(1)),
            None
        );
    }

    #[test]
    fn cycle_status_tells_why_a_cycle_is_paused() {
        let mut sim = with_generator();
        let status = |sim: &Simulation| cycle_status(sim.state(), sim.registry(), RoomId(9));
        assert_eq!(status(&sim), Some(CycleStatus::NoResident));
        assign(&mut sim, 3, 9);
        assert_eq!(status(&sim), Some(CycleStatus::Running));
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().powered = false;
        assert_eq!(status(&sim), Some(CycleStatus::Unpowered));
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().powered = true;
        sim.apply(Command::TestStartIncident {
            room: RoomId(9),
            incident: id("test:fire"),
        })
        .unwrap();
        assert_eq!(status(&sim), Some(CycleStatus::Incident));
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Ready;
        assert_eq!(status(&sim), Some(CycleStatus::Ready));
        assert_eq!(cycle_status(sim.state(), sim.registry(), RoomId(1)), None);
        assert_eq!(CycleStatus::NoResident.name(), "no_resident");
    }

    #[test]
    fn cycle_preview_counts_the_new_resident() {
        let mut sim = with_generator();
        for (resident, vigor) in [(3, 3), (4, 5)] {
            let state = sim.state_mut();
            let entry = state.residents.get_mut(&ResidentId(resident)).unwrap();
            entry.aptitudes.insert(id("test:vigor"), vigor);
            entry.morale = 50;
        }
        // Alone, resident 3: 30 000 × 100 / (100 + 3 × 10 × 7 500 / 10 000 = 22) = 24 591
        // (rounded up).
        let preview = |sim: &Simulation, resident| {
            cycle_preview(sim.state(), sim.registry(), RoomId(9), ResidentId(resident))
        };
        assert_eq!(preview(&sim, 3), Some(Ms::from_millis(24_591)));
        assign(&mut sim, 3, 9);
        // Already in the room: counted once.
        assert_eq!(preview(&sim, 3), Some(Ms::from_millis(24_591)));
        // With resident 4: 30 000 × 100 / (100 + 8 × 10 × 7 500 / 10 000 = 60) = 18 750.
        assert_eq!(preview(&sim, 4), Some(Ms::from_millis(18_750)));
        assert_eq!(preview(&sim, 99), None);
        assert_eq!(
            cycle_preview(sim.state(), sim.registry(), RoomId(1), ResidentId(3)),
            None
        );
    }

    #[test]
    fn registry_gives_the_pack_directory_and_the_texts_of_a_language() {
        let registry = fixture_registry("test_minimal");
        assert_eq!(registry.packs()[0].dir, "test");
        let texts: Vec<(&str, &str)> = registry.texts("en").collect();
        assert!(texts.contains(&("resource.food.name", "Food")));
        assert!(texts.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert_eq!(registry.texts("xx").count(), 0);
    }
}
