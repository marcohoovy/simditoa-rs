use criterion::{Criterion, criterion_group, criterion_main};
use rand::{RngExt, SeedableRng, rngs::StdRng};

fn bench_convert(c: &mut Criterion) {
    let mut rng = StdRng::seed_from_u64(42);
    let inputs: Vec<i64> = (0..1000).map(|_| rng.random()).collect();

    c.bench_function("convert random to rust string via STD", |b| {
        let mut idx = 0;

        b.iter(|| {
            let num = inputs[idx % inputs.len()];
            idx += 1;

            std::hint::black_box(num.to_string())
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
