use criterion::{Criterion, criterion_group, criterion_main};
use rand::{RngExt, SeedableRng, rngs::StdRng};
use simditoa_sys::root::simditoa::{MAX_DIGITS, to_chars};

fn bench_convert(c: &mut Criterion) {
    let mut rng = StdRng::seed_from_u64(42);
    let inputs: Vec<i64> = (0..1000).map(|_| rng.random()).collect();

    c.bench_function("convert random to str", |b| {
        let mut idx = 0;

        b.iter(|| {
            let num = inputs[idx % inputs.len()];
            idx += 1;

            std::hint::black_box({
                let mut buffer = [0; MAX_DIGITS as usize + 1];
                let len = unsafe { to_chars(num, buffer.as_mut_ptr()) } as usize;

                let byte_buffer = buffer.map(|f| f as u8);
                let _string: &str = std::str::from_utf8(&byte_buffer[..len]).expect("invalid utf8");
            })
        });
    });
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
