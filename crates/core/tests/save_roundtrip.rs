//! Saves: round trip, cache rebuilt at load time, version and pack checks, and the saves of
//! the older versions kept in `tests/fixtures/saves/` (docs/QUALITY.md § 2).

use std::path::Path;

use openshelter_core::error::SaveError;
use openshelter_core::ids::{ResidentId, RoomId};
use openshelter_core::model::{Cell, Look, Occupant, QuestPhase, QuestTeam};
use openshelter_core::save::{self, PackRef, SAVE_VERSION, SaveFile};
use openshelter_core::test_support::{fixture_registry, fixture_sim, id, units};
use openshelter_core::units::Ms;
use openshelter_core::{Command, Simulation, queries};

/// A game with rooms, residents at work, a rush, a fire and raiders, after 20 minutes.
fn busy_game() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    for (def, column) in [("test:generator", 4), ("test:kitchen", 7)] {
        sim.apply(Command::BuildRoom {
            def: id(def),
            floor: 0,
            column,
        })
        .unwrap();
    }
    for (resident, room) in [(3, 9), (4, 9), (5, 10)] {
        sim.apply(Command::AssignResident {
            resident: ResidentId(resident),
            room: Some(RoomId(room)),
        })
        .unwrap();
    }
    sim.advance(Ms::from_seconds(600));
    let _ = sim.apply(Command::Rush { room: RoomId(9) });
    let _ = sim.apply(Command::TestStartIncident {
        room: RoomId(10),
        incident: id("test:fire"),
    });
    let _ = sim.apply(Command::TestStartIncident {
        room: RoomId(1),
        incident: id("test:raiders"),
    });
    sim.advance(Ms::from_millis(600_050));
    sim
}

/// Saves `sim` to JSON text and loads it back with the same packs.
fn reload(sim: &Simulation) -> Simulation {
    let text = save::to_json(&sim.to_save()).unwrap();
    let save = save::from_json(&text).unwrap();
    Simulation::from_save(fixture_registry("test_minimal"), save).unwrap()
}

#[test]
fn round_trip_gives_the_same_state_and_generator() {
    let sim = busy_game();
    let loaded = reload(&sim);
    assert_eq!(loaded.state().hash(), sim.state().hash());
    // The equality covers the cache too: it was rebuilt at load time.
    assert_eq!(loaded.state(), sim.state());
    assert_eq!(loaded.rng(), sim.rng());
    assert_ne!(loaded.state().incidents().count(), 0);
}

#[test]
fn loaded_game_goes_on_like_the_original() {
    let mut sim = busy_game();
    let mut loaded = reload(&sim);
    for game in [&mut sim, &mut loaded] {
        let _ = game.apply(Command::Collect { room: RoomId(9) });
        game.advance(Ms::from_seconds(3_600));
    }
    assert_eq!(loaded.state().hash(), sim.state().hash());
}

#[test]
fn cache_is_rebuilt_at_load_time() {
    let sim = busy_game();
    let loaded = reload(&sim);
    let grid = loaded.state().grid();
    assert_eq!(
        grid.occupant(Cell::new(4, 0)),
        Some(Occupant::Room(RoomId(9)))
    );
    assert_eq!(
        loaded.state().storage_capacity(&id("test:food")),
        Some(units(100))
    );
    assert_eq!(loaded.state().population_capacity(), 8);
}

#[test]
fn save_lists_the_packs_and_the_version() {
    let save = busy_game().to_save();
    assert_eq!(save.save_version, SAVE_VERSION);
    assert_eq!(
        save.packs,
        [PackRef {
            id: "test".to_owned(),
            version: "0.1.0".to_owned()
        }]
    );
}

/// JSON of a save of `busy_game` with `save_version` set to `version`.
fn with_version(version: serde_json::Value) -> String {
    let mut value = serde_json::to_value(busy_game().to_save()).unwrap();
    value["save_version"] = version;
    value.to_string()
}

#[test]
fn save_of_a_future_version_is_refused() {
    let error = save::from_json(&with_version((SAVE_VERSION + 1).into())).unwrap_err();
    assert_eq!(
        error,
        SaveError::FutureVersion {
            found: SAVE_VERSION + 1,
            supported: SAVE_VERSION
        }
    );
    assert_eq!(error.code(), "save_from_future_version");
}

