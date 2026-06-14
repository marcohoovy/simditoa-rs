use criterion::{Criterion, criterion_group, criterion_main};
use simditoa::traits::UnsignedToStr;

fn bench_convert(c: &mut Criterion) {
    c.bench_function("987654321 to Heapless string (u64)", |b| {
        b.iter(|| {
            std::hint::black_box({
                let x = 987654321u64;
                x.to_heapless();
            })
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
