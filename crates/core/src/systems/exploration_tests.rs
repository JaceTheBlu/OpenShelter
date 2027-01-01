use proptest::prelude::*;

use super::*;
use crate::Command;
use crate::data::defs::PetBonus;
use crate::error::CommandError;
use crate::ids::RoomId;
use crate::model::{Away, FallenPlace, Pregnancy, Stage};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};
use crate::units::Bp;

const EXPLORER: ResidentId = ResidentId(3);

fn sim() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    sim.state_mut().stocks.insert(id("test:medkit"), units(10));
    sim.state_mut().stocks.insert(id("test:antirad"), units(10));
    sim
}

fn start(sim: &mut Simulation, medkits: u32, antirads: u32) -> Result<(), CommandError> {
    sim.apply(Command::StartExploration {
        resident: EXPLORER,
        medkits,
        antirads,
    })
}

fn explorer(sim: &mut Simulation) -> &mut Resident {
    sim.state_mut().residents.get_mut(&EXPLORER).unwrap()
}

fn set(sim: &mut Simulation, aptitude: &str, value: u32) {
    explorer(sim).aptitudes.insert(id(aptitude), value);
}

#[test]
fn a_departure_takes_the_resident_and_its_care() {
    let mut sim = sim();
    sim.state_mut().assign(EXPLORER, Some(RoomId(1)));
    sim.drain_events();
    start(&mut sim, 3, 2).unwrap();
    let events = sim.drain_events();
    assert_eq!(
        events,
        [SimEvent::ExplorationStarted { resident: EXPLORER }]
    );
    let state = sim.state();
    let person = state.resident(EXPLORER).unwrap();
    assert_eq!(person.away(), Some(Away::Exploring));
    assert_eq!(person.room(), None);
    assert_eq!(state.stock(&id("test:medkit")), units(7));
    assert_eq!(state.stock(&id("test:antirad")), units(8));
    // Still in the population, not present.
    assert_eq!((state.population(), state.away_count()), (6, 1));
    let expedition = state.expedition(EXPLORER).unwrap();
    assert_eq!(expedition.phase(), ExpeditionPhase::Outbound);
    assert_eq!((expedition.medkits(), expedition.antirads()), (3, 2));
    assert_eq!(state.expeditions().count(), 1);
}

fn refused(sim: &mut Simulation, medkits: u32, antirads: u32, code: &str) {
    let before = sim.state().hash();
    let error = start(sim, medkits, antirads).unwrap_err();
    assert_eq!(error.code(), code, "{error}");
    assert_eq!(sim.state().hash(), before);
}

#[test]
fn departures_are_refused_in_the_order_of_the_rules() {
    let mut without = sim();
    without.rules_mut().outside = None;
    refused(&mut without, 0, 0, "exploration_disabled");
    let mut sim = sim();
    let error = sim.apply(Command::StartExploration {
        resident: ResidentId(99),
        medkits: 0,
        antirads: 0,
    });
    assert_eq!(error.unwrap_err().code(), "unknown_resident");
    let child = Stage::Child {
        grows_at: Ms::from_seconds(100),
    };
    explorer(&mut sim).stage = child;
    refused(&mut sim, 0, 0, "resident_is_child");
    explorer(&mut sim).stage = Stage::Adult;
    explorer(&mut sim).pregnancy = Some(Pregnancy {
        father: ResidentId(4),
        father_rarity: None,
        due: Ms::from_seconds(100),
        father_pet_bonus: 0,
    });
    refused(&mut sim, 0, 0, "resident_pregnant");
    explorer(&mut sim).pregnancy = None;
    refused(&mut sim, 16, 0, "carry_limit");
    refused(&mut sim, 0, 16, "carry_limit");
    refused(&mut sim, 11, 0, "not_enough_resource");
    refused(&mut sim, 0, 11, "not_enough_resource");
    sim.rules_mut().outside.as_mut().unwrap().max_explorers = 0;
    refused(&mut sim, 0, 0, "exploration_limit");
    sim.rules_mut().outside.as_mut().unwrap().max_explorers = 1;
    start(&mut sim, 0, 0).unwrap();
    refused(&mut sim, 0, 0, "resident_away");
}

