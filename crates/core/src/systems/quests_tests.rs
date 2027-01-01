use super::*;
use crate::Command;
use crate::error::CommandError;
use crate::model::{Away, Fighter, Stage};
use crate::offline::{OfflineQuest, QuestResult};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};

const TEAM: [ResidentId; 2] = [ResidentId(3), ResidentId(4)];

/// `test_minimal` with an office (level 1) on columns 4 to 6 and medkits.
fn sim() -> Simulation {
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
    sim.drain_events();
    sim
}

fn start(sim: &mut Simulation, quest: &str, medkits: u32) -> Result<(), CommandError> {
    sim.apply(Command::StartQuest {
        quest: id(quest),
        team: TEAM.to_vec(),
        medkits,
    })
}

fn team(sim: &Simulation) -> TeamId {
    sim.state().quest_teams().next().unwrap().id()
}

fn phase(sim: &Simulation) -> QuestPhase {
    sim.state().quest_teams().next().unwrap().phase().clone()
}

fn resident(sim: &mut Simulation, resident: ResidentId) -> &mut crate::model::Resident {
    sim.state_mut().residents.get_mut(&resident).unwrap()
}

fn seconds(sim: &mut Simulation, seconds: u64) {
    sim.advance(Ms::from_seconds(seconds));
}

#[test]
fn quests_are_refused_in_the_order_of_the_rules() {
    let mut without = fixture_sim("test_minimal");
    let error = start(&mut without, "test:nothing", 0).unwrap_err();
    assert_eq!(error.code(), "unknown_quest");
    let error = start(&mut without, "test:errand", 0).unwrap_err();
    assert_eq!(error.code(), "no_quest_office");
    let mut sim = sim();
    let refused = |sim: &mut Simulation, team: &[u32], quest: &str, medkits, code: &str| {
        let before = sim.state().hash();
        let error = sim
            .apply(Command::StartQuest {
                quest: id(quest),
                team: team.iter().map(|&r| ResidentId(r)).collect(),
                medkits,
            })
            .unwrap_err();
        assert_eq!(error.code(), code, "{error}");
        assert_eq!(sim.state().hash(), before);
    };
    refused(&mut sim, &[3], "test:talk", 0, "quest_unavailable");
    for team in [&[][..], &[3, 3], &[3, 4, 5]] {
        refused(&mut sim, team, "test:errand", 0, "invalid_team");
    }
    refused(&mut sim, &[99], "test:errand", 0, "unknown_resident");
    resident(&mut sim, ResidentId(3)).stage = Stage::Child {
        grows_at: Ms::from_seconds(100),
    };
    refused(&mut sim, &[3], "test:errand", 0, "resident_is_child");
    resident(&mut sim, ResidentId(3)).stage = Stage::Adult;
    refused(&mut sim, &[3], "test:errand", 16, "carry_limit");
    refused(&mut sim, &[3], "test:errand", 6, "not_enough_resource");
    start(&mut sim, "test:errand", 0).unwrap();
    // One slot at level 1; the quest is in progress.
    refused(&mut sim, &[5], "test:errand", 0, "quest_unavailable");
    refused(&mut sim, &[5], "test:first", 0, "quest_slots_full");
}

