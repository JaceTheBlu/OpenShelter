use super::*;
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};

const FIRST: ResidentId = ResidentId(3);
const SECOND: ResidentId = ResidentId(4);

/// `test_minimal`, whose explorer needs level 10, 80 % of its health, 10 medkits and 5
/// anti-rad.
fn sim() -> Simulation {
    fixture_sim("test_minimal")
}

fn reasons(risk: &Risk) -> Vec<&'static str> {
    risk.factors.iter().map(|f| f.reason.name()).collect()
}

fn explore(sim: &Simulation, medkits: u32, antirads: u32) -> Risk {
    expedition_risk(sim.state(), sim.registry(), FIRST, medkits, antirads).unwrap()
}

fn veteran(sim: &mut Simulation, resident: ResidentId) {
    let person = sim.state_mut().residents.get_mut(&resident).unwrap();
    person.level = 10;
}

#[test]
fn a_new_explorer_without_care_runs_a_high_risk() {
    let sim = sim();
    let risk = explore(&sim, 0, 0);
    assert_eq!(risk.level, RiskLevel::High);
    let found = reasons(&risk);
    assert_eq!(found[0], "low_level");
    assert!(found.contains(&"few_medkits") && found.contains(&"few_antirads"));
    assert_eq!(risk.factors[0].resident, Some(FIRST));
    assert_eq!((risk.factors[0].value, risk.factors[0].needed), (1, 10));
}

#[test]
fn a_supplied_veteran_runs_none_and_the_health_counts() {
    let mut sim = sim();
    veteran(&mut sim, FIRST);
    sim.rules_mut().equipment = None;
    let risk = explore(&sim, 10, 5);
    assert_eq!((risk.level, risk.factors.len()), (RiskLevel::Safe, 0));
    assert_eq!(explore(&sim, 9, 5).level, RiskLevel::Warning);

    let person = sim.state_mut().residents.get_mut(&FIRST).unwrap();
    person.health = units(50);
    let risk = explore(&sim, 10, 5);
    assert_eq!(risk.level, RiskLevel::Warning);
    assert_eq!(reasons(&risk), ["low_health"]);
    assert_eq!((risk.factors[0].value, risk.factors[0].needed), (50, 80));
    assert_eq!(explore(&sim, 0, 5).level, RiskLevel::High);
}

#[test]
fn a_quest_counts_each_reason_once_and_asks_for_its_own_level() {
    let mut sim = sim();
    sim.rules_mut().equipment = None;
    let quest = id("test:errand");
    let size = sim.registry().quest(&quest).unwrap().team_size;
    let level = sim.registry().quest(&quest).unwrap().recommended_level;
    for resident in [FIRST, SECOND] {
        let person = sim.state_mut().residents.get_mut(&resident).unwrap();
        person.level = u8::try_from(level).unwrap();
    }
    let both = [FIRST, SECOND];
    let risk = quest_risk(sim.state(), sim.registry(), &quest, &both, 3).unwrap();
    let short = usize::from(size > 2);
    assert_eq!(risk.factors.len(), short);

    for resident in both {
        let person = sim.state_mut().residents.get_mut(&resident).unwrap();
        person.health = units(1);
    }
    let risk = quest_risk(sim.state(), sim.registry(), &quest, &both, 3).unwrap();
    assert_eq!(risk.factors.len(), 2 + short);
    // Two members hurt weigh as one: 2, below the score of 4 (the team may be short too).
    let alone = quest_risk(sim.state(), sim.registry(), &quest, &both[..1], 3).unwrap();
    assert_eq!(alone.factors[0].reason, RiskReason::LowHealth);
    assert!(quest_risk(sim.state(), sim.registry(), &quest, &[], 3).is_none());
    assert!(quest_risk(sim.state(), sim.registry(), &id("test:none"), &both, 3).is_none());
}

#[test]
fn packs_without_thresholds_warn_of_nothing() {
    let mut sim = sim();
    sim.rules_mut().risk = None;
    assert!(expedition_risk(sim.state(), sim.registry(), FIRST, 0, 0).is_none());
}
