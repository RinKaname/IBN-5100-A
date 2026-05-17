use criterion::{black_box, criterion_group, criterion_main, Criterion};

const COLS: usize = 64;
const ROWS: usize = 16;
const CHAR_WIDTH: usize = 8;
const CHAR_HEIGHT: usize = 8;

fn bench_original(vram: &[u8]) -> usize {
    let mut sum: usize = 0;
    for row in 0..ROWS {
        for col in 0..COLS {
            let vram_addr = 0x2000 + (row * COLS) + col;
            let char_code = vram[vram_addr as usize - 0x2000];
            sum = sum.wrapping_add(char_code as usize);
        }
    }
    sum
}

fn bench_optimized(vram: &[u8]) -> usize {
    let mut sum: usize = 0;

    let mut vram_idx = 0;
    for _row in 0..ROWS {
        for _col in 0..COLS {
            let char_code = vram[vram_idx];
            sum = sum.wrapping_add(char_code as usize);
            vram_idx += 1;
        }
    }
    sum
}

fn bench_iter(vram: &[u8]) -> usize {
    let mut sum: usize = 0;

    for &char_code in vram.iter().take(ROWS * COLS) {
        sum = sum.wrapping_add(char_code as usize);
    }
    sum
}

fn criterion_benchmark(c: &mut Criterion) {
    let mut vram = vec![0u8; 1024];
    for i in 0..1024 {
        vram[i] = (i % 256) as u8;
    }

    let mut group = c.benchmark_group("vram_update");
    group.bench_function("original", |b| b.iter(|| bench_original(black_box(&vram))));
    group.bench_function("optimized", |b| b.iter(|| bench_optimized(black_box(&vram))));
    group.bench_function("iter", |b| b.iter(|| bench_iter(black_box(&vram))));
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