#[test]
fn save_of_version_zero_is_unsupported() {
    let error = save::from_json(&with_version(0.into())).unwrap_err();
    assert_eq!(error, SaveError::UnsupportedVersion { found: 0 });
    assert_eq!(error.code(), "unsupported_save_version");
}

#[test]
fn text_that_is_not_a_save_is_refused() {
    for text in [
        "",
        "{}",
        "[1]",
        r#"{"save_version": 1}"#,
        "{\"save_version\": \"1\"}",
    ] {
        let error = save::from_json(text).unwrap_err();
        assert!(
            matches!(error, SaveError::InvalidFormat { .. }),
            "{text}: {error}"
        );
        assert_eq!(error.code(), "invalid_save");
    }
}

#[test]
fn missing_pack_is_refused() {
    let mut save = busy_game().to_save();
    save.packs.push(PackRef {
        id: "extra".to_owned(),
        version: "1.0.0".to_owned(),
    });
    let error = Simulation::from_save(fixture_registry("test_minimal"), save).unwrap_err();
    assert_eq!(
        error,
        SaveError::MissingPack {
            id: "extra".to_owned()
        }
    );
    assert_eq!(error.code(), "save_pack_missing");
}

#[test]
fn pack_of_another_version_is_refused() {
    let mut save: SaveFile = busy_game().to_save();
    save.packs[0].version = "0.2.0".to_owned();
    let error = Simulation::from_save(fixture_registry("test_minimal"), save).unwrap_err();
    assert_eq!(
        error,
        SaveError::PackVersionMismatch {
            id: "test".to_owned(),
            saved: "0.2.0".to_owned(),
            loaded: "0.1.0".to_owned()
        }
    );
    assert_eq!(error.code(), "save_pack_version_mismatch");
}

/// Text of the save fixture `name` (`tests/fixtures/saves/<name>`).
fn fixture_save(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/saves")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn save_of_version_1_loads() {
    // Written by T1.15 on `test_minimal`: a generator (9) and a kitchen (10), rats in the
    // kitchen and raiders at the door, at 312.3 s.
    let save = save::from_json(&fixture_save("v1_test_minimal.json")).unwrap();
    let mut sim = Simulation::from_save(fixture_registry("test_minimal"), save).unwrap();
    let state = sim.state();
    assert_eq!(state.time(), Ms::from_millis(312_300));
    assert_eq!(state.population(), 6);
    // Raiders since 300 s: door 300 − 12 × 3 = 264.
    let raid = state.incident(RoomId(1)).unwrap().raid().unwrap();
    assert_eq!(raid.door(), units(264));
    // Rats since 300 s, one resident of vigor 3: 80 − 12 × 1.3 = 64.4.
    let rats = state.incident(RoomId(10)).unwrap();
    assert_eq!(
        rats.health(),
        openshelter_core::units::Milli::from_millis(64_400)
    );
    assert_eq!(sim.rng().seed(), 42);
    // It goes on: the raiders break the door 88 s later (264 / 3).
    sim.advance(Ms::from_seconds(88));
    assert!(!sim.state().incident(RoomId(1)).unwrap().is_at_door());
}

#[test]
fn migrated_version_1_save_only_gains_default_fields() {
    let text = fixture_save("v1_test_minimal.json");
    let old: serde_json::Value = serde_json::from_str(&text).unwrap();
    let save = save::from_json(&text).unwrap();
    assert_eq!(save.save_version, SAVE_VERSION);
    let mut new = serde_json::to_value(&save).unwrap();
    let state = new["state"].as_object_mut().unwrap();
    assert_eq!(state.remove("fallen"), Some(serde_json::json!({})));
    assert_eq!(state.remove("courtships"), Some(serde_json::json!({})));
    remove_phase_five_fields(state);
    remove_phase_four_fields(state);
    remove_phase_three_fields(state);
    for resident in state["residents"].as_object_mut().unwrap().values_mut() {
        let resident = resident.as_object_mut().unwrap();
        for (field, default) in [
            ("health_gained", serde_json::json!(0)),
            ("rarity", serde_json::Value::Null),
            ("training_elapsed", serde_json::json!(0)),
            ("stage", serde_json::json!("adult")),
            ("parents", serde_json::Value::Null),
            ("bond", serde_json::Value::Null),
            ("pregnancy", serde_json::Value::Null),
        ] {
            assert_eq!(resident.remove(field), Some(default), "{field}");
        }
    }
    // Nothing else changed: every value of the phase 1 game is the same.
    assert_eq!(new["state"], old["state"]);
    assert_eq!(new["rng"], old["rng"]);
}

