
macro_rules! add_impl {
    (#internal, $target:ty) => {
        /// Convert to a custom sized heapless string
        /// This internally re-casts to 64 bit then the string conversion
        fn to_sized_heapless<const LEN: usize>(self) -> String<LEN> {
            (self as $target).to_sized_heapless::<LEN>()
        }
    };

    (unsigned $target:ty) => {
        
        impl UnsignedToStr for $target {
            /// Convert to a generic max size heapless string
            /// This internally re-casts to 64 bit then the string conversion
            fn to_heapless(self) -> String<UNSIGNED_BUFFER> {
                (self as u64).to_heapless()
            }

            add_impl!(#internal, u64);
        }

    };

    (signed $target:ty) => {
        
        impl SignedNumberToStr for $target {
            /// Convert to a generic max size heapless string
            /// This internally re-casts to 64 bit then the string conversion
            fn to_heapless(self) -> String<SIGNED_BUFFER> {
                (self as i64).to_heapless()
            }

            add_impl!(#internal, i64);
        }

    };
}