//! `bench_offline` (docs/PERFORMANCE.md § 3): offline progression of 24 h on the reference
//! shelter. Budget: 100 ms on the reference device, 20 ms on a PC.

mod common;

use criterion::{BatchSize, criterion_group, criterion_main};
use openshelter_core::units::Ms;

/// 24 hours away.
const DAY: Ms = Ms::from_seconds(24 * 3_600);

fn offline(c: &mut criterion::Criterion) {
    let sim = common::reference_sim(common::registry());
    c.bench_function("offline_24h", |b| {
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
    targets = offline
}
criterion_main!(benches);
