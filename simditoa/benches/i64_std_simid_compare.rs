use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use rand::{RngExt, SeedableRng, rngs::StdRng};
use simditoa::traits::SignedNumberToStr;

fn bench_convert(c: &mut Criterion) {
    let mut group = c.benchmark_group("i64 STD v.s. simditoa");

    let number = 987654321i64;

    group.bench_function("i64 STD", |b| {
        b.iter(|| black_box(number).to_string());
    });

    group.bench_function("i64 simditoa", |b| {
        b.iter(|| black_box(number).to_heapless());
    });

    let mut rng = StdRng::seed_from_u64(4543);
    let inputs: Vec<i64> = (0..2000).map(|_| rng.random()).collect();

    group.bench_function("Random i64 STD", |b| {
        let mut idx = 0;

        b.iter(|| {
            let num = inputs[idx % inputs.len()];
            idx += 1;

            black_box(num).to_string()
        });
    });

    group.bench_function("Random i64 simditoa", |b| {
        let mut idx = 0;

        b.iter(|| {
            let num = inputs[idx % inputs.len()];
            idx += 1;

            black_box(num).to_heapless()
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