#[test]
fn an_errand_goes_from_the_office_to_the_rewards() {
    let mut sim = sim();
    start(&mut sim, "test:errand", 2).unwrap();
    let id_of_team = team(&sim);
    assert_eq!(
        sim.drain_events(),
        [SimEvent::QuestStarted {
            team: id_of_team,
            quest: id("test:errand")
        }]
    );
    let state = sim.state();
    assert_eq!(state.stock(&id("test:medkit")), units(3));
    assert_eq!(state.away_count(), 2);
    for member in TEAM {
        let away = state.resident(member).unwrap().away();
        assert_eq!(away, Some(Away::Quest { team: id_of_team }));
    }
    // `near` is 90 s away; the default options are taken 30 s after each room.
    let arrives_at = Ms::from_seconds(90);
    assert_eq!(phase(&sim), QuestPhase::Outbound { arrives_at });
    seconds(&mut sim, 90);
    let until = Ms::from_seconds(120);
    assert_eq!(phase(&sim), QuestPhase::Dialogue { room: 0, until });
    seconds(&mut sim, 30);
    let until = Ms::from_seconds(135);
    assert_eq!(phase(&sim), QuestPhase::Walking { room: 1, until });
    seconds(&mut sim, 45);
    let arrives_at = Ms::from_seconds(255);
    let outcome = QuestOutcome::Completed;
    assert_eq!(
        phase(&sim),
        QuestPhase::Returning {
            arrives_at,
            outcome
        }
    );
    let cells = sim.state().stock(&id("test:cells"));
    let xp = sim.state().resident(TEAM[0]).unwrap().xp();
    sim.drain_events();
    seconds(&mut sim, 90);
    let events = sim.drain_events();
    assert!(events.contains(&SimEvent::QuestCompleted {
        team: id_of_team,
        quest: id("test:errand")
    }));
    assert!(events.contains(&SimEvent::PlanLearned {
        recipe: id("test:blade")
    }));
    let state = sim.state();
    // 100 of reward and 40 of the shelf.
    assert_eq!(state.stock(&id("test:cells")), cells + units(140));
    assert_eq!(state.stock(&id("test:medkit")), units(5));
    assert_eq!(state.resident(TEAM[0]).unwrap().xp(), xp + 20);
    assert_eq!(state.resident(TEAM[0]).unwrap().away(), None);
    // One wire or gear from the room and one from the reward.
    assert_eq!(crate::queries::inventory(state).len(), 2);
    assert_eq!(state.quest_teams().count(), 0);
    let record = crate::queries::quest_record(state, &id("test:errand")).unwrap();
    assert_eq!(
        (record.successes, record.last_success),
        (1, Ms::from_seconds(255))
    );
}

#[test]
fn a_quest_is_the_same_offline() {
    let play = |offline: bool| {
        let mut sim = sim();
        start(&mut sim, "test:errand", 1).unwrap();
        if offline {
            let report = sim.catch_up(Ms::from_seconds(600));
            let quest = id("test:errand");
            let result = QuestResult::Completed;
            assert_eq!(report.quests, [OfflineQuest { quest, result }]);
            assert_eq!(report.consumed.get(&id("test:cells")), None);
        } else {
            seconds(&mut sim, 600);
        }
        let state = sim.state();
        let residents: Vec<_> = TEAM
            .iter()
            .map(|&r| state.resident(r).map(|p| (p.xp(), p.health(), p.away())))
            .collect();
        let items: Vec<_> = state.items().cloned().collect();
        let record = crate::queries::quest_record(state, &id("test:errand")).copied();
        (residents, items, record, sim.rng().clone())
    };
    assert_eq!(play(false), play(true));
}

#[test]
fn a_check_follows_the_best_aptitude() {
    // 5 000 + (6 − 8) × 1 000 = 3 000.
    assert_eq!(check_chance(6, 8), Bp::from_bp(3_000));
    assert_eq!(check_chance(8, 8), Bp::from_bp(5_000));
    assert_eq!(check_chance(1, 20), Bp::from_bp(500));
    assert_eq!(check_chance(20, 1), Bp::from_bp(9_500));
}

/// The errand waiting at its first dialogue, with the vigor `vigor` for both members.
fn at_the_door(vigor: u32) -> Simulation {
    let mut sim = sim();
    for member in TEAM {
        let person = resident(&mut sim, member);
        person.aptitudes.insert(id("test:vigor"), vigor);
    }
    start(&mut sim, "test:errand", 0).unwrap();
    seconds(&mut sim, 90);
    sim.drain_events();
    sim
}

#[test]
fn a_choice_settles_the_dialogue() {
    let mut sim = at_the_door(1);
    let team = team(&sim);
    let choose = |option| Command::QuestChoose { team, option };
    let error = sim.apply(choose(2)).unwrap_err();
    assert_eq!(error, CommandError::UnknownOption { option: 2 });
    sim.apply(choose(0)).unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::QuestDialogueResolved {
            team,
            option: 0,
            success: true
        }]
    );
    assert_eq!(sim.apply(choose(0)).unwrap_err().code(), "no_dialogue");
    let error = sim
        .apply(Command::QuestChoose {
            team: TeamId(999),
            option: 0,
        })
        .unwrap_err();
    assert_eq!(error.code(), "unknown_team");
}

