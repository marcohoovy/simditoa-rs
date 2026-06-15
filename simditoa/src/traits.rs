use simditoa_sys::root::simditoa::{to_chars, to_chars1};

use crate::{SIGNED_BUFFER, UNSIGNED_BUFFER};

use heapless::String;

/// Trait for converting ints to heapless strings using simditoa
pub trait UnsignedToStr: Sized {
    /// Convert to a generic minimum size heapless string
    fn to_heapless(self) -> String<UNSIGNED_BUFFER> {
        self.to_sized_heapless()
    }
    /// Convert to a custom sized heapless string
    /// 
    /// This expects the `LEN` to be 20+ if this requirement is not set the string will be empty, if you are unsure set it to 21 or `to_heapless`
    /// 
    /// Useful if you to add extra bits onto the string without creating a new heapless::String
    fn to_sized_heapless<const LEN: usize>(self) -> String<LEN>;
}

/// Trait for converting ints to heapless strings using simditoa
pub trait SignedNumberToStr: Sized {
    /// Convert to a generic minimum size heapless string
    fn to_heapless(self) -> String<SIGNED_BUFFER> {
        self.to_sized_heapless()
    }
    /// Convert to a custom sized heapless string
    /// 
    /// This expects the `LEN` to be 20+ if this requirement is not set the string will be empty, if you are unsure set it to 21 or `to_heapless`
    /// 
    /// Useful if you to add extra bits onto the string without creating a new heapless::String
    fn to_sized_heapless<const LEN: usize>(self) -> String<LEN>;
}

add_impl!(unsigned u8);
add_impl!(unsigned u16);
add_impl!(unsigned u32);
add_impl!(unsigned usize);

add_impl!(signed i8);
add_impl!(signed i16);
add_impl!(signed i32);
add_impl!(signed isize);

impl UnsignedToStr for u64 {
    /// This expects the `LEN` to be 20+, if you are unsure set it to 21 or use`to_heapless`
    /// Useful if you to add extra bits onto the string without creating a new heapless::String
    fn to_sized_heapless<const LEN: usize>(self) -> String<LEN> {
        let mut string = String::new();
        unsafe {
            let vec = string.as_mut_vec();
            let len = to_chars1(self, vec.as_mut_ptr() as *mut i8) as usize;
            debug_assert!(len <= vec.capacity());
            vec.set_len(len);
        }
        string
    }
}

impl SignedNumberToStr for i64 {
    fn to_heapless(self) -> String<SIGNED_BUFFER> {
        self.to_sized_heapless()
    }
    /// This expects the `LEN` to be 20+, if you are unsure set it to 21 or use `to_heapless`
    /// Useful if you to add extra bits onto the string without creating a new heapless::String
    fn to_sized_heapless<const LEN: usize>(self) -> String<LEN> {
        let mut string = String::new();
        unsafe {
            let vec = string.as_mut_vec();
            let len = to_chars(self, vec.as_mut_ptr() as *mut i8) as usize;
            debug_assert!(len <= vec.capacity());
            vec.set_len(len);
        }
        string
    }
}
