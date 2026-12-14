//! Literal macros: every validated wrapper gets a macro named after its
//! snake-cased type, which checks a constant at compile time.

#[doc(hidden)]
mod port {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `1..=1023 | 49_152..=65_535`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as `NonZeroU16`: the bit pattern 0 is invalid, and every read assumes `1..=65535` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u16` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub struct Port(core::num::NonZeroU16);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_port_3b9cf883dc2108c3 {
        (const $value: expr) => {
            const {
                match Port::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_3b9cf883dc2108c3();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Port: literal not in 1..=1023 | 49_152..=65_535: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_3B9CF883DC2108C3: Port =
                match Port::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_3b9cf883dc2108c3();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Port: literal not in 1..=1023 | 49_152..=65_535: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_3B9CF883DC2108C3
        }};
    }
    #[doc = " Builds a [`Port`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `port!(value)` uses a `const` item, checked by `cargo check`; `port!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_port_3b9cf883dc2108c3 as port;
    impl Port {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_3b9cf883dc2108c3(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Port>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Port>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_port(self) -> u16;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Port
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Port, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Port {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for Port {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        impl Bit for u16 {}
        impl Math for u16 {}
        impl Rel for u16 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Port {
            pub const BITS: u32 = u16::BITS;
        }
        impl Port {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i16 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (Self::_result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (Self::_result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                rhs: Self,
                carry: Self,
                add: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self).carrying_mul_add(
                    Self::raw(rhs),
                    Self::raw(carry),
                    Self::raw(add),
                );
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Port {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Port
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Port, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 65535);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u16>
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!(
                        "Port: map result not in 1..=1023 | 49_152..=65_535"
                    )
                };
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u16;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            pub const DOMAIN: &'static str = "1..=1023 | 49_152..=65_535";
            pub const MIN: Self = Self({
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            pub const MAX: Self = Self({
                let value = u16::MAX;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return (value >= 1) & (value <= 1023) || value >= 49_152;
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) || it >= 49_152 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u16) -> Self {
                return if (it >= 1) & (it <= 1023) || it >= 49_152 {
                    Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!(
                        "Port: value not in 1..=1023 | 49_152..=65_535"
                    )
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) || it >= 49_152 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Port: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((
                1u128,
                &[
                    (0u128, false, 1u128, false, 1023u128),
                    (0u128, false, 49152u128, false, 65535u128),
                ],
            ));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u16) -> Option<Self> {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u16) -> Self {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!(
                        "Port: operation result not in 1..=1023 | 49_152..=65_535"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u16) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl Port {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u16) as u16;
            }
        }
        impl AsRef<u16> for Port {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return {
                    let non_zero: &core::num::NonZeroU16 = &self.0;
                    let raw = unsafe {
                        &*core::ptr::from_ref(non_zero).cast::<u16>()
                    };
                    debug_assert!(
                        *raw == non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    raw
                };
            }
        }
        impl core::str::FromStr for Port {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Port> for usize {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Port> for isize {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_isize(value);
            }
        }
        impl From<Port> for u16 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u16(value);
            }
        }
        impl From<Port> for u32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u32(value);
            }
        }
        impl From<Port> for u64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u64(value);
            }
        }
        impl From<Port> for u128 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u128(value);
            }
        }
        impl From<Port> for i32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_i32(value);
            }
        }
        impl From<Port> for i64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_i64(value);
            }
        }
        impl From<Port> for i128 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_i128(value);
            }
        }
        impl From<Port> for f32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_f32(value);
            }
        }
        impl From<Port> for f64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Port> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_isize(value);
            }
        }
        impl TryFrom<Port> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_u8(value);
            }
        }
        impl TryFrom<Port> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_i8(value);
            }
        }
        impl TryFrom<Port> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_i16(value);
            }
        }
        impl core::fmt::Debug for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Port")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 65535);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    })
                    .finish();
            }
        }
        impl core::hash::Hash for Port {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 65535);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    },
                    state,
                );
            }
        }
        impl Eq for Port {}
        impl Ord for Port {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs + rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs + rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs - rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs - rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs * rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs * rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs / rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs / rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs % rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs % rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs & rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs & rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Port {
            type Output = Port;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs | rhs;
                let value = Port::_proven(value);
                return value;
            }
            type Value = Port;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Port::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Port> for Port {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs | rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs ^ rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs ^ rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Port {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShlAssign<u32> for Port {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Port {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Port {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Port {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for Port
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_port(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Port
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_port(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as Seal>::conv_port(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as Seal>::conv_port(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as Seal>::conv_port(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as Seal>::conv_port(*rhs);
            }
        }
        impl PartialOrd for Port {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Self::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use port::Port;
#[allow(unused_imports)]
pub use port::port;

#[doc(hidden)]
mod packet {
    #[repr(transparent)]
    #[doc = "\n# Domain\n\nValid values: `1..`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as `NonZeroU32`: the bit pattern 0 is invalid, and every read assumes `1..=4294967295` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u32` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub struct Packet<D: Direction>(
        core::num::NonZeroU32,
        core::marker::PhantomData<D>,
    );

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_packet_8b71a21cb91fb41a {
        (const [$($args: tt)*]: $value: expr) => {
            const {
                match Packet:: < $($args)* > ::try_make($value){
                    ::core::result::Result::Ok(value@_) => {
                        value.typekin_lit_8b71a21cb91fb41a();
                        value
                    }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Packet: literal not in 1..: ", ::core::stringify!($value)),),
                }
            }
        };
        (const $value: expr) => {
            const {
                match Packet::try_make($value){
                    ::core::result::Result::Ok(value@_) => {
                        value.typekin_lit_8b71a21cb91fb41a();
                        value
                    }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Packet: literal not in 1..: ", ::core::stringify!($value)),),
                }
            }
        };
        ([$($args: tt)*]: $value: expr) => {
            {
                const TYPEKIN_LIT_8B71A21CB91FB41A: Packet< $($args)* >  = match Packet:: < $($args)* > ::try_make($value){
                    ::core::result::Result::Ok(value@_) => {
                        value.typekin_lit_8b71a21cb91fb41a();
                        value
                    }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Packet: literal not in 1..: ", ::core::stringify!($value)),),
                };
                TYPEKIN_LIT_8B71A21CB91FB41A
            }
        };
        ($value: expr) => {
            ::core::compile_error!("`packet!` needs generic arguments: `packet!([Args]: value)`, or `packet!(const value)` to infer them")
        };
    }
    #[doc = " Builds a [`Packet`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `packet!([Args]: value)` uses a `const` item, checked by `cargo check`; `packet!(const [Args]: value)` uses an inline `const` block, and `packet!(const value)` infers the arguments."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_packet_8b71a21cb91fb41a as packet;
    impl<D: Direction> Copy for Packet<D> {}
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl<D: Direction> Clone for Packet<D> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(self.0, core::marker::PhantomData)
            };
        }
    }
    impl<D: Direction> Packet<D> {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_8b71a21cb91fb41a(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        impl<D: Direction> Packet<D> {
            const TYPEKIN_LAYOUT_ASSERT: () = {
                if !(size_of::<Packet<D>>() == size_of::<u32>()) {
                    core::panic!("invalid integral storage size");
                };
                if !(align_of::<Packet<D>>() == align_of::<u32>()) {
                    core::panic!("invalid integral storage alignment");
                };
            };
        }
        trait Seal<D: Direction> {
            fn conv_packet(self) -> u32;
        }
        trait Make<D: Direction>: Seal<D> {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Packet<D>
            where
                Self: Sized,
            {
                let raw = <Self as Seal<D>>::conv_packet(self);
                return <Packet<D>>::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Packet<D>, u32>
            where
                Self: Sized,
            {
                let raw = <Self as Seal<D>>::conv_packet(self);
                return <Packet<D>>::_try_make(raw);
            }
        }
        trait Math<D: Direction>: Seal<D> {}
        trait Bit<D: Direction>: Seal<D> {}
        trait Rel<D: Direction>: Seal<D> {}
        impl<D: Direction> Seal<D> for Packet<D> {
            #[inline(always)]
            fn conv_packet(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl<D: Direction> Bit<D> for Packet<D> {}
        impl<D: Direction> Make<D> for Packet<D> {}
        impl<D: Direction> Math<D> for Packet<D> {}
        impl<D: Direction> Rel<D> for Packet<D> {}
        impl<D: Direction> Seal<D> for u32 {
            #[inline(always)]
            fn conv_packet(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> Bit<D> for u32 {}
        impl<D: Direction> Math<D> for u32 {}
        impl<D: Direction> Rel<D> for u32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs<D: Direction> {
            type Output;
            fn add(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs<D: Direction> {
            type Output;
            fn sub(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs<D: Direction> {
            type Output;
            fn mul(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs<D: Direction> {
            type Output;
            fn div(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs<D: Direction> {
            type Output;
            fn rem(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs<D: Direction> {
            type Output;
            fn bitand(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs<D: Direction> {
            type Output;
            fn bitor(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs<D: Direction> {
            type Output;
            fn bitxor(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Packet<D>,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl<D: Direction> Packet<D> {
            pub const BITS: u32 = u32::BITS;
        }
        impl<D: Direction> Packet<D> {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value @ _) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (Self::_result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (Self::_result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                rhs: Self,
                carry: Self,
                add: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self).carrying_mul_add(
                    Self::raw(rhs),
                    Self::raw(carry),
                    Self::raw(add),
                );
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs<D>>::Value>
            where
                T: AddRhs<D>,
            {
                return <T as AddRhs<D>>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs<D>>::Value>
            where
                T: SubRhs<D>,
            {
                return <T as SubRhs<D>>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs<D>>::Value>
            where
                T: MulRhs<D>,
            {
                return <T as MulRhs<D>>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs<D>>::Value>
            where
                T: DivRhs<D>,
            {
                return <T as DivRhs<D>>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs<D>>::Value>
            where
                T: RemRhs<D>,
            {
                return <T as RemRhs<D>>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs<D>>::Value>
            where
                T: BitAndRhs<D>,
            {
                return <T as BitAndRhs<D>>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs<D>>::Value>
            where
                T: BitOrRhs<D>,
            {
                return <T as BitOrRhs<D>>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs<D>>::Value>
            where
                T: BitXorRhs<D>,
            {
                return <T as BitXorRhs<D>>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> Packet<D> {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Packet<D>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Packet<D>, u32>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 4294967295);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u32>
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if value >= 1 {
                    Ok({
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = value;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    })
                }
                else {
                    Err(value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if value >= 1 {
                    {
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = value;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    }
                }
                else {
                    core::panic!("Packet: map result not in 1..")
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as u32 == r && t < 4294967296.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            pub const DOMAIN: &'static str = "1..";
            pub const MIN: Self = {
                let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(
                    {
                        let value = 1;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Packet: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    },
                    core::marker::PhantomData,
                )
            };
            pub const MAX: Self = {
                let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(
                    {
                        let value = u32::MAX;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Packet: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    },
                    core::marker::PhantomData,
                )
            };
            #[doc = " The value clamped into the domain `1..`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u32) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return {
                    let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(
                        {
                            let value = raw;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("Packet: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU32::new_unchecked(value)
                            }
                        },
                        core::marker::PhantomData,
                    )
                };
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..`; `None` only for NaN, and the infinities clamp to the ends."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u32;
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some({
                    let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(
                        {
                            let value = raw;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("Packet: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU32::new_unchecked(value)
                            }
                        },
                        core::marker::PhantomData,
                    )
                });
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value >= 1;
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return if it >= 1 {
                    Ok({
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = it;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    })
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u32) -> Self {
                return if it >= 1 {
                    {
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = it;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    }
                }
                else {
                    core::panic!("Packet: value not in 1..")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u32) -> Result<Self, u32> {
                return if it >= 1 {
                    Ok({
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = it;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    })
                }
                else {
                    Err(it)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u32) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return {
                    let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(
                        {
                            let value = raw;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("Packet: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU32::new_unchecked(value)
                            }
                        },
                        core::marker::PhantomData,
                    )
                };
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 4294967295u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u32) -> Option<Self> {
                return if value >= 1 {
                    Some({
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = value;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    })
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u32) -> Self {
                return if value >= 1 {
                    {
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = value;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    }
                }
                else {
                    core::panic!("Packet: operation result not in 1..")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return if value >= 1 {
                    Some({
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = value;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    })
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u32) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl<D: Direction> Packet<D> {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u32)
                    as u32;
            }
        }
        impl<D: Direction> AsRef<u32> for Packet<D> {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return {
                    let non_zero: &core::num::NonZeroU32 = &self.0;
                    let raw = unsafe {
                        &*core::ptr::from_ref(non_zero).cast::<u32>()
                    };
                    debug_assert!(
                        *raw == non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    raw
                };
            }
        }
        impl<D: Direction> core::str::FromStr for Packet<D> {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value >= 1 {
                    Ok({
                        let () = <Packet<D>>::TYPEKIN_LAYOUT_ASSERT;
                        Self(
                            {
                                let value = value;
                                if cfg!(debug_assertions) && value == 0 {
                                    core::panic!(
                                        "Packet: zero cannot be stored"
                                    )
                                }
                                unsafe {
                                    core::num::NonZeroU32::new_unchecked(value)
                                }
                            },
                            core::marker::PhantomData,
                        )
                    })
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: Direction> From<Packet<D>> for usize {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl<D: Direction> From<Packet<D>> for isize {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_isize(value);
            }
        }
        impl<D: Direction> From<Packet<D>> for u32 {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_u32(value);
            }
        }
        impl<D: Direction> From<Packet<D>> for u64 {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_u64(value);
            }
        }
        impl<D: Direction> From<Packet<D>> for u128 {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_u128(value);
            }
        }
        impl<D: Direction> From<Packet<D>> for i64 {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_i64(value);
            }
        }
        impl<D: Direction> From<Packet<D>> for i128 {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_i128(value);
            }
        }
        impl<D: Direction> From<Packet<D>> for f64 {
            #[inline(always)]
            fn from(value: Packet<D>) -> Self {
                return <Packet<D>>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> TryFrom<Packet<D>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> TryFrom<Packet<D>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_isize(value);
            }
        }
        impl<D: Direction> TryFrom<Packet<D>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_u8(value);
            }
        }
        impl<D: Direction> TryFrom<Packet<D>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_u16(value);
            }
        }
        impl<D: Direction> TryFrom<Packet<D>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_i8(value);
            }
        }
        impl<D: Direction> TryFrom<Packet<D>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_i16(value);
            }
        }
        impl<D: Direction> TryFrom<Packet<D>> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_i32(value);
            }
        }
        impl<D: Direction> TryFrom<Packet<D>> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Packet<D>) -> Result<Self, Self::Error> {
                return <Packet<D>>::try_into_f32(value);
            }
        }
        impl<D: Direction> core::fmt::Debug for Packet<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Packet")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 4294967295);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    })
                    .finish();
            }
        }
        impl<D: Direction> core::hash::Hash for Packet<D> {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 4294967295);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    },
                    state,
                );
            }
        }
        impl<D: Direction> Eq for Packet<D> {}
        impl<D: Direction> Ord for Packet<D> {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl<D: Direction, T> AddRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs + rhs;
                let value = <Packet<D>>::_or_panic(value);
                return value;
            }
            type Value = Packet<D>;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => <Packet<D>>::_make_proven(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::Add<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as AddRhs<D>>::add(self, rhs);
            }
        }
        impl<D: Direction> core::ops::Add<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as AddRhs<D>>::add(self, rhs);
            }
        }
        impl<D: Direction> core::ops::AddAssign<Packet<D>> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self + rhs;
            }
        }
        impl<D: Direction> core::ops::AddAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self + rhs;
            }
        }
        impl<D: Direction, T> SubRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs - rhs;
                let value = <Packet<D>>::_or_panic(value);
                return value;
            }
            type Value = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => <Packet<D>>::_make(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::Sub<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as SubRhs<D>>::sub(self, rhs);
            }
        }
        impl<D: Direction> core::ops::Sub<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as SubRhs<D>>::sub(self, rhs);
            }
        }
        impl<D: Direction> core::ops::SubAssign<Packet<D>> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self - rhs;
            }
        }
        impl<D: Direction> core::ops::SubAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self - rhs;
            }
        }
        impl<D: Direction, T> MulRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs * rhs;
                let value = <Packet<D>>::_or_panic(value);
                return value;
            }
            type Value = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => <Packet<D>>::_make(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::Mul<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as MulRhs<D>>::mul(self, rhs);
            }
        }
        impl<D: Direction> core::ops::Mul<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as MulRhs<D>>::mul(self, rhs);
            }
        }
        impl<D: Direction> core::ops::MulAssign<Packet<D>> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self * rhs;
            }
        }
        impl<D: Direction> core::ops::MulAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self * rhs;
            }
        }
        impl<D: Direction, T> DivRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs / rhs;
                let value = <Packet<D>>::_or_panic(value);
                return value;
            }
            type Value = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => <Packet<D>>::_make(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::Div<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as DivRhs<D>>::div(self, rhs);
            }
        }
        impl<D: Direction> core::ops::Div<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs<D>>::div(self, rhs);
            }
        }
        impl<D: Direction> core::ops::DivAssign<Packet<D>> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self / rhs;
            }
        }
        impl<D: Direction> core::ops::DivAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self / rhs;
            }
        }
        impl<D: Direction, T> RemRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs % rhs;
                let value = <Packet<D>>::_or_panic(value);
                return value;
            }
            type Value = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => <Packet<D>>::_make(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::Rem<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as RemRhs<D>>::rem(self, rhs);
            }
        }
        impl<D: Direction> core::ops::Rem<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs<D>>::rem(self, rhs);
            }
        }
        impl<D: Direction> core::ops::RemAssign<Packet<D>> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self % rhs;
            }
        }
        impl<D: Direction> core::ops::RemAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self % rhs;
            }
        }
        impl<D: Direction, T> BitAndRhs<D> for T
        where
            T: Bit<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs & rhs;
                let value = <Packet<D>>::_or_panic(value);
                return value;
            }
            type Value = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => <Packet<D>>::_make(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::BitAnd<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as BitAndRhs<D>>::bitand(self, rhs);
            }
        }
        impl<D: Direction> core::ops::BitAnd<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitAndRhs<D>>::bitand(self, rhs);
            }
        }
        impl<D: Direction> core::ops::BitAndAssign<Packet<D>> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self & rhs;
            }
        }
        impl<D: Direction> core::ops::BitAndAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self & rhs;
            }
        }
        impl<D: Direction, T> BitOrRhs<D> for T
        where
            T: Bit<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs | rhs;
                let value = <Packet<D>>::_proven(value);
                return value;
            }
            type Value = Packet<D>;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => <Packet<D>>::_make_proven(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::BitOr<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as BitOrRhs<D>>::bitor(self, rhs);
            }
        }
        impl<D: Direction> core::ops::BitOr<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitOrRhs<D>>::bitor(self, rhs);
            }
        }
        impl<D: Direction> core::ops::BitOrAssign<Packet<D>> for Packet<D> {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self | rhs;
            }
        }
        impl<D: Direction> core::ops::BitOrAssign<u32> for Packet<D> {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self | rhs;
            }
        }
        impl<D: Direction, T> BitXorRhs<D> for T
        where
            T: Bit<D> + Seal<D>,
        {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Packet<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                let value = lhs ^ rhs;
                let value = <Packet<D>>::_or_panic(value);
                return value;
            }
            type Value = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Packet<D>,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = <Packet<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_packet(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => <Packet<D>>::_make(value),
                    None => None,
                };
            }
        }
        impl<D: Direction> core::ops::BitXor<Packet<D>> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Packet<D>,
            ) -> Self::Output {
                return <Packet<D> as BitXorRhs<D>>::bitxor(self, rhs);
            }
        }
        impl<D: Direction> core::ops::BitXor<u32> for Packet<D> {
            type Output = Packet<D>;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitXorRhs<D>>::bitxor(self, rhs);
            }
        }
        impl<D: Direction> core::ops::BitXorAssign<Packet<D>> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Packet<D>,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<D: Direction> core::ops::BitXorAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<D: Direction> core::ops::Shl<u32> for Packet<D> {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        impl<D: Direction> core::ops::ShlAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl<D: Direction> core::ops::Shr<u32> for Packet<D> {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        impl<D: Direction> core::ops::ShrAssign<u32> for Packet<D> {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl<D: Direction> core::ops::Not for Packet<D> {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl<D: Direction> core::fmt::Binary for Packet<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::Octal for Packet<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::LowerHex for Packet<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::UpperHex for Packet<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<D: Direction> PartialEq<Packet<D>> for Packet<D>
        where
            Packet<D>: Seal<D> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Packet<D>,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <Packet<D> as Seal<D>>::conv_packet(*rhs);
                return lhs == rhs;
            }
        }
        impl<D: Direction> PartialEq<u32> for Packet<D>
        where
            u32: Seal<D> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal<D>>::conv_packet(*rhs);
                return lhs == rhs;
            }
        }
        impl<D: Direction> PartialOrd<Packet<D>> for Packet<D>
        where
            Packet<D>: Seal<D> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Packet<D>,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <Packet<D> as Seal<D>>::conv_packet(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Packet<D>,
            ) -> bool {
                return Self::raw(*self)
                    < <Packet<D> as Seal<D>>::conv_packet(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Packet<D>,
            ) -> bool {
                return Self::raw(*self)
                    <= <Packet<D> as Seal<D>>::conv_packet(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Packet<D>,
            ) -> bool {
                return Self::raw(*self)
                    > <Packet<D> as Seal<D>>::conv_packet(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Packet<D>,
            ) -> bool {
                return Self::raw(*self)
                    >= <Packet<D> as Seal<D>>::conv_packet(*rhs);
            }
        }
        impl<D: Direction> PartialOrd<u32> for Packet<D>
        where
            u32: Seal<D> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal<D>>::conv_packet(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) < <u32 as Seal<D>>::conv_packet(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) <= <u32 as Seal<D>>::conv_packet(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) > <u32 as Seal<D>>::conv_packet(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) >= <u32 as Seal<D>>::conv_packet(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use packet::Packet;
#[allow(unused_imports)]
pub use packet::packet;
#[doc(hidden)]
#[allow(dead_code)]
#[allow(non_snake_case)]
mod typekin_marker_tree_for_Packet {
    trait MarkerTreeRoot {}
    #[allow(private_bounds)]
    pub trait Direction:
        MarkerTreeRoot
        + Clone
        + Copy
        + core::fmt::Debug
        + Default
        + PartialEq
        + Eq
        + core::hash::Hash
        + PartialOrd
        + Ord
    {
    }
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::default::Default,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct In;

    impl MarkerTreeRoot for In {}
    impl Direction for In {}
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::default::Default,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct Out;

    impl MarkerTreeRoot for Out {}
    impl Direction for Out {}
}
#[allow(unused_imports)]
pub use typekin_marker_tree_for_Packet::Direction;
#[allow(unused_imports)]
pub use typekin_marker_tree_for_Packet::In;
#[allow(unused_imports)]
pub use typekin_marker_tree_for_Packet::Out;

// `port!(0)` would not compile:
// error[E0080]: evaluation panicked: Port: literal not in 1..=1023 | 49_152..=65_535: 0
const HTTPS: Port = port!(443);

fn first<D: Direction>() -> Packet<D> {
    // Inside generic code, the inline form infers the arguments.
    return packet!(const 1);
}

fn main() {
    let ssh = port!(22);
    let inbound: Packet<In> = first();
    let outbound = packet!([Out]: 7);

    println!("{} {}", HTTPS.raw(), ssh.raw());
    println!("{} {}", inbound.raw(), outbound.raw());
}
