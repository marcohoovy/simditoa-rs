use criterion::{Criterion, criterion_group, criterion_main};

fn bench_convert(c: &mut Criterion) {
    c.bench_function("convert 12345 to string via STD", |b| {
        b.iter(|| {
            std::hint::black_box({
                let x: i64 = 12345;
                x.to_string();
            })
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