#[test]
fn a_resident_outside_takes_no_other_command() {
    let mut sim = sim();
    start(&mut sim, 0, 0).unwrap();
    let resident = EXPLORER;
    let room = RoomId(1);
    for command in [
        Command::AssignResident {
            resident,
            room: Some(room),
        },
        Command::SwapResident { resident, room },
        Command::EvictResident { resident },
        Command::UseMedkit { resident },
        Command::UseAntirad { resident },
        Command::UnequipItem {
            resident,
            slot: crate::model::EquipSlot::Weapon,
        },
    ] {
        let error = sim.apply(command).unwrap_err();
        assert_eq!(error, CommandError::ResidentAway { resident });
    }
}

#[test]
fn a_round_is_played_every_minute() {
    let mut sim = sim();
    start(&mut sim, 0, 0).unwrap();
    sim.advance(Ms::from_millis(59_900));
    assert_eq!(sim.state().expedition(EXPLORER).unwrap().rounds(), 0);
    sim.advance(Ms::from_millis(100));
    assert_eq!(sim.state().expedition(EXPLORER).unwrap().rounds(), 1);
    sim.advance(Ms::from_seconds(600));
    assert_eq!(sim.state().expedition(EXPLORER).unwrap().rounds(), 11);
}

#[test]
fn a_round_irradiates_by_the_stamina() {
    // 800 × 100 / (100 + 5 × 8) = 80 000 / 140 = 571 milli-points.
    let mut sim = sim();
    set(&mut sim, "test:stamina", 5);
    explorer(&mut sim).health = units(100);
    start(&mut sim, 0, 0).unwrap();
    sim.run_system(|ctx| {
        let def = ctx.registry.exploration().unwrap().clone();
        let explorer = Explorer {
            resident: EXPLORER,
            hours: 0,
            medkits: 0,
            antirads: 0,
            stamina: 5,
            acuity: 0,
            luck: 0,
            won: false,
            pet: None,
        };
        irradiate(ctx, &def, &explorer);
    });
    let person = sim.state().resident(EXPLORER).unwrap();
    assert_eq!(person.radiation(), Milli::from_millis(571));
    // The health follows the effective maximum: 100 − 0.571.
    assert_eq!(person.health(), Milli::from_millis(99_429));
}

#[test]
fn the_acuity_raises_the_chance_of_a_find() {
    let registry = crate::test_support::fixture_registry("test_minimal");
    let def = registry.exploration().unwrap();
    // 22 × (100 + 5 × 4) / 100 = 22 × 120 / 100 = 26.
    assert_eq!(encounter_weights(def, 5, 0), [45, 25, 26, 8]);
    assert_eq!(encounter_weights(def, 0, 0), [45, 25, 22, 8]);
}

#[test]
fn a_long_exploration_brings_cells_and_experience() {
    let mut sim = sim();
    set(&mut sim, "test:stamina", 10);
    set(&mut sim, "test:fortune", 0);
    explorer(&mut sim).health = units(100);
    start(&mut sim, 10, 0).unwrap();
    sim.advance(Ms::from_seconds(1_200));
    let state = sim.state();
    let expedition = state.expedition(EXPLORER).unwrap();
    assert_eq!(expedition.rounds(), 20);
    // 20 rounds of 1 to 4 cells without fortune, plus the events.
    let cells = expedition.loot().resources()[&id("test:cells")];
    assert!(cells >= units(20), "{cells:?}");
}

