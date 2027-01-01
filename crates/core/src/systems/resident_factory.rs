//! Creation of new residents (GAME_RULES § 3.2, § 9.0 for the arrivals, § 9.2 for the
//! rarities).

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::data::defs::LegendDef;
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId};
use crate::model::{AptitudeValues, ArrivalSource, Gear, Look, Resident, Sex, Stage};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::systems::legends;
use crate::units::{Milli, Ms};

/// Lowest base value of an aptitude without rarities (GAME_RULES § 3.2).
const COMMON_APTITUDE_MIN: u32 = 1;
/// Highest base value of an aptitude without rarities (GAME_RULES § 3.2).
const COMMON_APTITUDE_MAX: u32 = 3;
/// Level of a new resident (GAME_RULES § 3.2).
const STARTING_LEVEL: u8 = 1;
/// Morale of a new resident (GAME_RULES § 3.2).
const STARTING_MORALE: u8 = 50;
/// Sexes, in the order of the 50/50 draw.
const SEXES: [Sex; 2] = [Sex::Female, Sex::Male];

/// Creates `rules.starting_population` residents, all waiting in the entrance.
pub(crate) fn populate(state: &mut GameState, registry: &Registry, rng: &mut SimRng) {
    for _ in 0..registry.rules().starting_population {
        // No draw of rarity: the starting population has the default one (§ 9.2).
        create(state, registry, rng, None, None);
    }
}

/// Brings a new resident in (GAME_RULES § 9.0): without a free place nothing happens and
/// nothing is drawn; otherwise the resident waits at the entrance and `ResidentArrived` is
/// emitted. The highest population reached follows.
///
/// `rarity` is fixed by the source, drawn beforehand with [`pick_rarity`] when it is random.
/// `last_name` is given for a child, who takes its mother's; `None` draws it.
pub(crate) fn arrive(
    state: &mut GameState,
    registry: &Registry,
    rng: &mut SimRng,
    events: &mut Vec<SimEvent>,
    source: ArrivalSource,
    rarity: Option<ContentId>,
    last_name: Option<String>,
) -> Option<ResidentId> {
    if state.population() >= state.population_capacity() {
        return None;
    }
    let resident = create(state, registry, rng, rarity, last_name);
    events.push(SimEvent::ResidentArrived { resident, source });
    Some(resident)
}

/// Draws a rarity from `weights`, the rarities taken by increasing rank (GAME_RULES § 9.2).
/// `None`, without a draw, if no rarity of the packs has a weight.
pub(crate) fn pick_rarity(
    registry: &Registry,
    rng: &mut SimRng,
    weights: &BTreeMap<ContentId, u32>,
) -> Option<ContentId> {
    let (ids, weights): (Vec<&ContentId>, Vec<u32>) = registry
        .rarities()
        .map(|def| (&def.id, weights.get(&def.id).copied().unwrap_or(0)))
        .unzip();
    let index = rng.pick_weighted(&weights)?;
    ids.get(index).map(|id| (*id).clone())
}

/// Creates one resident of `rarity` and adds it to the shelter.
///
/// Draws, in this order: the sex (50/50), the first name in the list of that sex, the last
/// name (unless `last_name` gives it), then each aptitude in identifier order, uniformly in the range of the rarity (the
/// default one for `None`), or between 1 and 3 without rarities, kept within the bounds of
/// `aptitudes.json`. An empty name list gives an empty name.
fn create(
    state: &mut GameState,
    registry: &Registry,
    rng: &mut SimRng,
    rarity: Option<ContentId>,
    last_name: Option<String>,
) -> ResidentId {
    let sex = rng.pick(&SEXES).copied().unwrap_or(Sex::Female);
    let names = registry.names();
    let first_names = match sex {
        Sex::Female => &names.female,
        Sex::Male => &names.male,
    };
    let first_name = rng.pick(first_names).cloned().unwrap_or_default();
    let last_name = last_name.unwrap_or_else(|| rng.pick(&names.last).cloned().unwrap_or_default());
    let (min, max) = rarity
        .as_ref()
        .and_then(|id| registry.rarity(id))
        .or_else(|| registry.default_rarity())
        .map_or((COMMON_APTITUDE_MIN, COMMON_APTITUDE_MAX), |def| {
            (def.aptitude_min, def.aptitude_max)
        });
    let (low, high) = registry.aptitude_bounds().map_or((min, max), |bounds| {
        let low = min.max(bounds.base_min);
        (low, max.min(bounds.base_max).max(low))
    });
    let aptitudes: AptitudeValues = registry
        .aptitudes()
        .map(|aptitude| (aptitude.id.clone(), draw(rng, low, high)))
        .collect();
    let mut resident = newcomer(state, registry, first_name, last_name, sex);
    resident.aptitudes = aptitudes;
    resident.rarity = rarity;
    let id = resident.id;
    state.add_resident(resident);
    id
}