#[test]
fn a_team_without_living_member_fails_its_quest() {
    // Vigor 1 against 8: 500 bp; the seed makes it fail.
    let mut sim = at_the_door(1);
    let team = team(&sim);
    sim.apply(Command::QuestChoose { team, option: 1 }).unwrap();
    let events = sim.drain_events();
    assert!(events.contains(&SimEvent::QuestDialogueResolved {
        team,
        option: 1,
        success: false
    }));
    for resident in TEAM {
        assert!(events.contains(&SimEvent::ResidentDied { resident }));
        let fallen = sim.state().fallen_resident(resident).unwrap();
        assert_eq!(fallen.place(), Some(FallenPlace::Outside));
    }
    let quest = id("test:errand");
    assert!(events.contains(&SimEvent::QuestFailed { team, quest }));
    assert_eq!(sim.state().quest_teams().count(), 0);
    assert_eq!(sim.state().away_count(), 0);
}

#[test]
fn the_body_of_a_member_comes_back_with_the_team() {
    let mut sim = sim();
    start(&mut sim, "test:errand", 0).unwrap();
    let id_of_team = team(&sim);
    sim.run_system(|ctx| {
        let team = ctx.state.quest_teams().next().unwrap().id();
        hurt(ctx, team, TEAM[0], units(500));
        assert!(!fail_if_decimated(ctx, team));
    });
    let place = sim.state().fallen_resident(TEAM[0]).unwrap().place();
    assert_eq!(place, Some(FallenPlace::Quest { team: id_of_team }));
    assert_eq!(sim.state().away_count(), 1);
    seconds(&mut sim, 600);
    let fallen = sim.state().fallen_resident(TEAM[0]).unwrap();
    assert_eq!(fallen.place(), None);
}

#[test]
fn an_abandoned_quest_comes_home_without_reward() {
    let mut sim = sim();
    start(&mut sim, "test:errand", 1).unwrap();
    let team = team(&sim);
    seconds(&mut sim, 10);
    let cells = sim.state().stock(&id("test:cells"));
    let abandon = Command::AbandonQuest { team };
    sim.apply(abandon.clone()).unwrap();
    // The whole way again: 10 + 90 s.
    let arrives_at = Ms::from_seconds(100);
    let outcome = QuestOutcome::Abandoned;
    assert_eq!(
        phase(&sim),
        QuestPhase::Returning {
            arrives_at,
            outcome
        }
    );
    let error = sim.apply(abandon.clone()).unwrap_err();
    assert_eq!(error.code(), "quest_returning");
    sim.drain_events();
    seconds(&mut sim, 90);
    let quest = id("test:errand");
    assert!(
        sim.drain_events()
            .contains(&SimEvent::QuestAbandoned { team, quest })
    );
    assert_eq!(sim.state().stock(&id("test:cells")), cells);
    assert_eq!(sim.state().stock(&id("test:medkit")), units(5));
    assert_eq!(sim.apply(abandon).unwrap_err().code(), "unknown_team");
}

#[test]
fn a_member_is_healed_with_the_medkits_of_the_team() {
    let mut sim = sim();
    start(&mut sim, "test:errand", 1).unwrap();
    let team = team(&sim);
    let medkit = |resident| Command::QuestUseMedkit { team, resident };
    let outsider = sim.apply(medkit(ResidentId(5))).unwrap_err();
    assert_eq!(outsider.code(), "not_in_team");
    resident(&mut sim, TEAM[0]).health = units(1_000);
    assert_eq!(
        sim.apply(medkit(TEAM[0])).unwrap_err().code(),
        "not_injured"
    );
    for member in TEAM {
        resident(&mut sim, member).health = units(10);
    }
    sim.drain_events();
    sim.apply(medkit(TEAM[0])).unwrap();
    // 40 % of 100.
    assert_eq!(
        sim.drain_events(),
        [SimEvent::MedkitUsed {
            resident: TEAM[0],
            healed: units(40)
        }]
    );
    let error = sim.apply(medkit(TEAM[1])).unwrap_err();
    assert_eq!(error.code(), "no_medkit_left");
}