#[test]
fn care_is_used_at_the_thresholds() {
    // Maximum 100, radiation 40 (at the 40 % threshold): an anti-rad. Effective maximum then
    // 95 (5 of radiation left), threshold 35 % of it = 33.25: health 33.25 takes a medkit,
    // 33.251 does not.
    for (health, medkits_left) in [(33_250, 0), (33_251, 1)] {
        let mut sim = sim();
        start(&mut sim, 1, 1).unwrap();
        let person = explorer(&mut sim);
        person.radiation = units(40);
        person.health = Milli::from_millis(health);
        sim.run_system(|ctx| {
            let rules = ctx.registry.rules().outside.clone().unwrap();
            let mut current = Explorer {
                resident: EXPLORER,
                hours: 0,
                medkits: 1,
                antirads: 1,
                stamina: 0,
                acuity: 0,
                luck: 0,
                won: false,
                pet: None,
            };
            care(ctx, &rules, &mut current);
            assert_eq!(current.antirads, 0);
            ctx.events.push(SimEvent::ExplorationStarted {
                resident: ResidentId(current.medkits),
            });
        });
        let last = sim.drain_events().pop();
        let left = ResidentId(medkits_left);
        assert_eq!(last, Some(SimEvent::ExplorationStarted { resident: left }));
        // antirad_remove 35 % of 100 = 35 removed: 5 left.
        assert_eq!(explorer(&mut sim).radiation(), units(5));
    }
}

#[test]
fn an_explorer_who_falls_keeps_its_loot() {
    let mut sim = sim();
    start(&mut sim, 0, 0).unwrap();
    let max = units(100);
    sim.state_mut()
        .expeditions
        .get_mut(&EXPLORER)
        .unwrap()
        .loot
        .add_resource(id("test:cells"), units(7));
    explorer(&mut sim).radiation = max;
    sim.drain_events();
    sim.advance(Ms::from_seconds(60));
    let events = sim.drain_events();
    assert!(events.contains(&SimEvent::ResidentDied { resident: EXPLORER }));
    assert!(events.contains(&SimEvent::ExplorerFell { resident: EXPLORER }));
    let state = sim.state();
    assert_eq!(state.resident(EXPLORER), None);
    let fallen = state.fallen_resident(EXPLORER).unwrap();
    assert_eq!(fallen.place(), Some(FallenPlace::Outside));
    assert_eq!(fallen.resident().away(), None);
    let expedition = state.expedition(EXPLORER).unwrap();
    // 60 s out × 0.5 = 30 s of way back.
    let return_after = Ms::from_seconds(30);
    assert_eq!(expedition.phase(), ExpeditionPhase::Fallen { return_after });
    assert_eq!(expedition.loot().resources()[&id("test:cells")], units(7));
    assert_eq!(state.away_count(), 0);
    // Withdrawing the body erases the exploration.
    sim.apply(Command::DismissFallen { resident: EXPLORER })
        .unwrap();
    assert_eq!(sim.state().expedition(EXPLORER), None);
}

/// The exchanges of § 11.3.1 one by one.
fn step_by_step(fight: Fight) -> FightEnd {
    let mut now = fight;
    let end = |outcome, now: Fight| FightEnd {
        outcome,
        health: now.health,
        medkits: now.medkits,
    };
    for _ in 0..fight.exchanges {
        now.enemy -= now.hit;
        if now.enemy <= Milli::ZERO {
            return end(Outcome::Won, now);
        }
        now.health = (now.health - now.enemy_hit).max(Milli::ZERO);
        if now.health == Milli::ZERO {
            return end(Outcome::Fallen, now);
        }
        if now.medkits > 0 && now.health <= now.threshold {
            now.health += now.medkit.min(now.ceiling - now.health).max(Milli::ZERO);
            now.medkits -= 1;
        }
    }
    end(Outcome::Fled, now)
}

#[test]
fn a_fight_by_hand() {
    // Enemy of 45, hit 6 per exchange: 8 exchanges. It deals 2 045 per exchange (3 to 6
    // every 2.2 s): the resident takes 7 of them: 40 − 7 × 2.045 = 25.685.
    let fight = Fight {
        enemy: units(45),
        hit: units(6),
        enemy_hit: Milli::from_millis(2_045),
        health: units(40),
        threshold: units(10),
        ceiling: units(100),
        medkit: units(40),
        medkits: 0,
        exchanges: 120,
    };
    let end = FightEnd {
        outcome: Outcome::Won,
        health: Milli::from_millis(25_685),
        medkits: 0,
    };
    assert_eq!(resolve(fight), end);
    assert_eq!(step_by_step(fight), end);
}

