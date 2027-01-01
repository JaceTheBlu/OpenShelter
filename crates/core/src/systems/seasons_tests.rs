//! Tests of the seasons (GAME_RULES § 12.8).

use std::sync::Arc;

use super::{is_active, occurrence};
use crate::Command;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::model::{CalendarDate, CrateSource};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id};
use crate::units::Ms;

const fn date(year: u16, month: u8, day: u8) -> CalendarDate {
    CalendarDate { year, month, day }
}

fn set(sim: &mut Simulation, year: u16, month: u8, day: u8) -> Result<(), CommandError> {
    sim.apply(Command::SetCalendarDate {
        date: date(year, month, day),
    })
}

#[test]
fn only_existing_days_are_accepted() {
    for valid in [date(2000, 2, 29), date(2028, 2, 29), date(2999, 12, 31)] {
        assert!(valid.is_valid(), "{valid:?}");
    }
    let invalid = [
        date(2027, 2, 29),
        date(2100, 2, 29),
        date(2027, 4, 31),
        date(2027, 13, 1),
        date(2027, 0, 1),
        date(2027, 1, 0),
        date(1999, 12, 31),
        date(3000, 1, 1),
    ];
    let mut sim = fixture_sim("test_minimal");
    let before = sim.state().clone();
    for wrong in invalid {
        let refused = sim.apply(Command::SetCalendarDate { date: wrong });
        assert_eq!(refused, Err(CommandError::InvalidDate), "{wrong:?}");
    }
    assert_eq!(sim.state(), &before);
}

#[test]
fn a_season_across_the_new_year_keeps_its_starting_year() {
    // winter: 12-15 to 01-05, ends included.
    let sim = fixture_sim("test_minimal");
    let winter = sim.registry().season(&id("test:winter")).unwrap();
    for (day, active) in [
        (date(2027, 12, 14), false),
        (date(2027, 12, 15), true),
        (date(2028, 1, 5), true),
        (date(2028, 1, 6), false),
    ] {
        assert_eq!(is_active(winter, day), active, "{day:?}");
    }
    assert_eq!(occurrence(winter, date(2027, 12, 20)), 2027);
    assert_eq!(occurrence(winter, date(2028, 1, 3)), 2027);
}

#[test]
fn the_gift_comes_once_per_occurrence() {
    let mut sim = fixture_sim("test_minimal");
    let supply = id("test:box");
    let season = id("test:winter");
    set(&mut sim, 2027, 12, 20).unwrap();
    assert_eq!(
        sim.drain_events(),
        [
            SimEvent::SeasonStarted {
                season: season.clone()
            },
            SimEvent::CrateReceived {
                supply: supply.clone(),
                count: 1,
                source: CrateSource::Season,
            },
        ]
    );
    assert_eq!(sim.state().calendar(), Some(date(2027, 12, 20)));
    assert!(sim.state().active_seasons().contains(&season));
    // The same occurrence, on the other side of the new year.
    set(&mut sim, 2028, 1, 3).unwrap();
    assert_eq!(sim.drain_events(), []);
    set(&mut sim, 2028, 2, 1).unwrap();
    assert_eq!(
        sim.drain_events(),
        [SimEvent::SeasonEnded {
            season: season.clone()
        }]
    );
    set(&mut sim, 2028, 12, 15).unwrap();
    assert_eq!(sim.state().crate_count(&supply), 2);
    // Seasons do not move with the game time.
    sim.advance(Ms::from_seconds(60));
    assert!(sim.state().active_seasons().contains(&season));
}

#[test]
fn the_themes_of_a_season_are_owned_for_good() {
    let mut sim = fixture_sim("test_minimal");
    let theme = sim.registry().themes().next().unwrap().id.clone();
    let registry = Arc::make_mut(sim.registry_mut());
    registry.season_mut(&id("test:winter")).unwrap().themes = vec![theme.clone()];
    set(&mut sim, 2027, 12, 20).unwrap();
    set(&mut sim, 2028, 3, 1).unwrap();
    assert!(sim.state().themes_owned().any(|owned| owned == &theme));
}

#[test]
fn the_objectives_of_a_season_are_drawn_only_during_it() {
    let mut sim = fixture_sim("test_minimal");
    sim.state_mut().max_population_reached = 100;
    let registry = Arc::make_mut(sim.registry_mut());
    for name in ["test:gather", "test:build"] {
        let def = registry.objective_mut(&id(name)).unwrap();
        if let crate::data::defs::ObjectiveKind::Daily { season, .. } = &mut def.kind {
            *season = Some(id("test:winter"));
        }
    }
    sim.advance(Ms::from_millis(100));
    assert!(
        sim.state()
            .objectives()
            .iter()
            .all(|s| s.objective().is_none())
    );
    set(&mut sim, 2027, 12, 20).unwrap();
    sim.advance(Ms::from_millis(100));
    assert!(
        sim.state()
            .objectives()
            .iter()
            .all(|s| s.objective().is_some())
    );
}
