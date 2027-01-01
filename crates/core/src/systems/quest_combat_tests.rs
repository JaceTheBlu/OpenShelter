//! Values by hand with dexterity 5, vigor 10, stamina 5 and `test_minimal`:
//! interval = 2 000 × 100 / (100 + 5 × 5) = 1 600 ms; damage = (1 or 2) × 1 000 + 10 × 200 =
//! 3 000 or 4 000; a dog deals (1, 2 or 3) × 100 000 / (100 + 5 × 2) = 909, 1 818 or 2 727
//! every 1 600 ms. The team reaches the two dogs of `test:first` at 90 000.

use super::*;
use crate::Command;
use crate::commands::quest_critical::multiplier;
use crate::data::defs::PetBonus;
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};
use crate::units::Bp;

const HERO: ResidentId = ResidentId(3);
const DOG_HITS: [i64; 3] = [909, 1_818, 2_727];

fn sim(fortune: u32, medkits: u32) -> (Simulation, TeamId) {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    sim.rules_mut().incident_grace = Ms::from_seconds(1_000_000);
    sim.state_mut()
        .stocks
        .insert(id("test:cells"), units(10_000));
    sim.state_mut().stocks.insert(id("test:medkit"), units(5));
    sim.apply(Command::BuildRoom {
        def: id("test:office"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    let person = sim.state_mut().residents.get_mut(&HERO).unwrap();
    for (aptitude, value) in [
        ("test:dexterity", 5),
        ("test:vigor", 10),
        ("test:stamina", 5),
        ("test:fortune", fortune),
    ] {
        person.aptitudes.insert(id(aptitude), value);
    }
    person.weapon = None;
    person.outfit = None;
    sim.apply(Command::StartQuest {
        quest: id("test:first"),
        team: vec![HERO],
        medkits,
    })
    .unwrap();
    let team = sim.state().quest_teams().next().unwrap().id();
    sim.drain_events();
    (sim, team)
}

fn until(sim: &mut Simulation, millis: u64) {
    let delta = Ms::from_millis(millis).checked_sub(sim.state().time());
    sim.advance(delta.unwrap());
}

fn combat(sim: &Simulation) -> &QuestCombat {
    match sim.state().quest_teams().next().unwrap().phase() {
        QuestPhase::Combat(combat) => combat,
        other => panic!("{other:?}"),
    }
}

fn combat_mut(sim: &mut Simulation, team: TeamId) -> &mut QuestCombat {
    match &mut sim.state_mut().quest_teams.get_mut(&team).unwrap().phase {
        QuestPhase::Combat(combat) => combat,
        other => panic!("{other:?}"),
    }
}

fn health_of(sim: &Simulation) -> i64 {
    sim.state().resident(HERO).unwrap().health().as_millis()
}

fn foe_health(sim: &Simulation) -> Vec<i64> {
    let foes = combat(sim).foes();
    foes.iter().map(|foe| foe.health().as_millis()).collect()
}

/// Enemies that survive any test.
fn tough(sim: &mut Simulation, team: TeamId) {
    for foe in &mut combat_mut(sim, team).foes {
        foe.health = units(10_000);
    }
}

#[test]
fn members_and_enemies_attack_at_their_own_intervals() {
    let (mut sim, _) = sim(1, 0);
    until(&mut sim, 91_500);
    assert_eq!(combat(&sim).since(), Ms::from_millis(90_000));
    assert_eq!(foe_health(&sim), [12_000, 12_000]);
    assert_eq!(health_of(&sim), 100_000);
    until(&mut sim, 91_600);
    let dogs = foe_health(&sim);
    assert!([9_000, 8_000].contains(&dogs[0]), "{dogs:?}");
    assert_eq!(dogs[1], 12_000);
    let lost = 100_000 - health_of(&sim);
    let sums = DOG_HITS.map(|a| DOG_HITS.map(|b| a + b));
    assert!(sums.as_flattened().contains(&lost), "{lost}");
    let next = combat(&sim).fighters()[0].next_attack();
    assert_eq!(next, Ms::from_millis(93_200));
}

#[test]
fn a_member_attacks_before_an_enemy_at_the_same_instant() {
    let (mut sim, team) = sim(1, 0);
    until(&mut sim, 90_000);
    combat_mut(&mut sim, team).foes[0].health = Milli::from_millis(1);
    combat_mut(&mut sim, team).foes[1].health = Milli::ZERO;
    sim.drain_events();
    until(&mut sim, 91_600);
    assert_eq!(health_of(&sim), 100_000);
    assert!(sim.drain_events().contains(&SimEvent::CombatEnded {
        team,
        victory: true,
        enemies: 2
    }));
}

#[test]
fn the_chosen_enemy_is_hit_first_else_the_first_alive() {
    let (mut sim, team) = sim(1, 0);
    let aim = |enemy| Command::QuestTarget { team, enemy };
    assert_eq!(sim.apply(aim(0)).unwrap_err().code(), "not_in_combat");
    until(&mut sim, 90_000);
    let error = sim.apply(aim(2)).unwrap_err();
    assert_eq!(error.code(), "unknown_enemy");
    sim.apply(aim(1)).unwrap();
    until(&mut sim, 91_600);
    let dogs = foe_health(&sim);
    assert_eq!(dogs[0], 12_000);
    assert!(dogs[1] < 12_000);
    combat_mut(&mut sim, team).foes[1].health = Milli::ZERO;
    assert_eq!(sim.apply(aim(1)).unwrap_err().code(), "unknown_enemy");
    until(&mut sim, 93_200);
    assert!(foe_health(&sim)[0] < 12_000);
}

#[test]
fn a_victory_gives_the_experience_of_the_room() {
    let (mut sim, team) = sim(1, 0);
    until(&mut sim, 90_000);
    for foe in &mut combat_mut(&mut sim, team).foes {
        foe.health = Milli::from_millis(1);
    }
    let xp = sim.state().resident(HERO).unwrap().xp();
    sim.drain_events();
    until(&mut sim, 93_200);
    assert!(sim.drain_events().contains(&SimEvent::CombatEnded {
        team,
        victory: true,
        enemies: 2
    }));
    // Two dogs of 8.
    assert_eq!(sim.state().resident(HERO).unwrap().xp(), xp + 16);
    let walking = QuestPhase::Walking {
        room: 1,
        until: Ms::from_millis(108_200),
    };
    assert_eq!(*sim.state().quest_team(team).unwrap().phase(), walking);
}

#[test]
fn a_full_gauge_arms_a_critical_attack() {
    // Gauge: 1 500 + 10 × 150 = 3 000 per attack, full at the fourth, at 96 400.
    let (mut sim, team) = sim(10, 0);
    let strike = Command::QuestCritical {
        team,
        resident: HERO,
    };
    assert_eq!(
        sim.apply(strike.clone()).unwrap_err().code(),
        "not_in_combat"
    );
    until(&mut sim, 90_000);
    tough(&mut sim, team);
    assert_eq!(
        sim.apply(strike.clone()).unwrap_err().code(),
        "critical_not_ready"
    );
    let outsider = Command::QuestCritical {
        team,
        resident: ResidentId(4),
    };
    assert_eq!(sim.apply(outsider).unwrap_err().code(), "not_in_team");
    until(&mut sim, 94_800);
    assert_eq!(combat(&sim).fighters()[0].gauge(), Bp::from_bp(9_000));
    sim.drain_events();
    until(&mut sim, 96_400);
    let events = sim.drain_events();
    assert!(events.contains(&SimEvent::CriticalReady {
        team,
        resident: HERO
    }));
    let window = crate::queries::critical_window(sim.state(), sim.registry(), team, HERO);
    assert_eq!(window.unwrap().ready_at, Ms::from_millis(96_400));
    until(&mut sim, 97_300);
    sim.apply(strike.clone()).unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::CriticalArmed {
            team,
            resident: HERO,
            multiplier: Bp::from_bp(22_500),
            perfect: false
        }]
    );
    assert_eq!(sim.apply(strike).unwrap_err().code(), "critical_not_ready");
    let before = foe_health(&sim)[0];
    until(&mut sim, 98_000);
    // 3 000 or 4 000, × 2.25.
    let dealt = before - foe_health(&sim)[0];
    assert!([6_750, 9_000].contains(&dealt), "{dealt}");
    assert_eq!(combat(&sim).fighters()[0].gauge(), Bp::from_bp(0));
    assert_eq!(combat(&sim).fighters()[0].armed(), None);
}

#[test]
fn the_multiplier_peaks_at_half_a_turn() {
    let registry = fixture_sim("test_minimal").registry().clone();
    let rules = registry.rules().quests.as_ref().unwrap();
    for (millis, expected, perfect) in [
        (0, 15_000, false),
        (600, 30_000, true),
        (500, 30_000, true),
        (900, 22_500, false),
        (2_100, 22_500, false),
    ] {
        let found = multiplier(rules, Ms::from_millis(millis));
        assert_eq!(found, (Bp::from_bp(expected), perfect), "{millis}");
    }
}

#[test]
fn members_heal_alone_only_offline() {
    for (offline, left) in [(false, 2), (true, 1)] {
        let (mut sim, team) = sim(1, 2);
        sim.state_mut().residents.get_mut(&HERO).unwrap().health = units(30);
        if offline {
            sim.catch_up(Ms::from_seconds(120));
        } else {
            sim.advance(Ms::from_seconds(92));
        }
        // 30 is under 35: healed by 40 after the first hit, then above the threshold.
        assert_eq!(
            sim.state()
                .quest_team(team)
                .map(crate::model::QuestTeam::medkits),
            Some(left)
        );
    }
}

#[test]
fn a_fight_does_not_depend_on_the_steps() {
    let play = |offline: bool| {
        let (mut sim, _) = sim(10, 0);
        if offline {
            sim.catch_up(Ms::from_seconds(600));
        } else {
            sim.advance(Ms::from_seconds(600));
        }
        let hero = sim.state().resident(HERO).unwrap();
        let person = (hero.health(), hero.xp(), hero.away());
        let items: Vec<_> = sim.state().items().cloned().collect();
        let record = crate::queries::quest_record(sim.state(), &id("test:first")).copied();
        (person, items, record, sim.rng().clone())
    };
    let online = play(false);
    assert!(online.2.is_some(), "the quest is over");
    assert_eq!(online, play(true));
}

#[test]
fn pets_change_the_blows_dealt_and_taken() {
    let (mut sim, team) = sim(1, 0);
    let registry = sim.registry().clone();
    let rules = registry.rules().quests.clone().unwrap();
    let strike = |sim: &mut Simulation| {
        let mut replay = sim.clone();
        member_damage(&mut replay.context(), &rules, HERO)
    };
    let plain = strike(&mut sim);
    crate::systems::pets_tests::pet(&mut sim, HERO, PetBonus::Damage, 5_000);
    // The same draw, × 1.5.
    assert_eq!(strike(&mut sim), plain.scale_bp(Bp::from_bp(15_000)));
    crate::systems::pets_tests::pet(&mut sim, HERO, PetBonus::DamageResist, 2_500);
    let before = sim.state().resident(HERO).unwrap().health();
    crate::systems::quests::hurt(&mut sim.context(), team, HERO, units(10));
    // 10 / 1.25 = 8.
    let after = sim.state().resident(HERO).unwrap().health();
    assert_eq!(before - after, units(8));
}