prop_compose! {
    fn fights()(
        enemy in 1..200_000_i64,
        hit in 1_000..20_000_i64,
        enemy_hit in 0..12_000_i64,
        ceiling in 1_000..200_000_i64,
        health in 1..200_000_i64,
        threshold in 0..10_000_u32,
        medkit in 0..80_000_i64,
        medkits in 0..6_u32,
        exchanges in 0..150_u32,
    ) -> Fight {
        let ceiling = Milli::from_millis(ceiling);
        Fight {
            enemy: Milli::from_millis(enemy),
            hit: Milli::from_millis(hit),
            enemy_hit: Milli::from_millis(enemy_hit),
            health: Milli::from_millis(health).min(ceiling),
            threshold: ceiling.scale_bp(Bp::from_bp(threshold)),
            ceiling,
            medkit: Milli::from_millis(medkit),
            medkits,
            exchanges,
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn fights_by_segments_are_the_exchanges_one_by_one(fight in fights()) {
        prop_assert_eq!(resolve(fight), step_by_step(fight));
    }
}

#[test]
fn outside_one_does_not_consume_heal_or_change_its_morale() {
    let mut sim = sim();
    explorer(&mut sim).morale = 80;
    explorer(&mut sim).health = units(50);
    start(&mut sim, 0, 0).unwrap();
    let food = sim.state().stock(&id("test:food"));
    // Before the first round: 59 s, 5 present × 3 per hour = 15 × 59 / 3 600 = 0.245.
    sim.advance(Ms::from_seconds(59));
    let eaten = food - sim.state().stock(&id("test:food"));
    assert_eq!(eaten, Milli::from_millis(245));
    assert_eq!(explorer(&mut sim).health(), units(50));
    sim.advance(Ms::from_seconds(1));
    assert_eq!(explorer(&mut sim).morale(), 80);
}

#[test]
fn rounds_are_the_same_in_game_and_offline() {
    let play = |offline: bool| {
        let mut sim = sim();
        // The incidents, which only happen in game, would draw from the same generator.
        sim.rules_mut().incident_grace = Ms::from_seconds(1_000_000);
        explorer(&mut sim).health = units(100);
        start(&mut sim, 5, 5).unwrap();
        let hour = Ms::from_seconds(3_600);
        if offline {
            sim.catch_up(hour);
        } else {
            sim.advance(hour);
        }
        let expedition = sim.state().expedition(EXPLORER).cloned();
        let person = sim
            .state()
            .resident(EXPLORER)
            .map(|p| (p.health, p.radiation, p.xp));
        (expedition, person, sim.rng().clone())
    };
    assert_eq!(play(false), play(true));
}

fn recall(sim: &mut Simulation) -> Result<(), CommandError> {
    sim.apply(Command::RecallExplorer { resident: EXPLORER })
}

fn phase(sim: &Simulation) -> ExpeditionPhase {
    sim.state().expedition(EXPLORER).unwrap().phase()
}

#[test]
fn the_way_back_lasts_half_of_the_time_out() {
    // 2 h 0 min 30 s out = 7 230 000 ms; × 0.5 = 3 615 000 ms.
    let out = Ms::from_millis(7_230_000);
    assert_eq!(
        return_duration(out, Bp::from_bp(5_000)),
        Ms::from_millis(3_615_000)
    );
    let mut sim = sim();
    start(&mut sim, 2, 1).unwrap();
    // Rounds up to the millisecond: 100 ms × 0.3333 = 33.33.
    sim.rules_mut().outside.as_mut().unwrap().return_ratio = Bp::from_bp(3_333);
    sim.advance(Ms::from_millis(100));
    sim.drain_events();
    recall(&mut sim).unwrap();
    let arrives_at = Ms::from_millis(134);
    assert_eq!(phase(&sim), ExpeditionPhase::Returning { arrives_at });
    assert_eq!(
        sim.drain_events(),
        [SimEvent::ExplorerRecalled {
            resident: EXPLORER,
            arrives_at
        }]
    );
    let error = recall(&mut sim).unwrap_err();
    assert_eq!(error.code(), "already_returning");
}

#[test]
fn an_explorer_comes_home_with_its_loot_and_care() {
    let mut sim = sim();
    start(&mut sim, 2, 1).unwrap();
    let expedition = sim.state_mut().expeditions.get_mut(&EXPLORER).unwrap();
    expedition.loot.add_resource(id("test:cells"), units(40));
    // The inventory holds 4: the fifth item becomes scrap.
    for _ in 0..5 {
        expedition.loot.add(Loot::Item {
            item: id("test:wire"),
        });
    }
    sim.advance(Ms::from_seconds(20));
    recall(&mut sim).unwrap();
    let cells = sim.state().stock(&id("test:cells"));
    sim.drain_events();
    // Back after 10 s, no round meanwhile.
    sim.advance(Ms::from_seconds(10));
    let events = sim.drain_events();
    assert!(events.contains(&SimEvent::ExplorerReturned { resident: EXPLORER }));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::ItemScrapped { .. }))
    );
    let state = sim.state();
    assert_eq!(phase(&sim), ExpeditionPhase::Returned);
    assert_eq!(state.resident(EXPLORER).unwrap().away(), None);
    assert_eq!(state.resident(EXPLORER).unwrap().room(), None);
    assert_eq!(state.stock(&id("test:cells")), cells + units(40));
    assert_eq!(state.stock(&id("test:medkit")), units(10));
    assert_eq!(state.stock(&id("test:antirad")), units(10));
    assert_eq!(crate::queries::inventory(state).len(), 4);
    assert_eq!(state.expedition(EXPLORER).unwrap().rounds(), 0);
    assert_eq!(recall(&mut sim).unwrap_err().code(), "not_exploring");
    // The report stays until it is cleared.
    let clear = Command::ClearExpeditionReport { resident: EXPLORER };
    sim.apply(clear.clone()).unwrap();
    assert_eq!(sim.state().expedition(EXPLORER), None);
    let error = sim.apply(clear).unwrap_err();
    assert_eq!(error.code(), "no_report");
    let error = sim.apply(Command::RecallExplorer {
        resident: ResidentId(99),
    });
    assert_eq!(error.unwrap_err().code(), "unknown_resident");
}

