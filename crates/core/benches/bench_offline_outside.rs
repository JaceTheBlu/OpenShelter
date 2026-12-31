//! `bench_offline_outside` (docs/PERFORMANCE.md § 3): offline progression of 24 h of the
//! 20 explorers of the reference shelter, the residents inside evicted (the quest teams
//! come along). Budget: that of the offline progression.

mod common;

use criterion::{BatchSize, criterion_group, criterion_main};
use openshelter_core::model::Resident;
use openshelter_core::units::Ms;
use openshelter_core::{Command, Simulation};

/// 24 hours away.
const DAY: Ms = Ms::from_seconds(24 * 3_600);

/// The reference shelter with as few residents inside as the rules allow.
fn outside_only() -> Simulation {
    let mut sim = common::reference_sim(common::registry());
    let inside: Vec<_> = sim
        .state()
        .residents()
        .filter(|resident| resident.away().is_none())
        .map(Resident::id)
        .collect();
    for resident in inside {
        // Children and expecting women stay.
        let _refused = sim.apply(Command::EvictResident { resident });
    }
    assert_eq!(sim.state().expeditions().count(), 20);
    sim
}

fn offline_outside(c: &mut criterion::Criterion) {
    let sim = outside_only();
    c.bench_function("offline_outside", |b| {
        b.iter_batched_ref(
            || sim.clone(),
            |sim| sim.catch_up(std::hint::black_box(DAY)),
            BatchSize::SmallInput,
        );
    });
}

criterion_group! {
    name = benches;
    config = common::criterion().sample_size(20);
    targets = offline_outside
}
criterion_main!(benches);
