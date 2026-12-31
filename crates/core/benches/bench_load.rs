//! `bench_load` (docs/PERFORMANCE.md § 3): loading the packs of the repository (reading,
//! checking, building the registry). Budget: 200 ms on the reference device, 40 ms on a PC.

mod common;

use criterion::{criterion_group, criterion_main};
use openshelter_core::data::load_packs;

fn load(c: &mut criterion::Criterion) {
    let dir = common::packs_dir();
    c.bench_function("load_packs", |b| {
        b.iter(|| load_packs(std::hint::black_box(&dir)).expect("valid packs"));
    });
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = load
}
criterion_main!(benches);