#[test]
fn a_dialogue_can_skip_the_fight_or_add_enemies() {
    // `talk`: speak (charm 8) skips the fight of one dog, else a brute joins.
    for (charm, foes) in [(20, 0), (0, 2)] {
        let mut sim = sim();
        sim.state_mut().max_population_reached = 8;
        let room = sim
            .state()
            .rooms()
            .find(|r| r.def() == &id("test:office"))
            .map(crate::model::Room::id)
            .unwrap();
        sim.apply(Command::UpgradeRoom { room }).unwrap();
        sim.state_mut().quests_done.insert(
            id("test:first"),
            QuestRecord {
                day: None,
                successes: 1,
                last_success: Ms::ZERO,
            },
        );
        sim.rules_mut();
        for member in TEAM {
            let person = resident(&mut sim, member);
            person.aptitudes.insert(id("test:charm"), charm);
        }
        start(&mut sim, "test:talk", 0).unwrap();
        // `far` is 600 s away.
        seconds(&mut sim, 600);
        let team = team(&sim);
        sim.drain_events();
        sim.apply(Command::QuestChoose { team, option: 0 }).unwrap();
        match phase(&sim) {
            QuestPhase::Walking { room, .. } => assert_eq!((room, foes), (1, 0)),
            QuestPhase::Combat(combat) => assert_eq!(combat.foes().len(), foes),
            other => panic!("{other:?}"),
        }
    }
}

/// Pays the revival of `member`.
fn revive(sim: &mut Simulation, member: ResidentId) {
    sim.apply(Command::ReviveResident { resident: member })
        .unwrap();
}

#[test]
fn a_member_revived_after_a_lost_quest_comes_home_alone() {
    let mut sim = at_the_door(1);
    let team = team(&sim);
    sim.apply(Command::QuestChoose { team, option: 1 }).unwrap();
    revive(&mut sim, TEAM[0]);
    let state = sim.state();
    assert_eq!(
        state.resident(TEAM[0]).unwrap().away(),
        Some(Away::Exploring)
    );
    assert_eq!(state.resident(TEAM[0]).unwrap().health(), units(100));
    // `near` is 90 s away, and the choice was made at 90 s.
    let expedition = state.expedition(TEAM[0]).unwrap();
    let arrives_at = Ms::from_seconds(180);
    assert_eq!(
        expedition.phase(),
        ExpeditionPhase::Returning { arrives_at }
    );
    sim.drain_events();
    seconds(&mut sim, 90);
    let resident = TEAM[0];
    assert!(
        sim.drain_events()
            .contains(&SimEvent::ExplorerReturned { resident })
    );
    assert_eq!(sim.state().resident(resident).unwrap().away(), None);
    // The other body is withdrawn: nothing is left of it.
    sim.apply(Command::DismissFallen { resident: TEAM[1] })
        .unwrap();
    assert_eq!(sim.state().expedition(TEAM[1]), None);
}

#[test]
fn a_member_revived_during_the_quest_joins_it_again() {
    let mut sim = sim();
    start(&mut sim, "test:errand", 0).unwrap();
    let id_of_team = team(&sim);
    sim.run_system(|ctx| {
        let team = ctx.state.quest_teams().next().unwrap().id();
        hurt(ctx, team, TEAM[1], units(500));
    });
    revive(&mut sim, TEAM[1]);
    let person = sim.state().resident(TEAM[1]).unwrap();
    assert_eq!(person.away(), Some(Away::Quest { team: id_of_team }));
    assert_eq!(person.health(), units(100));
    assert_eq!(sim.state().away_count(), 2);
}

#[test]
fn a_member_revived_in_a_fight_attacks_one_interval_later() {
    let mut sim = sim();
    sim.state_mut().max_population_reached = 8;
    start(&mut sim, "test:errand", 0).unwrap();
    let id_of_team = team(&sim);
    // Fallen before the fight, so not among the fighters.
    sim.run_system(|ctx| {
        let team = ctx.state.quest_teams().next().unwrap().id();
        hurt(ctx, team, TEAM[0], units(500));
        let registry = ctx.registry;
        let quest = registry.quest(&ContentId::parse("test:first").unwrap());
        fight(ctx, team, quest.unwrap(), 0, &[], ctx.state.time);
    });
    revive(&mut sim, TEAM[0]);
    let QuestPhase::Combat(combat) = phase(&sim) else {
        panic!("{:?}", phase(&sim));
    };
    let order: Vec<ResidentId> = combat.fighters().iter().map(Fighter::resident).collect();
    assert_eq!(order, TEAM);
    let person = sim.state().resident(TEAM[0]).unwrap();
    let registry = sim.registry();
    let quests = registry.rules().quests.as_ref().unwrap();
    let interval = quest_combat::attack_interval(registry, quests, person);
    assert_eq!(combat.fighters()[0].next_attack(), interval);
    assert_eq!(sim.state().quest_team(id_of_team).unwrap().members(), TEAM);
}