/// Creates the legendary resident `def`, of the highest rarity, and adds it to the shelter.
/// Draws nothing.
pub(crate) fn create_legend(
    state: &mut GameState,
    registry: &Registry,
    def: &LegendDef,
) -> ResidentId {
    let first_name = def.first_name.clone();
    let mut resident = newcomer(state, registry, first_name, def.last_name.clone(), def.sex);
    resident.aptitudes = def
        .aptitudes
        .iter()
        .map(|(aptitude, &value)| (aptitude.clone(), value))
        .collect();
    resident.rarity = legends::highest_rarity(registry).map(|rarity| rarity.id.clone());
    resident.unique = Some(def.id.clone());
    let id = resident.id;
    state.add_resident(resident);
    id
}

/// A new adult of level 1 with the next identifier, without aptitude nor rarity.
fn newcomer(
    state: &mut GameState,
    registry: &Registry,
    first_name: String,
    last_name: String,
    sex: Sex,
) -> Resident {
    let id = ResidentId(state.next_id());
    Resident {
        id,
        first_name,
        last_name,
        sex,
        level: STARTING_LEVEL,
        xp: 0,
        aptitudes: AptitudeValues::default(),
        morale: STARTING_MORALE,
        health: registry.rules().base_max_health,
        radiation: Milli::ZERO,
        room: None,
        health_gained: Milli::ZERO,
        rarity: None,
        unique: None,
        look: Look::initial(id, sex),
        training_elapsed: Ms::ZERO,
        stage: Stage::Adult,
        parents: None,
        bond: None,
        pregnancy: None,
        weapon: None,
        outfit: None,
        pet: None,
        away: None,
        gear: Gear::default(),
    }
}

