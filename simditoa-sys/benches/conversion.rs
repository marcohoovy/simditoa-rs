use criterion::{Criterion, criterion_group, criterion_main};
use simditoa_sys::root::simditoa::{MAX_DIGITS, to_chars};

fn bench_convert(c: &mut Criterion) {
    c.bench_function("convert 12345 to string", |b| {
        b.iter(|| {
            std::hint::black_box({
                let mut buffer = [0; MAX_DIGITS as usize + 1];
                unsafe { to_chars(12345, buffer.as_mut_ptr()) }
            })
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