/// Removes the fields of versions 7 and 8 from `state`, each holding its default value.
fn remove_version_seven_fields(state: &mut serde_json::Map<String, serde_json::Value>) {
    assert_eq!(state.remove("shelter_name"), Some(serde_json::json!("")));
    assert_eq!(
        state.remove("tutorial_over"),
        Some(serde_json::json!(false))
    );
    remove_looks(state);
}

/// Removes the appearance of every resident, living or fallen, each the first one of its
/// identifier.
fn remove_looks(state: &mut serde_json::Map<String, serde_json::Value>) {
    for_each_resident(state, |resident| {
        let look = initial_look(resident);
        assert_eq!(resident.remove("look"), Some(look));
    });
}

/// Gives every resident of `state` the appearance that the migration gives it.
fn insert_looks(state: &mut serde_json::Map<String, serde_json::Value>) {
    for_each_resident(state, |resident| {
        let look = initial_look(resident);
        resident.insert("look".to_owned(), look);
    });
}

fn initial_look(resident: &serde_json::Map<String, serde_json::Value>) -> serde_json::Value {
    let id = u32::try_from(resident["id"].as_u64().unwrap()).unwrap();
    let sex = serde_json::from_value(resident["sex"].clone()).unwrap();
    serde_json::to_value(Look::initial(ResidentId(id), sex)).unwrap()
}

fn for_each_resident(
    state: &mut serde_json::Map<String, serde_json::Value>,
    mut change: impl FnMut(&mut serde_json::Map<String, serde_json::Value>),
) {
    let residents = state.get_mut("residents").and_then(|r| r.as_object_mut());
    for resident in residents.unwrap().values_mut() {
        change(resident.as_object_mut().unwrap());
    }
    if let Some(fallen) = state.get_mut("fallen").and_then(|f| f.as_object_mut()) {
        for fallen in fallen.values_mut() {
            change(fallen["resident"].as_object_mut().unwrap());
        }
    }
}

/// Removes the fields of version 6 from `state`, each holding its default value.
fn remove_version_six_fields(state: &mut serde_json::Map<String, serde_json::Value>) {
    remove_version_seven_fields(state);
    assert_eq!(state.remove("legends_met"), Some(serde_json::json!([])));
    for resident in state["residents"].as_object_mut().unwrap().values_mut() {
        let unique = resident.as_object_mut().unwrap().remove("unique");
        assert_eq!(unique, Some(serde_json::Value::Null));
    }
    if let Some(fallen) = state.get_mut("fallen").and_then(|f| f.as_object_mut()) {
        for one in fallen.values_mut() {
            let resident = one["resident"].as_object_mut().unwrap();
            assert_eq!(resident.remove("unique"), Some(serde_json::Value::Null));
        }
    }
}

/// Removes the fields of version 5 from `state`, each holding its default value.
fn remove_phase_five_fields(state: &mut serde_json::Map<String, serde_json::Value>) {
    remove_version_six_fields(state);
    for field in ["robots", "crates", "stats"] {
        assert_eq!(state.remove(field), Some(serde_json::json!({})), "{field}");
    }
    for field in [
        "objectives",
        "achievements",
        "season_gifts",
        "active_seasons",
    ] {
        assert_eq!(state.remove(field), Some(serde_json::json!([])), "{field}");
    }
    for field in ["mode", "visitor", "calendar"] {
        assert_eq!(
            state.remove(field),
            Some(serde_json::Value::Null),
            "{field}"
        );
    }
    let ready_at = state.remove("objective_reroll_ready_at");
    assert_eq!(ready_at, Some(serde_json::json!(0)));
    if let Some(items) = state.get_mut("items").and_then(|i| i.as_object_mut()) {
        for item in items.values_mut() {
            let bonus = item.as_object_mut().unwrap().remove("bonus");
            assert_eq!(bonus, Some(serde_json::Value::Null));
        }
    }
    for resident in state["residents"].as_object_mut().unwrap().values_mut() {
        remove_pet_fields(resident);
    }
    if let Some(fallen) = state.get_mut("fallen").and_then(|f| f.as_object_mut()) {
        for one in fallen.values_mut() {
            remove_pet_fields(&mut one["resident"]);
        }
    }
}