/// Uniform value in `[low, high]`.
fn draw(rng: &mut SimRng, low: u32, high: u32) -> u32 {
    let value = rng.range(i64::from(low), i64::from(high) + 1);
    u32::try_from(value).unwrap_or(low)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queries::resident_rarity;
    use crate::simulation::Simulation;
    use crate::test_support::{FIXTURE_SEED, fixture_registry, fixture_sim, id, units};

    #[test]
    fn new_game_creates_the_starting_population_in_the_entrance() {
        let sim = fixture_sim("test_minimal");
        // test_minimal: starting_population 6, after the entrance (1) and the elevator (2).
        let ids: Vec<_> = sim.state().residents().map(Resident::id).collect();
        assert_eq!(ids, (3..=8).map(ResidentId).collect::<Vec<_>>());
        assert_eq!(sim.state().population(), 6);
        assert_eq!(sim.state().max_population_reached(), 6);
        for resident in sim.state().residents() {
            assert_eq!(resident.room(), None);
            assert_eq!(resident.level(), 1);
            assert_eq!(resident.xp(), 0);
            assert_eq!(resident.morale(), 50);
            // base_max_health 100.
            assert_eq!(resident.health(), units(100));
            assert_eq!(resident.radiation(), Milli::ZERO);
        }
    }

    #[test]
    fn residents_are_common_with_names_from_the_pack() {
        let sim = fixture_sim("test_minimal");
        let registry = sim.registry();
        for resident in sim.state().residents() {
            assert_eq!(resident.aptitudes.len(), 7);
            assert!(resident.aptitudes.values().all(|v| (1..=3).contains(v)));
            let first_names = match resident.sex() {
                Sex::Female => &registry.names().female,
                Sex::Male => &registry.names().male,
            };
            assert!(first_names.iter().any(|n| n == resident.first_name()));
            assert!(
                registry
                    .names()
                    .last
                    .iter()
                    .any(|n| n == resident.last_name())
            );
        }
    }

    #[test]
    fn same_seed_gives_the_same_residents() {
        let registry = fixture_registry("test_minimal");
        let generate = || {
            let mut state = GameState::new(&registry).unwrap();
            let mut rng = SimRng::from_seed(FIXTURE_SEED);
            populate(&mut state, &registry, &mut rng);
            state
        };
        assert_eq!(generate(), generate());
        let mut other = GameState::new(&registry).unwrap();
        populate(&mut other, &registry, &mut SimRng::from_seed(7));
        assert_ne!(other, generate());
    }

    #[test]
    fn aptitudes_follow_the_draws_of_the_generator() {
        let registry = fixture_registry("test_minimal");
        let mut state = GameState::new(&registry).unwrap();
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        let resident = create(&mut state, &registry, &mut rng, None, None);
        // Same draws, replayed in the documented order: sex, first name, last name,
        // then one value in [1, 3] per aptitude in identifier order.
        let mut replay = SimRng::from_seed(FIXTURE_SEED);
        let sex = *replay.pick(&SEXES).unwrap();
        let first_names = match sex {
            Sex::Female => &registry.names().female,
            Sex::Male => &registry.names().male,
        };
        let first_name = replay.pick(first_names).unwrap().clone();
        let last_name = replay.pick(&registry.names().last).unwrap().clone();
        let expected: Vec<i64> = (0..7).map(|_| replay.range(1, 4)).collect();
        let resident = state.resident(resident).unwrap();
        assert_eq!(resident.sex(), sex);
        assert_eq!(resident.first_name(), first_name);
        assert_eq!(resident.last_name(), last_name);
        let values: Vec<i64> = registry
            .aptitudes()
            .map(|a| i64::from(resident.base_aptitude(&a.id)))
            .collect();
        assert_eq!(values, expected);
        assert_eq!(resident.base_aptitude(&id("test:unknown")), 0);
    }

    /// Hash of a new game of `test_minimal` with seed 42, computed with the code of
    /// phase 1 (before rarities and every other field of phase 2).
    const PHASE_ONE_HASH: u64 = 0x572d_973e_a9e6_7476;

    /// The text of the state without the fields that `save_version` 2 and later added, all at
    /// their default: the text that phase 1 hashed.
    fn phase_one_text(state: &GameState) -> String {
        let text = serde_json::to_string(state).unwrap();
        let looks: Vec<_> = state.residents().map(Resident::look).collect();
        let resident = concat!(
            r#","health_gained":0,"rarity":null,"training_elapsed":0,"stage":"adult""#,
            r#","parents":null,"bond":null,"pregnancy":null"#,
        );
        let state = r#","courtships":{},"fallen":{}"#;
        assert_eq!(text.matches(resident).count(), 6, "{text}");
        assert_eq!(text.matches(state).count(), 1, "{text}");
        let mut text = text.replace(resident, "").replace(state, "");
        // Version 3: two empty slots per resident, no theme on the entrance, no item,
        // craft, plan or theme.
        for (field, count) in [
            (r#","weapon":null,"outfit":null"#, 6),
            (r#","theme":null"#, 1),
            (
                r#","items":{},"crafts":{},"known_plans":[],"themes_owned":[]"#,
                1,
            ),
        ] {
            assert_eq!(text.matches(field).count(), count, "{text}");
            text = text.replace(field, "");
        }
        // Version 7: the look of each resident, and the shelter has one of the names of the
        // pack.
        for look in looks {
            let look = serde_json::to_string(&look).unwrap();
            let look = format!(r#","look":{look}"#);
            assert!(text.contains(&look), "{text}");
            text = text.replacen(&look, "", 1);
        }
        let named = r#","shelter_name":"Les Aulnes""#;
        assert_eq!(text.matches(named).count(), 1, "{text}");
        text = text.replace(named, "");
        // Version 6: nobody legendary.
        for (field, count) in [(r#","unique":null"#, 6), (r#","legends_met":[]"#, 1)] {
            assert_eq!(text.matches(field).count(), count, "{text}");
            text = text.replace(field, "");
        }
        // Version 4: every resident inside, no expedition, quest or team.
        for (field, count) in [
            (r#","away":null"#, 6),
            (r#","expeditions":{},"quests_done":{},"quest_teams":{}"#, 1),
        ] {
            assert_eq!(text.matches(field).count(), count, "{text}");
            text = text.replace(field, "");
        }
        // Version 5: no pet, and nothing of phase 5 in the state.
        for (field, count) in [
            (r#","pet":null"#, 6),
            (r#","robots":{},"crates":{},"stats":{},"objectives":[]"#, 1),
            (
                r#","objective_reroll_ready_at":0,"achievements":[],"mode":null"#,
                1,
            ),
            (
                r#","visitor":null,"calendar":null,"season_gifts":[],"active_seasons":[]"#,
                1,
            ),
        ] {
            assert_eq!(text.matches(field).count(), count, "{text}");
            text = text.replace(field, "");
        }
        // Version 8: the tutorial has brought nobody.
        let field = r#","tutorial_over":false"#;
        assert_eq!(text.matches(field).count(), 1, "{text}");
        text.replace(field, "")
    }

    #[test]
    fn a_new_game_draws_no_rarity_and_keeps_its_phase_one_hash() {
        let sim = fixture_sim("test_minimal");
        let text = phase_one_text(sim.state());
        assert_eq!(crate::state::fnv1a(text.as_bytes()), PHASE_ONE_HASH);
        for resident in sim.state().residents() {
            assert_eq!(resident.rarity(), None);
            let rarity = resident_rarity(sim.state(), sim.registry(), resident.id()).unwrap();
            assert_eq!(rarity.id, id("test:common"));
        }
        assert_eq!(
            resident_rarity(sim.state(), sim.registry(), ResidentId(99)),
            None
        );
    }

    #[test]
    fn without_rarities_aptitudes_are_between_1_and_3() {
        let registry = fixture_registry("valid_single");
        let mut state = GameState::new(&registry).unwrap();
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        for _ in 0..8 {
            create(&mut state, &registry, &mut rng, None, None);
        }
        for resident in state.residents() {
            assert!(resident.aptitudes.values().all(|v| (1..=3).contains(v)));
            assert_eq!(resident.rarity(), None);
        }
        let weights = BTreeMap::from([(id("test:rare"), 1)]);
        let before = rng.clone();
        assert_eq!(pick_rarity(&registry, &mut rng, &weights), None);
        assert_eq!(rng, before);
    }

    #[test]
    fn rarities_are_drawn_by_increasing_rank() {
        let registry = fixture_registry("test_minimal");
        // By rank: common, rare, legendary (identifier order would put legendary before
        // rare).
        let weights = BTreeMap::from([
            (id("test:common"), 1),
            (id("test:rare"), 2),
            (id("test:legendary"), 3),
        ]);
        let ranked = [id("test:common"), id("test:rare"), id("test:legendary")];
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        let mut replay = SimRng::from_seed(FIXTURE_SEED);
        for _ in 0..100 {
            let index = replay.pick_weighted(&[1, 2, 3]).unwrap();
            assert_eq!(
                pick_rarity(&registry, &mut rng, &weights).as_ref(),
                Some(&ranked[index])
            );
        }
    }

    #[test]
    fn an_arrival_has_the_aptitudes_of_its_rarity_and_waits_at_the_entrance() {
        let mut sim = fixture_sim("test_minimal");
        let registry = sim.registry().clone();
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        let mut events = Vec::new();
        // Population 6, capacity 8.
        let resident = arrive(
            sim.state_mut(),
            &registry,
            &mut rng,
            &mut events,
            ArrivalSource::Radio,
            Some(id("test:legendary")),
            None,
        )
        .unwrap();
        assert_eq!(
            events,
            [SimEvent::ResidentArrived {
                resident,
                source: ArrivalSource::Radio
            }]
        );
        assert_eq!(sim.state().max_population_reached(), 7);
        let person = sim.state().resident(resident).unwrap();
        assert_eq!(person.room(), None);
        assert!(person.aptitudes.values().all(|v| (5..=9).contains(v)));
        assert_eq!(person.rarity(), Some(&id("test:legendary")));
        let rarity = resident_rarity(sim.state(), &registry, resident).unwrap();
        assert_eq!(rarity.rank, 2);
    }

    #[test]
    fn an_arrival_without_a_free_place_is_refused_without_a_draw() {
        let mut sim = fixture_sim("test_minimal");
        let registry = sim.registry().clone();
        let mut rng = SimRng::from_seed(FIXTURE_SEED);
        let mut events = Vec::new();
        let mut enter = |sim: &mut Simulation, rng: &mut SimRng| {
            arrive(
                sim.state_mut(),
                &registry,
                rng,
                &mut events,
                ArrivalSource::Wanderer,
                None,
                None,
            )
        };
        assert!(enter(&mut sim, &mut rng).is_some());
        assert!(enter(&mut sim, &mut rng).is_some());
        let before = rng.clone();
        assert_eq!(enter(&mut sim, &mut rng), None);
        assert_eq!(rng, before);
        assert_eq!(sim.state().population(), 8);
        assert_eq!(events.len(), 2);
    }
}