#[test]
fn a_new_departure_erases_the_previous_report() {
    let mut sim = sim();
    start(&mut sim, 0, 0).unwrap();
    sim.advance(Ms::from_seconds(10));
    recall(&mut sim).unwrap();
    sim.advance(Ms::from_seconds(10));
    assert_eq!(phase(&sim), ExpeditionPhase::Returned);
    start(&mut sim, 0, 0).unwrap();
    assert_eq!(phase(&sim), ExpeditionPhase::Outbound);
}

#[test]
fn a_revived_explorer_comes_home_with_its_loot() {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    sim.rules_mut().incident_grace = Ms::from_seconds(1_000_000);
    sim.state_mut()
        .stocks
        .insert(id("test:cells"), units(1_000));
    let resident = ResidentId(3);
    sim.apply(Command::StartExploration {
        resident,
        medkits: 0,
        antirads: 0,
    })
    .unwrap();
    sim.state_mut()
        .residents
        .get_mut(&resident)
        .unwrap()
        .radiation = units(100);
    sim.advance(Ms::from_seconds(60));
    // Fallen at the first round, 60 s out: half of it to come back.
    let return_after = Ms::from_seconds(30);
    let phase = sim.state().expedition(resident).unwrap().phase();
    assert_eq!(phase, ExpeditionPhase::Fallen { return_after });
    sim.advance(Ms::from_seconds(100));
    sim.apply(Command::ReviveResident { resident }).unwrap();
    let arrives_at = Ms::from_seconds(190);
    let phase = sim.state().expedition(resident).unwrap().phase();
    assert_eq!(phase, ExpeditionPhase::Returning { arrives_at });
    assert_eq!(sim.state().away_count(), 1);
    sim.drain_events();
    sim.advance(Ms::from_seconds(30));
    assert!(
        sim.drain_events()
            .contains(&SimEvent::ExplorerReturned { resident })
    );
    assert_eq!(sim.state().resident(resident).unwrap().away(), None);
}

