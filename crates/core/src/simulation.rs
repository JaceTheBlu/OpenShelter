//! `Simulation`: the entry point of the core (docs/ARCHITECTURE.md § 3.1).
//!
//! It owns the registry, the state, the random generator and the pending events, and
//! advances time by fixed steps of [`TICK`].

use std::collections::BTreeMap;
use std::mem;
use std::sync::Arc;

use crate::commands::{self, Command};
use crate::constants::{OFFLINE_STEP, TICK};
use crate::data::Registry;
use crate::error::{CommandError, DataError, DataErrorKind, SaveError};
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::offline::{OfflineReport, ReportBuilder};
use crate::rng::SimRng;
use crate::save::{PackRef, SAVE_VERSION, SaveFile};
use crate::state::GameState;
use crate::systems::steady::Steady;
use crate::systems::{self, TickContext};
use crate::units::Ms;

/// What is chosen when a game starts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewGameOptions {
    /// The mode (GAME_RULES § 12.5); `None`: the default mode.
    pub mode: Option<ContentId>,
    /// Name of the shelter (§ 14.1); `None`: one of the packs, chosen by the seed.
    pub name: Option<String>,
}

/// The name of a new shelter: `name` if given and valid, else the one of the packs that
/// `seed` points at (empty without any).
fn shelter_name(registry: &Registry, seed: u64, name: Option<&str>) -> Result<String, DataError> {
    let Some(name) = name else {
        return Ok(crate::queries::default_shelter_name(registry, seed).to_owned());
    };
    if crate::queries::is_valid_shelter_name(name) {
        return Ok(name.trim().to_owned());
    }
    Err(DataError {
        file: crate::data::PACKS_DIR.to_owned(),
        field: crate::data::WHOLE_FILE.to_owned(),
        kind: DataErrorKind::InvalidShelterName {
            name: name.to_owned(),
        },
    })
}

/// `mode` if the content defines it.
fn known_mode(
    registry: &Registry,
    mode: Option<ContentId>,
) -> Result<Option<ContentId>, DataError> {
    let Some(id) = mode else {
        return Ok(None);
    };
    let modes = registry.modes();
    if modes.is_some_and(|modes| modes.modes.iter().any(|known| known.id == id)) {
        return Ok(Some(id));
    }
    Err(DataError {
        file: crate::data::PACKS_DIR.to_owned(),
        field: crate::data::WHOLE_FILE.to_owned(),
        kind: DataErrorKind::UnknownReference {
            kind: "mode",
            id: id.to_string(),
        },
    })
}

/// A running game.
#[derive(Debug, Clone)]
pub struct Simulation {
    registry: Arc<Registry>,
    state: GameState,
    rng: SimRng,
    events: Vec<SimEvent>,
    /// Time received by [`Simulation::advance`] and not yet run (less than one step).
    accumulator: Ms,
}

impl Simulation {
    /// Starts a new game with the content of `registry` and the random seed `seed`: the
    /// entrance, the first elevator and `rules.starting_population` residents, in the mode of
    /// `options`.
    ///
    /// # Errors
    /// Returns a [`DataError`] if the content cannot start a game (no entrance room type) or does not define the mode.
    /// Loaded packs are already checked, so this does not happen with them.
    pub fn new_game(
        registry: Arc<Registry>,
        seed: u64,
        options: NewGameOptions,
    ) -> Result<Self, DataError> {
        let mut state = GameState::new(&registry)?;
        state.mode = known_mode(&registry, options.mode)?;
        state.shelter_name = shelter_name(&registry, seed, options.name.as_deref())?;
        let mut rng = SimRng::from_seed(seed);
        systems::resident_factory::populate(&mut state, &registry, &mut rng);
        // The rooms unlocked by the starting population are not announced (GAME_RULES § 7).
        state.announced_population = state.max_population_reached;
        Ok(Self {
            state,
            registry,
            rng,
            events: Vec::new(),
            accumulator: Ms::ZERO,
        })
    }

    /// Offline progression (GAME_RULES § 8): simulates `offline`, the real time away, capped
    /// at `rules.max_offline_hours`, without incident, raid, fight or rush, with automatic
    /// collections, and returns what happened.
    ///
    /// Steps of 100 ms until the game time is a multiple of 60 s, then coarse steps of 60 s
    /// ([`OFFLINE_STEP`]), then steps of 100 ms for the rest; less than a step is kept for
    /// the next [`Simulation::advance`]. The events of these steps are not kept (the report
    /// sums them up); events not yet read before the call are kept.
    pub fn catch_up(&mut self, offline: Ms) -> OfflineReport {
        let kept = Steady::new(&self.state, &self.registry);
        self.catch_up_with(offline, Some(kept))
    }

