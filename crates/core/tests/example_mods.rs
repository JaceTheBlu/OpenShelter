//! The example packs of `examples/mods/` and the promises of `docs/MODDING.md`: each one loads
//! on top of `base`, its files exist, it can join a running game, and what the guide says is
//! impossible is refused.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use openshelter_core::data::{Registry, load_packs};
use openshelter_core::error::SaveError;
use openshelter_core::model::Resident;
use openshelter_core::test_support::id;
use openshelter_core::units::{Milli, Ms};
use openshelter_core::{Command, NewGameOptions, Simulation};
use serde_json::Value;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A new packs directory holding `base` and the example mods `mods`.
fn packs_dir(name: &str, mods: &[&str]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    copy_dir(&repository().join("packs/base"), &root.join("base"));
    for pack in mods {
        copy_dir(
            &repository().join("examples/mods").join(pack),
            &root.join(pack),
        );
    }
    root
}

fn registry(root: &Path) -> Arc<Registry> {
    let loaded = load_packs(root).unwrap_or_else(|errors| panic!("{errors:#?}"));
    assert!(loaded.warnings.is_empty(), "{:#?}", loaded.warnings);
    Arc::new(loaded.registry)
}

fn errors(root: &Path) -> String {
    let errors = load_packs(root).err().unwrap_or_default();
    errors
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

fn edit(file: &Path, change: impl FnOnce(&mut Value)) {
    let mut value: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    change(&mut value);
    fs::write(file, value.to_string()).unwrap();
}

fn example_mods() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(repository().join("examples/mods"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn every_example_mod_loads_on_top_of_base() {
    let names = example_mods();
    assert_eq!(names, ["brasserie", "dusk_colors"]);
    for name in &names {
        registry(&packs_dir(&format!("alone_{name}"), &[name]));
    }
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    assert_eq!(registry(&packs_dir("all_mods", &all)).packs().len(), 3);
}

/// `validate` does not look for the images; the example packs must not miss one.
#[test]
fn every_image_of_the_example_mods_exists() {
    fn check(pack: &Path, value: &Value) {
        match value {
            Value::String(text) if Path::new(text).extension().is_some_and(|e| e == "png") => {
                assert!(pack.join(text).is_file(), "missing {text}");
            }
            Value::Array(values) => values.iter().for_each(|v| check(pack, v)),
            Value::Object(map) => map.values().for_each(|v| check(pack, v)),
            _ => {}
        }
    }
    fn walk(pack: &Path, directory: &Path) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(pack, &path);
            } else if path.extension().is_some_and(|e| e == "json") {
                let text = fs::read_to_string(&path).unwrap();
                check(pack, &serde_json::from_str(&text).unwrap());
            }
        }
    }
    for name in example_mods() {
        let pack = repository().join("examples/mods").join(name);
        walk(&pack, &pack);
    }
}

#[test]
fn the_brewery_joins_a_running_game_and_produces() {
    let plain = registry(&packs_dir("plain", &[]));
    let old = Simulation::new_game(plain.clone(), 7, NewGameOptions::default())
        .unwrap()
        .to_save();
    let modded = registry(&packs_dir("brewing", &["brasserie"]));
    let mut sim = Simulation::from_save(modded, old).unwrap();

    let def = id("brasserie:brewery");
    let built = (0..4).any(|floor| {
        (0..27).any(|column| {
            let def = def.clone();
            sim.apply(Command::BuildRoom { def, floor, column }).is_ok()
        })
    });
    assert!(built, "no free cell for the brewery");
    let room = sim.state().rooms().find(|r| r.def() == &def).unwrap().id();
    let residents: Vec<_> = sim.state().residents().map(Resident::id).take(2).collect();
    for resident in residents {
        let room = Some(room);
        sim.apply(Command::AssignResident { resident, room })
            .unwrap();
    }
    sim.advance(Ms::from_seconds(600));
    sim.apply(Command::Collect { room }).unwrap();
    assert!(sim.state().stock(&id("brasserie:brew")) > Milli::ZERO);

    // The guide: removing or updating a mod makes the games played with it unreadable.
    let refused = Simulation::from_save(plain, sim.to_save()).err();
    assert!(matches!(refused, Some(SaveError::MissingPack { .. })));
}

#[test]
fn a_mod_cannot_redefine_base_content_or_rules() {
    let root = packs_dir("redefine", &["brasserie"]);
    let rooms = root.join("brasserie/rooms");
    fs::copy(
        root.join("base/rooms/kitchen.json"),
        rooms.join("base:kitchen.json"),
    )
    .ok();
    // Windows refuses `:` in a file name: the rule is checked where the file can exist.
    if rooms.join("base:kitchen.json").is_file() {
        edit(&rooms.join("base:kitchen.json"), |room| {
            room["id"] = "base:kitchen".into();
        });
        assert!(errors(&root).contains("`base:kitchen` is defined twice"));
    }

    let root = packs_dir("two_rules", &["brasserie"]);
    let base: Value =
        serde_json::from_str(&fs::read_to_string(root.join("base/pack.json")).unwrap()).unwrap();
    edit(&root.join("brasserie/pack.json"), |pack| {
        pack["rules"] = base["rules"].clone();
    });
    assert!(errors(&root).contains("`rules` is defined by several packs"));
}

/// The way the guide gives to change the rules: a modified copy of `base`.
#[test]
fn a_variant_of_base_with_a_harder_winter_loads() {
    let root = packs_dir("variant", &["brasserie"]);
    edit(&root.join("base/pack.json"), |pack| {
        pack["rules"]["food_per_resident_per_hour"] = 5.into();
        pack["rules"]["raid_chance"] = serde_json::json!(0.25);
    });
    registry(&root);
}
