use criterion::{Criterion, criterion_group, criterion_main};

fn bench_convert(c: &mut Criterion) {
    c.bench_function("987654321 via std string (i64)", |b| {
        b.iter(|| {
            std::hint::black_box({
                987654321i64.to_string()
            })
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