    /// [`Simulation::catch_up`] with the values `steady` keeps between the steps; `None`
    /// reads everything again at each step, with the same result (tested).
    fn catch_up_with(&mut self, offline: Ms, mut steady: Option<Steady>) -> OfflineReport {
        let duration = offline.min(self.registry.rules().max_offline);
        let mut report = ReportBuilder::start(&self.state, duration);
        let currency = self.registry.rules().currency.clone();
        let pending = mem::take(&mut self.events);
        let mut offline_xp = BTreeMap::new();
        let mut gains = BTreeMap::new();
        let mut remaining = duration;
        while remaining >= TICK {
            let aligned = self
                .state
                .time
                .as_millis()
                .is_multiple_of(OFFLINE_STEP.as_millis());
            let step = if aligned && remaining >= OFFLINE_STEP {
                OFFLINE_STEP
            } else {
                TICK
            };
            remaining -= step;
            let mut ctx = self.context();
            ctx.step = step;
            ctx.offline = true;
            ctx.offline_xp = Some(&mut offline_xp);
            ctx.offline_gains = Some(&mut gains);
            ctx.steady = steady.as_mut();
            systems::run_step(&mut ctx);
            if let Some(steady) = &mut steady {
                steady.observe(&self.events);
            }
            report.record(&self.events, &currency);
            self.events.clear();
        }
        for (room, xp) in offline_xp {
            // The level events go to `self.events`, dropped just below.
            systems::progression::grant_room_xp(
                &mut self.state,
                &self.registry,
                &mut self.events,
                room,
                xp,
            );
        }
        // The levels of the experience given now count too.
        systems::stats::count(&mut self.state, &self.registry, &self.events);
        systems::objectives::achievements(&mut self.context());
        self.accumulator += remaining;
        self.events = pending;
        report.finish(&self.state, &gains, &self.registry.rules().currency)
    }

    /// Resumes a saved game with the content of `registry`: the state and the random
    /// generator of `save`, the cache rebuilt. Time not yet run and pending events are not
    /// part of a save.
    ///
    /// # Errors
    /// [`SaveError::MissingPack`] if a pack of the save is not loaded,
    /// [`SaveError::PackVersionMismatch`] if it is loaded in another version. Packs loaded
    /// but absent from the save are accepted.
    pub fn from_save(registry: Arc<Registry>, save: SaveFile) -> Result<Self, SaveError> {
        for saved in &save.packs {
            let Some(loaded) = registry.packs().iter().find(|pack| pack.id == saved.id) else {
                return Err(SaveError::MissingPack {
                    id: saved.id.clone(),
                });
            };
            let loaded = loaded.version.to_string();
            if loaded != saved.version {
                return Err(SaveError::PackVersionMismatch {
                    id: saved.id.clone(),
                    saved: saved.version.clone(),
                    loaded,
                });
            }
        }
        let mut state = save.state;
        state.share_ids(&registry);
        state.rebuild_cache(&registry);
        Ok(Self {
            state,
            registry,
            rng: save.rng,
            events: Vec::new(),
            accumulator: Ms::ZERO,
        })
    }

    /// The game as a [`SaveFile`]: the loaded packs, the random generator and the state.
    #[must_use]
    pub fn to_save(&self) -> SaveFile {
        let packs = self
            .registry
            .packs()
            .iter()
            .map(|pack| PackRef {
                id: pack.id.clone(),
                version: pack.version.to_string(),
            })
            .collect();
        SaveFile {
            save_version: SAVE_VERSION,
            packs,
            rng: self.rng.clone(),
            state: self.state.clone(),
        }
    }

    /// Advances the game by `delta`: runs as many steps as fit, keeps the rest for later.
    pub fn advance(&mut self, delta: Ms) {
        self.accumulator += delta;
        while let Some(rest) = self.accumulator.checked_sub(TICK) {
            self.accumulator = rest;
            let mut ctx = self.context();
            systems::run_step(&mut ctx);
        }
    }

    /// Applies a command of the player; a refused command changes nothing.
    ///
    /// # Errors
    /// Returns the [`CommandError`] that explains why the command is refused.
    pub fn apply(&mut self, command: Command) -> Result<(), CommandError> {
        commands::validate(&command, &self.state, &self.registry)?;
        let first = self.events.len();
        let mut ctx = self.context();
        commands::execute(command, &mut ctx);
        let events = self.events.get(first..).unwrap_or_default();
        systems::stats::count(&mut self.state, &self.registry, events);
        Ok(())
    }

