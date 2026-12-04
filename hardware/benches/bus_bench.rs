use criterion::{criterion_group, criterion_main, BatchSize, Criterion};
use hardware::bus::Bus;
use std::hint::black_box;

fn bench_clear_vram(c: &mut Criterion) {
    c.bench_function("clear_vram", |b| {
        b.iter_batched(
            || {
                let mut bus = Bus::new();
                bus.vram.fill(0xFF);
                bus
            },
            |mut bus| {
                bus.clear_vram();
                black_box(&bus.vram);
            },
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(benches, bench_clear_vram);
criterion_main!(benches);
