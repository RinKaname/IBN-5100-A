use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use hardware::bus::Bus;

fn bench_clear_vram(c: &mut Criterion) {
    let mut bus = Bus::new();

    // Fill vram with some data first so it's not already 0
    bus.vram.fill(0xFF);

    c.bench_function("clear_vram", |b| {
        b.iter(|| {
            bus.clear_vram();
            black_box(&mut bus.vram);
            bus.vram.fill(0xFF);
        })
    });
}

criterion_group!(benches, bench_clear_vram);
criterion_main!(benches);
