use criterion::{criterion_group, criterion_main, Criterion};
use hardware::assembler::assemble;
use std::hint::black_box;

const SAMPLE_ASM: &str = r#"
    .ORG 0x8000
START:
    LDI16 R0, 0x2000
    LDI R1, 65
    LDI R2, 91
    LDI R3, 1
LOOP:
    STR R0, R1
    ADD R0, R3
    ADD R1, R3
    CMP R1, R2
    JNZ LOOP
    HLT
"#;

fn bench_assemble(c: &mut Criterion) {
    c.bench_function("assemble_sample", |b| {
        b.iter(|| {
            let bin = assemble(black_box(SAMPLE_ASM)).unwrap();
            black_box(bin);
        })
    });
}

criterion_group!(benches, bench_assemble);
criterion_main!(benches);
