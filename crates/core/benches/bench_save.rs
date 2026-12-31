//! `bench_save` (docs/PERFORMANCE.md § 3) on the reference shelter:
//! - `save_serialize`: the game to JSON text (`to_save` then `to_json`); budget 20 ms on
//!   the reference device, 4 ms on a PC;
//! - `save_load`: JSON text to a running game (`from_json` then `from_save`, cache
//!   rebuilt); budget 50 ms on the reference device, 10 ms on a PC.

mod common;

use criterion::{criterion_group, criterion_main};
use openshelter_core::Simulation;
use openshelter_core::save;

fn serialize(c: &mut criterion::Criterion) {
    let sim = common::reference_sim(common::registry());
    c.bench_function("save_serialize", |b| {
        b.iter(|| save::to_json(&std::hint::black_box(&sim).to_save()).expect("serialized"));
    });
}

fn load(c: &mut criterion::Criterion) {
    let registry = common::registry();
    let text = common::reference_text();
    c.bench_function("save_load", |b| {
        b.iter(|| {
            let save = save::from_json(std::hint::black_box(&text)).expect("save");
            Simulation::from_save(registry.clone(), save).expect("loaded")
        });
    });
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = serialize, load
}
criterion_main!(benches);
