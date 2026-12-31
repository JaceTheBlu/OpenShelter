//! `bench_frame` (docs/PERFORMANCE.md § 3), core side: what a frame asks of the core,
//! `advance()` then `drain_events()`, on the reference shelter. The frame advances by one
//! step (100 ms): at 60 frames per second a frame runs one step or none, so this is the
//! cost of the frames that run one. The snapshot (`get_snapshot()`) belongs to the bridge
//! (T1.17). Budget: 2 ms on the reference device, 400 µs on a PC.

mod common;

use criterion::{BatchSize, criterion_group, criterion_main};
use openshelter_core::constants::TICK;

fn frame(c: &mut criterion::Criterion) {
    let sim = common::reference_sim(common::registry());
    c.bench_function("frame", |b| {
        b.iter_batched_ref(
            || sim.clone(),
            |sim| {
                sim.advance(std::hint::black_box(TICK));
                sim.drain_events()
            },
            BatchSize::SmallInput,
        );
    });
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = frame
}
criterion_main!(benches);
