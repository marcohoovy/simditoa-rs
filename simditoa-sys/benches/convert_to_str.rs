use criterion::{Criterion, criterion_group, criterion_main};
use simditoa_sys::root::simditoa::{MAX_DIGITS, to_chars};

fn bench_convert(c: &mut Criterion) {
    c.bench_function("convert 12345 to str", |b| {
        let num = 12345;
        b.iter(|| {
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
