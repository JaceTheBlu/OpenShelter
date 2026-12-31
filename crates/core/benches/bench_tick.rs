//! `bench_tick` (docs/PERFORMANCE.md § 3): one step of simulation (100 ms of game time) on
//! the reference shelter. Budget: 0.5 ms on the reference device, 100 µs on a PC.

mod common;

use criterion::{BatchSize, criterion_group, criterion_main};
use openshelter_core::constants::TICK;

fn tick(c: &mut criterion::Criterion) {
    let sim = common::reference_sim(common::registry());
    c.bench_function("tick", |b| {
        b.iter_batched_ref(
            || sim.clone(),
            |sim| sim.advance(std::hint::black_box(TICK)),
            BatchSize::SmallInput,
        );
    });
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = tick
}
criterion_main!(benches);
