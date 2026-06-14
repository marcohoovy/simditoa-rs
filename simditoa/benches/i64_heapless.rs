use criterion::{Criterion, criterion_group, criterion_main};
use simditoa::traits::SignedNumberToStr;

fn bench_convert(c: &mut Criterion) {
    c.bench_function("987654321 to Heapless string (i64)", |b| {
        b.iter(|| {
            std::hint::black_box({
                let x = 987654321i64;
                x.to_heapless();
            })
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