    /// Returns the events produced since the last call, and forgets them.
    pub fn drain_events(&mut self) -> Vec<SimEvent> {
        mem::take(&mut self.events)
    }

    /// State of the game, read-only.
    #[must_use]
    pub const fn state(&self) -> &GameState {
        &self.state
    }

    /// Loaded content.
    #[must_use]
    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    #[cfg(test)]
    pub(crate) fn registry_mut(&mut self) -> &mut Arc<Registry> {
        &mut self.registry
    }

    /// Random generator, read-only (its position is part of a saved game).
    #[must_use]
    pub const fn rng(&self) -> &SimRng {
        &self.rng
    }

    /// Borrows everything a system or a command needs.
    pub(crate) fn context(&mut self) -> TickContext<'_> {
        TickContext {
            state: &mut self.state,
            registry: &self.registry,
            rng: &mut self.rng,
            events: &mut self.events,
            step: TICK,
            offline: false,
            offline_xp: None,
            offline_gains: None,
            steady: None,
        }
    }
}

#[cfg(test)]
impl Simulation {
    /// Test only: [`Simulation::catch_up`] keeping nothing from one step to the next.
    pub(crate) fn catch_up_reading_every_step(&mut self, offline: Ms) -> OfflineReport {
        self.catch_up_with(offline, None)
    }

    /// Test only: the state, to set up a situation directly.
    pub(crate) const fn state_mut(&mut self) -> &mut GameState {
        &mut self.state
    }

    /// Test only: the rules of this game, changed (the registry is copied).
    pub(crate) fn rules_mut(&mut self) -> &mut crate::data::defs::RulesDef {
        Arc::make_mut(&mut self.registry).rules_mut()
    }

    /// Test only: plays on without `rules.recruitment`, hence without wanderers, so that a
    /// long test can count its residents.
    pub(crate) fn without_wanderers(&mut self) {
        self.rules_mut().recruitment = None;
    }

    /// Test only: runs one system on the current state.
    pub(crate) fn run_system(&mut self, system: fn(&mut TickContext<'_>)) {
        let mut ctx = self.context();
        system(&mut ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::ContentId;
    use crate::test_support::{fixture_sim, id, units};

    fn adjust(resource: &str, amount: i64) -> Command {
        Command::TestAdjustStock {
            resource: ContentId::parse(resource).unwrap(),
            amount: units(amount),
        }
    }

    #[test]
    fn advance_runs_whole_steps_and_keeps_the_rest() {
        let mut sim = fixture_sim("valid_single");
        // 250 ms = 2 steps of 100 ms + 50 ms kept.
        sim.advance(Ms::from_millis(250));
        assert_eq!(sim.state().time(), Ms::from_millis(200));
        assert_eq!(sim.accumulator, Ms::from_millis(50));
        // 50 + 50 = 100 ms: one more step, nothing kept.
        sim.advance(Ms::from_millis(50));
        assert_eq!(sim.state().time(), Ms::from_millis(300));
        assert_eq!(sim.accumulator, Ms::ZERO);
    }

    #[test]
    fn advance_by_less_than_a_step_runs_nothing() {
        let mut sim = fixture_sim("valid_single");
        sim.advance(Ms::from_millis(99));
        assert_eq!(sim.state().time(), Ms::ZERO);
    }

    #[test]
    fn valid_command_changes_the_state_and_produces_an_event() {
        let mut sim = fixture_sim("valid_single");
        sim.apply(adjust("test:food", 5)).unwrap();
        assert_eq!(sim.state().stock(&id("test:food")), units(25));
        let events = sim.drain_events();
        assert_eq!(
            events,
            [SimEvent::TestStockAdjusted {
                resource: id("test:food"),
                amount: units(5)
            }]
        );
        assert_eq!(sim.drain_events(), Vec::new());
    }

    #[test]
    fn refused_command_changes_nothing() {
        let mut sim = fixture_sim("valid_single");
        sim.advance(Ms::from_millis(1_000));
        let before = sim.state().hash();
        let error = sim.apply(adjust("test:gold", 5)).unwrap_err();
        assert_eq!(
            error,
            CommandError::UnknownResource {
                resource: id("test:gold")
            }
        );
        assert_eq!(error.code(), "unknown_resource");
        assert_eq!(sim.state().hash(), before);
        assert_eq!(sim.drain_events(), Vec::new());
    }

    #[test]
    fn same_seed_gives_the_same_generator() {
        let a = fixture_sim("valid_single");
        let b = fixture_sim("valid_single");
        assert_eq!(a.rng(), b.rng());
        assert_eq!(a.registry().rules(), b.registry().rules());
    }
}
