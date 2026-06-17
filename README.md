# simditoa-rs

Safe Rust bindings to [simditoa](https://github.com/simditoa/simditoa) project (go there for more info)

SIMD-accelerated 64-bit integer-to-string conversion.

> [!WARNING]
> Please visit the [simditoa](https://github.com/simditoa/simditoa) project as that goes into detail about the science behind this. Theses are only safe bindings

## Examples

### Single number
```rust
use simditoa::traits::SignedNumberToStr;

let num: i64 = 12345;
let string = num.to_heapless();
```

Works with all int types expect 128 bit numbers & floating points

### Batch API (Automatic Variant selection)
```rust
let data: Vec<u64> = vec![123,54235,12356,3451234,463214];

let strings = batch_with_opts(&data, BatchOpts::default());
```

### Batch API (Explicit Variant selection)
```rust
let data: Vec<u64> = vec![123,54235,12356,3451234,463214];

let strings = batch_with_varient(&data, BatchVariant::Heterogeneous);
```