//! Time budget of the offline progression (docs/PERFORMANCE.md § 3): 24 h in less than
//! 100 ms on the reference device, so 20 ms on a PC. Release only (`cargo test --release`):
//! the debug profile is not representative. The `criterion` benchmark `bench_offline` on
//! the reference shelter replaces it in T1.27.
#![cfg(not(debug_assertions))]

use openshelter_core::Command;
use openshelter_core::ids::{ResidentId, RoomId};
use openshelter_core::test_support::{fixture_sim, id};
use openshelter_core::units::Ms;

/// PC budget: 100 ms on the reference device ÷ 5.
const PC_BUDGET_MS: u128 = 20;

#[test]
// Measuring the duration of the test is the point; the simulation itself never sees it.
#[allow(clippy::disallowed_types)]
fn a_day_away_fits_in_the_budget() {
    let mut sim = fixture_sim("test_minimal");
    for (def, column) in [
        ("test:generator", 4),
        ("test:kitchen", 7),
        ("test:water_plant", 10),
    ] {
        sim.apply(Command::BuildRoom {
            def: id(def),
            floor: 0,
            column,
        })
        .unwrap();
    }
    for (resident, room) in [(3, 9), (4, 9), (5, 10), (6, 10), (7, 11), (8, 11)] {
        sim.apply(Command::AssignResident {
            resident: ResidentId(resident),
            room: Some(RoomId(room)),
        })
        .unwrap();
    }
    let start = std::time::Instant::now();
    let report = sim.catch_up(Ms::from_seconds(24 * 3_600));
    let elapsed = start.elapsed();
    println!("24 h offline: {} µs", elapsed.as_micros());
    assert_eq!(report.duration, Ms::from_seconds(24 * 3_600));
    assert!(
        elapsed.as_millis() < PC_BUDGET_MS,
        "24 h offline took {elapsed:?}"
    );
}