/// The round state of the explorer, with a pet of `bonus` worth `value`.
fn with_pet(bonus: PetBonus, value: u32) -> Explorer {
    Explorer {
        resident: EXPLORER,
        hours: 0,
        medkits: 0,
        antirads: 0,
        stamina: 5,
        acuity: 0,
        luck: 0,
        won: false,
        pet: Some((bonus, Bp::from_bp(value))),
    }
}

#[test]
fn explore_find_multiplies_the_weight_of_the_finds() {
    let sim = sim();
    let def = sim.registry().exploration().unwrap().clone();
    // Finds weigh 22 without acuity; with the pet 22 × 1.5 = 33.
    let find = with_pet(PetBonus::ExploreFind, 5_000);
    assert_eq!(
        encounter_weights(&def, 0, pet(&find, PetBonus::ExploreFind))[2],
        33
    );
    let other = with_pet(PetBonus::Damage, 5_000);
    assert_eq!(
        encounter_weights(&def, 0, pet(&other, PetBonus::ExploreFind))[2],
        22
    );
}

#[test]
fn explore_cells_multiplies_the_currency_of_a_round() {
    let found = |value| {
        let mut sim = sim();
        start(&mut sim, 0, 0).unwrap();
        let def = sim.registry().exploration().unwrap().clone();
        let mut explorer = with_pet(PetBonus::ExploreCells, value);
        cells(&mut sim.context(), &def, &mut explorer);
        let expedition = sim.state().expedition(EXPLORER).unwrap();
        expedition.loot().resources[&id("test:cells")]
    };
    // The same draw, doubled.
    assert_eq!(found(10_000), found(0) * 2);
}

#[test]
fn radiation_resist_divides_the_radiation_of_a_round() {
    let mut sim = sim();
    start(&mut sim, 0, 0).unwrap();
    let def = sim.registry().exploration().unwrap().clone();
    let explorer = with_pet(PetBonus::RadiationResist, 2_500);
    irradiate(&mut sim.context(), &def, &explorer);
    // 800 × 100 / (100 + 5 × 8) = 571, / 1.25 = 456.8, rounded down.
    let person = sim.state().resident(EXPLORER).unwrap();
    assert_eq!(person.radiation(), Milli::from_millis(456));
}

#[test]
fn damage_and_resistance_change_the_fights_outside() {
    let mut sim = sim();
    set(&mut sim, "test:vigor", 3);
    start(&mut sim, 0, 0).unwrap();
    let def = sim.registry().exploration().unwrap().clone();
    let rules = sim.registry().rules().outside.clone().unwrap();
    let enemy = sim.registry().enemy(&id("test:dog")).unwrap().clone();
    let mut fight = |bonus| {
        let explorer = with_pet(bonus, 2_500);
        fight_of(&sim.context(), &def, &rules, &enemy, &explorer).unwrap()
    };
    let plain = fight(PetBonus::XpGain);
    let strong = fight(PetBonus::Damage);
    assert_eq!(strong.hit, plain.hit.scale_bp(Bp::from_bp(12_500)));
    assert_eq!(strong.enemy_hit, plain.enemy_hit);
    let tough = fight(PetBonus::DamageResist);
    let resisted = plain.enemy_hit.as_millis() * 4 / 5;
    assert_eq!(tough.enemy_hit, Milli::from_millis(resisted));
    assert_eq!(tough.hit, plain.hit);
}

#[test]
fn return_speed_divides_the_way_back() {
    let mut sim = sim();
    start(&mut sim, 0, 0).unwrap();
    sim.advance(Ms::from_seconds(600));
    crate::systems::pets_tests::pet(&mut sim, EXPLORER, PetBonus::ReturnSpeed, 2_500);
    // 600 s out, 300 s back, 240 s with the pet.
    let back = Some(Ms::from_seconds(240));
    let shown = crate::queries::recall_duration(sim.state(), sim.registry(), EXPLORER);
    assert_eq!(shown, back);
    sim.apply(Command::RecallExplorer { resident: EXPLORER })
        .unwrap();
    let arrives_at = Ms::from_seconds(840);
    let phase = sim.state().expedition(EXPLORER).unwrap().phase();
    assert_eq!(phase, ExpeditionPhase::Returning { arrives_at });
}