/// Removes the empty pet slot of a resident, and the pet bonus of its pregnancy.
fn remove_pet_fields(resident: &mut serde_json::Value) {
    let resident = resident.as_object_mut().unwrap();
    assert_eq!(resident.remove("pet"), Some(serde_json::Value::Null));
    if let Some(pregnancy) = resident
        .get_mut("pregnancy")
        .and_then(|p| p.as_object_mut())
    {
        let bonus = pregnancy.remove("father_pet_bonus");
        assert_eq!(bonus, Some(serde_json::json!(0)));
    }
}

/// Removes the fields of version 4 from `state`, each holding its default value.
fn remove_phase_four_fields(state: &mut serde_json::Map<String, serde_json::Value>) {
    for field in ["expeditions", "quest_teams", "quests_done"] {
        assert_eq!(state.remove(field), Some(serde_json::json!({})), "{field}");
    }
    let null = Some(serde_json::Value::Null);
    for resident in state["residents"].as_object_mut().unwrap().values_mut() {
        assert_eq!(resident.as_object_mut().unwrap().remove("away"), null);
    }
    if let Some(fallen) = state.get_mut("fallen").and_then(|f| f.as_object_mut()) {
        for one in fallen.values_mut() {
            let resident = one["resident"].as_object_mut().unwrap();
            assert_eq!(resident.remove("away"), null);
        }
    }
}

/// Removes the fields of version 3 from `state`, each holding its default value.
fn remove_phase_three_fields(state: &mut serde_json::Map<String, serde_json::Value>) {
    for field in ["items", "crafts"] {
        assert_eq!(state.remove(field), Some(serde_json::json!({})), "{field}");
    }
    for field in ["known_plans", "themes_owned"] {
        assert_eq!(state.remove(field), Some(serde_json::json!([])), "{field}");
    }
    let null = Some(serde_json::Value::Null);
    for room in state["rooms"].as_object_mut().unwrap().values_mut() {
        assert_eq!(room.as_object_mut().unwrap().remove("theme"), null);
    }
    for resident in state["residents"].as_object_mut().unwrap().values_mut() {
        for field in ["weapon", "outfit"] {
            assert_eq!(resident.as_object_mut().unwrap().remove(field), null);
        }
    }
    if let Some(fallen) = state.get_mut("fallen").and_then(|f| f.as_object_mut()) {
        for one in fallen.values_mut() {
            for field in ["weapon", "outfit"] {
                let resident = one["resident"].as_object_mut().unwrap();
                assert_eq!(resident.remove(field), null);
            }
        }
    }
}

#[test]
fn save_of_version_2_without_a_field_of_phase_2_is_refused() {
    let text = fixture_save("v2_test_minimal.json");
    for field in ["fallen", "courtships"] {
        let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
        value["state"].as_object_mut().unwrap().remove(field);
        let error = save::from_json(&value.to_string()).unwrap_err();
        assert_eq!(error.code(), "invalid_save", "{field}");
    }
}

