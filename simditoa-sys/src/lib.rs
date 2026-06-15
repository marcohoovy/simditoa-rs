#![no_std]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use std::{println, string::String, vec::Vec};

    use crate::root::simditoa::{MAX_DIGITS, to_chars};

    #[test]
    fn avx512_support() {
        assert!(std::is_x86_feature_detected!("avx512f"))
    }

    #[test]
    fn convert_to_string() {
        let num = 12345;

        let mut buffer = [0; MAX_DIGITS as usize + 1];
        let len = unsafe { to_chars(num, buffer.as_mut_ptr()) } as usize;

        let bytes: Vec<u8> = buffer[..len].iter().map(|&f| f as u8).collect();

        let string = String::from_utf8(bytes).expect("invalid utf8");

        println!("{string:?}");
        assert_eq!(string, "12345");
    }

    #[test]
    fn convert_to_str() {
        let num = 12345;

        let mut buffer = [0; MAX_DIGITS as usize + 1];
        let len = unsafe { to_chars(num, buffer.as_mut_ptr()) } as usize;

        let byte_buffer = buffer.map(|f| f as u8);
        let string: &str = std::str::from_utf8(&byte_buffer[..len]).expect("invalid utf8");

        println!("{string:?}");
        assert_eq!(string, "12345");
    }
}
