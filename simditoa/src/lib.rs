// Re-exports

pub use simditoa_sys::root::simditoa::{BatchOptions, MAX_DIGITS};

#[macro_use]
mod macros;

/// Generic traits to do single number conversions
pub mod traits;

use heapless::String;
use simditoa_sys::root::simditoa::{
    Variant_Heterogeneous, Variant_Homogeneous, to_chars_batch, to_chars_batch1,
};

/// Buffer size for unsigned int conversion
pub const UNSIGNED_BUFFER: usize = MAX_DIGITS as usize;
/// Buffer size for signed int conversion
pub const SIGNED_BUFFER: usize = UNSIGNED_BUFFER + 1;

/// batch conversion but forces a variant
pub fn batch_with_varient(values: &[u64], variant: BatchVariant) -> Vec<String<UNSIGNED_BUFFER>> {
    let mut buffers: Vec<String<UNSIGNED_BUFFER>> = vec![String::new(); values.len()];

    let mut vecs: Vec<_> = buffers
        .iter_mut()
        .map(|buf| unsafe { buf.as_mut_vec() })
        .collect();
    let ptrs: Vec<_> = vecs
        .iter_mut()
        .map(|buf| buf.as_mut_ptr() as *mut i8)
        .collect();
    let mut lengths: Vec<_> = vec![0u64; values.len()];

    unsafe {
        to_chars_batch(
            values.as_ptr(),
            values.len() as u64,
            ptrs.as_ptr(),
            lengths.as_mut_ptr(),
            variant as i32,
        )
    };

    vecs.iter_mut()
        .enumerate()
        .for_each(|(i, buf)| unsafe { buf.set_len(*lengths.get(i).unwrap() as usize) });
    buffers
}

/// batch conversion but automatically selects the right varient with `Option<BatchOpts>`
pub fn batch_with_opts<T: Into<BatchOpts>>(
    values: &[u64],
    opts: T,
) -> Vec<String<UNSIGNED_BUFFER>> {
    let mut buffers: Vec<String<UNSIGNED_BUFFER>> = vec![String::new(); values.len()];

    let mut vecs: Vec<_> = buffers
        .iter_mut()
        .map(|buf| unsafe { buf.as_mut_vec() })
        .collect();
    let ptrs: Vec<_> = vecs
        .iter_mut()
        .map(|buf| buf.as_mut_ptr() as *mut i8)
        .collect();
    let mut lengths: Vec<_> = vec![0u64; values.len()];

    unsafe {
        to_chars_batch1(
            values.as_ptr(),
            values.len() as u64,
            ptrs.as_ptr(),
            lengths.as_mut_ptr(),
            &opts.into().0 as *const BatchOptions,
        )
    };

    vecs.iter_mut()
        .enumerate()
        .for_each(|(i, buf)| unsafe { buf.set_len(*lengths.get(i).unwrap() as usize) });
    buffers
}

/// Tuning parameters for the dynamic variant-selection step.
/// Wrapper around `BatchOptions` for Default impl
pub struct BatchOpts(pub BatchOptions);

impl From<BatchOptions> for BatchOpts {
    fn from(value: BatchOptions) -> Self {
        Self(value)
    }
}

impl From<Option<BatchOpts>> for BatchOpts {
    fn from(value: Option<BatchOpts>) -> Self {
        value.unwrap_or_default()
    }
}

impl Default for BatchOpts {
    fn default() -> Self {
        let opts = BatchOptions {
            sampling_rate: 0.01,
            homogeneity_threshold: 0.95,
        };
        Self(opts)
    }
}

#[repr(i32)]
#[derive(Debug, Default)]
/// Specifies the conversion routine to be used
pub enum BatchVariant {
    Homogeneous = Variant_Homogeneous,
    #[default]
    Heterogeneous = Variant_Heterogeneous,
}

#[cfg(test)]
mod tests {

    use crate::{
        BatchOpts, BatchVariant, batch_with_opts, batch_with_varient,
        traits::{SignedNumberToStr, UnsignedToStr},
    };

    #[test]
    fn batch_opts() {
        let data: Vec<u64> = vec![123, 54235, 12356, 3451234, 463214];

        let out = batch_with_opts(&data, BatchOpts::default());
        println!("{out:?}");
    }

    #[test]
    fn generic_batch() {
        let data: Vec<u64> = vec![123, 54235, 12356, 3451234, 463214];

        let out = batch_with_varient(&data, BatchVariant::default());
        println!("{out:?}");
    }

    #[test]
    fn i64_to_heapless() {
        let x = 12345i64;
        let heapless = x.to_heapless();
        println!("{heapless:?} | {x}");
        assert_eq!(heapless, "12345")
    }

    #[test]
    fn u64_to_heapless() {
        let x = 12345u64;
        let heapless = x.to_heapless();
        println!("{heapless:?} | {x}");
        assert_eq!(heapless, "12345")
    }

    #[test]
    fn u8_to_heapless() {
        let x = 255u8;
        let heapless = x.to_heapless();
        println!("{heapless:?} | {x}");
        assert_eq!(heapless, "255")
    }

    #[test]
    fn equaility() {
        let x = 50u8;
        let y = 50i8;
        let x1 = x.to_heapless();
        let y1 = y.to_heapless();
        assert_eq!(x1, y1);
        assert_eq!(x1, "50");
    }

    #[test]
    fn to_custom_sized_heapless() {
        let x = 4i64;
        let heapless = x.to_sized_heapless::<30>();
        println!("{heapless:?} | {x}");
        assert_eq!(heapless, "4")
    }
}