#[test]
fn save_of_version_2_loads_and_only_gains_default_fields() {
    // A generator (9), two dormitories (10, 11); resident 3 fell in the generator, a
    // woman is expecting, a child waits and a courtship is under way.
    let text = fixture_save("v2_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    assert_eq!(save.save_version, SAVE_VERSION);
    let sim = Simulation::from_save(fixture_registry("test_minimal"), save).unwrap();
    let state = sim.state();
    assert_eq!(state.fallen().count(), 1);
    assert_eq!(
        state
            .residents()
            .filter(|r| r.pregnancy().is_some())
            .count(),
        1
    );
    assert_eq!(state.residents().filter(|r| !r.is_adult()).count(), 1);
    assert_eq!(
        state
            .rooms()
            .filter(|r| state.courtship(r.id()).is_some())
            .count(),
        1
    );
    let mut written: serde_json::Value =
        serde_json::from_str(&save::to_json(&sim.to_save()).unwrap()).unwrap();
    let stored: serde_json::Value = serde_json::from_str(&text).unwrap();
    remove_phase_five_fields(written["state"].as_object_mut().unwrap());
    remove_phase_four_fields(written["state"].as_object_mut().unwrap());
    remove_phase_three_fields(written["state"].as_object_mut().unwrap());
    written["save_version"] = 2.into();
    assert_eq!(written, stored);
}

#[test]
fn save_of_version_3_without_a_field_of_phase_3_is_refused() {
    let text = fixture_save("v3_test_minimal.json");
    for field in ["items", "crafts", "known_plans", "themes_owned"] {
        let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
        value["state"].as_object_mut().unwrap().remove(field);
        let error = save::from_json(&value.to_string()).unwrap_err();
        assert_eq!(error.code(), "invalid_save", "{field}");
    }
}

#[test]
fn save_of_version_3_loads_and_only_gains_default_fields() {
    // A workshop (9) with a craft under way, a themed dormitory, residents 3 and 4
    // equipped (4 has fallen), a known plan and a stored item.
    let text = fixture_save("v3_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    assert_eq!(save.save_version, SAVE_VERSION);
    let registry = fixture_registry("test_minimal");
    let sim = Simulation::from_save(registry, save).unwrap();
    let state = sim.state();
    assert_eq!(state.items().count(), 3);
    assert_eq!(queries::inventory(state).len(), 1);
    assert!(state.craft(RoomId(9)).is_some());
    assert_eq!(state.known_plans().count(), 1);
    assert!(state.owns_theme(&id("test:calm")));
    assert!(state.rooms().any(|room| room.theme().is_some()));
    assert_eq!(state.fallen().count(), 1);
    // Resident 3 wears the coverall: its bonus of 3 is counted after loading.
    let resident = state.resident(ResidentId(3)).unwrap();
    let vigor = id("test:vigor");
    assert_eq!(
        queries::effective_aptitude(state, sim.registry(), ResidentId(3), &vigor),
        Some(resident.base_aptitude(&vigor) + 3)
    );
    let mut written: serde_json::Value =
        serde_json::from_str(&save::to_json(&sim.to_save()).unwrap()).unwrap();
    let stored: serde_json::Value = serde_json::from_str(&text).unwrap();
    remove_phase_five_fields(written["state"].as_object_mut().unwrap());
    remove_phase_four_fields(written["state"].as_object_mut().unwrap());
    written["save_version"] = 3.into();
    assert_eq!(written, stored);
}

#[test]
fn save_of_version_4_without_a_field_of_phase_4_is_refused() {
    let text = fixture_save("v4_test_minimal.json");
    for field in ["expeditions", "quest_teams", "quests_done"] {
        let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
        value["state"].as_object_mut().unwrap().remove(field);
        let error = save::from_json(&value.to_string()).unwrap_err();
        assert_eq!(error.code(), "invalid_save", "{field}");
    }
}

#[test]
fn save_of_version_4_loads_goes_on_and_only_gains_default_fields() {
    // At 94 s: resident 3 exploring, 4 recalled, 5 fighting the two dogs of `test:first`
    // (aiming at the second), 6 waiting at the first dialogue of `test:errand`.
    let text = fixture_save("v4_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    assert_eq!(save.save_version, SAVE_VERSION);
    let registry = fixture_registry("test_minimal");
    let mut sim = Simulation::from_save(registry, save).unwrap();
    let mut written: serde_json::Value =
        serde_json::from_str(&save::to_json(&sim.to_save()).unwrap()).unwrap();
    let stored: serde_json::Value = serde_json::from_str(&text).unwrap();
    remove_phase_five_fields(written["state"].as_object_mut().unwrap());
    written["save_version"] = 4.into();
    assert_eq!(written, stored);
    let state = sim.state();
    assert_eq!(state.expeditions().count(), 2);
    let phases: Vec<&QuestPhase> = state.quest_teams().map(QuestTeam::phase).collect();
    let [
        QuestPhase::Combat(combat),
        QuestPhase::Dialogue { room: 0, .. },
    ] = phases[..]
    else {
        panic!("{phases:?}");
    };
    assert_eq!(combat.target(), Some(1));
    assert!(combat.fighters()[0].gauge().as_bp() > 0);
    assert_eq!(state.away_count(), 4);
    sim.advance(Ms::from_seconds(600));
    assert_eq!(sim.state().quest_teams().count(), 0);
}

#[test]
fn save_of_version_5_without_a_field_of_phase_5_is_refused() {
    let text = fixture_save("v5_test_minimal.json");
    for field in [
        "robots",
        "crates",
        "stats",
        "objectives",
        "objective_reroll_ready_at",
        "achievements",
        "season_gifts",
        "active_seasons",
    ] {
        let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
        value["state"].as_object_mut().unwrap().remove(field);
        let error = save::from_json(&value.to_string()).unwrap_err();
        assert_eq!(error.code(), "invalid_save", "{field}");
    }
}

#[test]
fn save_of_version_5_loads_goes_on_and_is_written_back_unchanged() {
    // At 94 s, in December: a robot on floor 0, another exploring, three crates, two
    // objectives under way, a visitor in the generator and the winter season.
    let text = fixture_save("v5_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    assert_eq!(save.save_version, 8);
    let registry = fixture_registry("test_minimal");
    let mut sim = Simulation::from_save(registry, save).unwrap();
    let written: serde_json::Value =
        serde_json::from_str(&save::to_json(&sim.to_save()).unwrap()).unwrap();
    // Migrated to version 7: no quest had been done.
    let mut stored: serde_json::Value = serde_json::from_str(&text).unwrap();
    stored["save_version"] = serde_json::json!(8);
    stored["state"]["shelter_name"] = serde_json::json!("");
    stored["state"]["tutorial_over"] = serde_json::json!(false);
    insert_looks(stored["state"].as_object_mut().unwrap());
    stored["state"]["legends_met"] = serde_json::json!([]);
    for resident in stored["state"]["residents"]
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        resident["unique"] = serde_json::Value::Null;
    }
    assert_eq!(written, stored);
    let state = sim.state();
    assert_eq!(state.robots().count(), 2);
    assert_eq!(state.crate_count(&id("test:box")), 2);
    assert_eq!(state.objectives().len(), 2);
    assert_eq!(state.visitor().map(|v| v.room()), Some(RoomId(9)));
    assert!(state.active_seasons().contains(&id("test:winter")));
    assert_eq!(state.calendar().map(|date| date.year), Some(2027));
    sim.advance(Ms::from_seconds(6));
    assert_eq!(sim.state().visitor(), None);
}

#[test]
fn save_of_version_6_gets_a_shelter_without_name() {
    let text = fixture_save("v6_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    assert_eq!(save.state.shelter_name(), "");
}

#[test]
fn save_of_version_7_has_not_had_its_tutorial_arrival() {
    let text = fixture_save("v7_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    let mut sim = Simulation::from_save(fixture_registry("test_minimal"), save).unwrap();
    assert_eq!(sim.state().shelter_name(), "Les Aulnes");
    assert_eq!(sim.apply(Command::TutorialArrival), Ok(()));
}

#[test]
fn save_of_version_8_keeps_the_name_and_is_written_back_unchanged() {
    let text = fixture_save("v8_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    let sim = Simulation::from_save(fixture_registry("test_minimal"), save).unwrap();
    assert_eq!(sim.state().shelter_name(), "Les Aulnes");
    let written: serde_json::Value =
        serde_json::from_str(&save::to_json(&sim.to_save()).unwrap()).unwrap();
    let stored: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(written, stored);
}

#[test]
fn save_of_version_8_without_the_tutorial_is_refused() {
    let text = fixture_save("v8_test_minimal.json");
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["state"]
        .as_object_mut()
        .unwrap()
        .remove("tutorial_over");
    let error = save::from_json(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "invalid_save");
}

#[test]
fn save_of_version_7_without_the_name_is_refused() {
    let text = fixture_save("v7_test_minimal.json");
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["state"]
        .as_object_mut()
        .unwrap()
        .remove("shelter_name");
    let error = save::from_json(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "invalid_save");
}

#[test]
fn save_of_version_6_keeps_the_legends_and_the_dates_of_the_quests() {
    let text = fixture_save("v6_test_minimal.json");
    let save = save::from_json(&text).unwrap();
    assert_eq!(save.save_version, 8);
    let sim = Simulation::from_save(fixture_registry("test_minimal"), save).unwrap();
    let written: serde_json::Value =
        serde_json::from_str(&save::to_json(&sim.to_save()).unwrap()).unwrap();
    let mut stored: serde_json::Value = serde_json::from_str(&text).unwrap();
    stored["save_version"] = serde_json::json!(8);
    stored["state"]["shelter_name"] = serde_json::json!("");
    stored["state"]["tutorial_over"] = serde_json::json!(false);
    insert_looks(stored["state"].as_object_mut().unwrap());
    assert_eq!(written, stored);
    let legends: Vec<_> = sim.state().residents().filter_map(|r| r.legend()).collect();
    assert_eq!(legends, [&id("test:ada")]);
}

#[test]
fn save_of_version_6_without_a_new_field_is_refused() {
    let text = fixture_save("v6_test_minimal.json");
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["state"]
        .as_object_mut()
        .unwrap()
        .remove("legends_met");
    let error = save::from_json(&value.to_string()).unwrap_err();
    assert_eq!(error.code(), "invalid_save");
}
