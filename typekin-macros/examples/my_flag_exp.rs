#[doc(hidden)]
mod __my_flag {
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::Eq,
        ::core::cmp::PartialEq,
        ::core::cmp::Ord,
        ::core::cmp::PartialOrd,
        ::core::marker::Copy,
        ::core::hash::Hash,
        ::core::fmt::Debug,
    )]
    #[repr(u128)]
    pub enum MyFlag {
        Z = 0,
        A = 10,
        B,
        C = 40,
    }
    #[derive(
        ::core::clone::Clone, ::core::cmp::PartialEq, ::core::marker::Copy,
    )]
    #[repr(transparent)]
    pub struct MyFlags(u128);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(clippy::unnecessary_cast)]
        const KNOWN: u128 = 0 as u128
            | MyFlag::Z as u128
            | MyFlag::A as u128
            | MyFlag::B as u128
            | MyFlag::C as u128;
        if !(size_of::<MyFlags>() == size_of::<u128>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyFlags>() == align_of::<u128>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_my_flags(self) -> u128;
        }
        trait __Make: __Seal {
            #[inline(always)]
            fn make(self) -> MyFlags
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for MyFlags {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return Self::raw(self);
            }
        }
        impl __Seal for MyFlag {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl __Bit for MyFlag {}
        impl __Make for MyFlag {}
        impl __Make for MyFlags {}
        impl __Seal for u128 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Bit for u128 {}
        impl __Make for u128 {}
        impl __Math for u128 {}
        impl __Rel for u128 {}
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u16 {}
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u32 {}
        impl __Seal for u64 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u64 {}
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u8 {}
        impl __Seal for usize {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;
        }
        impl MyFlags {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u128::BITS;
        }
        impl MyFlags {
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).isqrt());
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
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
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
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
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
        }
        impl MyFlags {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> MyFlags
            where
                __T: __Make,
            {
                return <__T as __Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<MyFlags, u128>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u128) -> MyFlags {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u128 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let it = Self::raw(self);
                return it as u128;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                function: __F,
            ) -> Result<Self, u128>
            where
                __F: FnOnce(u128) -> u128,
            {
                let value = function(Self::raw(self));
                return Ok(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Self
            where
                __F: FnOnce(u128) -> u128,
            {
                let value = function(Self::raw(self));
                return Self(value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let r = Self::raw(self);
                let t = r as i128;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_make(it: u128) -> Result<Self, u128> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u128) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u128) -> Result<Self, u128> {
                return Ok(Self::_or_panic(it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u128::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((
                1u128,
                &[
                    (
                        0u128,
                        false,
                        0u128,
                        false,
                        340282366920938463463374607431768211455u128,
                    ),
                ],
            ));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u128) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(value: u128) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u128) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl MyFlags {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte4(self) -> u8 {
                return (Self::raw(self) >> 8 * 4usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte5(self) -> u8 {
                return (Self::raw(self) >> 8 * 5usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte6(self) -> u8 {
                return (Self::raw(self) >> 8 * 6usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte7(self) -> u8 {
                return (Self::raw(self) >> 8 * 7usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte8(self) -> u8 {
                return (Self::raw(self) >> 8 * 8usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte9(self) -> u8 {
                return (Self::raw(self) >> 8 * 9usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte10(self) -> u8 {
                return (Self::raw(self) >> 8 * 10usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte11(self) -> u8 {
                return (Self::raw(self) >> 8 * 11usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte12(self) -> u8 {
                return (Self::raw(self) >> 8 * 12usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte13(self) -> u8 {
                return (Self::raw(self) >> 8 * 13usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte14(self) -> u8 {
                return (Self::raw(self) >> 8 * 14usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte15(self) -> u8 {
                return (Self::raw(self) >> 8 * 15usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word2(self) -> u16 {
                return (Self::raw(self) >> 16 * 2usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word3(self) -> u16 {
                return (Self::raw(self) >> 16 * 3usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word4(self) -> u16 {
                return (Self::raw(self) >> 16 * 4usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word5(self) -> u16 {
                return (Self::raw(self) >> 16 * 5usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word6(self) -> u16 {
                return (Self::raw(self) >> 16 * 6usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word7(self) -> u16 {
                return (Self::raw(self) >> 16 * 7usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword1(self) -> u32 {
                return (Self::raw(self) >> 32 * 1usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword2(self) -> u32 {
                return (Self::raw(self) >> 32 * 2usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword3(self) -> u32 {
                return (Self::raw(self) >> 32 * 3usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn qword0(self) -> u64 {
                return (Self::raw(self) >> 64 * 0usize
                    & 0xFFFFFFFFFFFFFFFF as u128)
                    as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn qword1(self) -> u64 {
                return (Self::raw(self) >> 64 * 1usize
                    & 0xFFFFFFFFFFFFFFFF as u128)
                    as u64;
            }
        }
        impl AsRef<u128> for MyFlags {
            #[inline(always)]
            fn as_ref(&self) -> &u128 {
                return &self.0;
            }
        }
        impl From<MyFlags> for u128 {
            #[inline(always)]
            fn from(value: MyFlags) -> Self {
                return <MyFlags>::into_u128(value);
            }
        }
        impl TryFrom<MyFlags> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_usize(value);
            }
        }
        impl TryFrom<MyFlags> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_isize(value);
            }
        }
        impl TryFrom<MyFlags> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_u8(value);
            }
        }
        impl TryFrom<MyFlags> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_u16(value);
            }
        }
        impl TryFrom<MyFlags> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_u32(value);
            }
        }
        impl TryFrom<MyFlags> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_u64(value);
            }
        }
        impl TryFrom<MyFlags> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_i8(value);
            }
        }
        impl TryFrom<MyFlags> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_i16(value);
            }
        }
        impl TryFrom<MyFlags> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_i32(value);
            }
        }
        impl TryFrom<MyFlags> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_i64(value);
            }
        }
        impl TryFrom<MyFlags> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyFlags) -> Result<Self, Self::Error> {
                return <MyFlags>::try_into_i128(value);
            }
        }
        impl core::fmt::Debug for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyFlags").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyFlags {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl Eq for MyFlags {}
        impl Ord for MyFlags {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl __BitAndRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs & rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                lhs: MyFlags,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = __Seal::conv_my_flags(rhs);
                let value = lhs & rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u128,
            ) -> Self::Output {
                return <u128 as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyFlag,
            ) {
                *self = <MyFlag as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl __BitOrRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs | rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                lhs: MyFlags,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = __Seal::conv_my_flags(rhs);
                let value = lhs | rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u128,
            ) -> Self::Output {
                return <u128 as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyFlag,
            ) {
                *self = <MyFlag as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl __BitXorRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs ^ rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                lhs: MyFlags,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = __Seal::conv_my_flags(rhs);
                let value = lhs ^ rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u128,
            ) -> Self::Output {
                return <u128 as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyFlag,
            ) {
                *self = <MyFlag as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<u32> for MyFlags {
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
        impl core::ops::ShlAssign<u32> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<u32> for MyFlags {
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
        impl core::ops::ShrAssign<u32> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u128> for MyFlags
        where
            u128: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u128,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u128 as __Seal>::conv_my_flags(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u128> for MyFlags
        where
            u128: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u128,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u128 as __Seal>::conv_my_flags(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    < <u128 as __Seal>::conv_my_flags(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    <= <u128 as __Seal>::conv_my_flags(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    > <u128 as __Seal>::conv_my_flags(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    >= <u128 as __Seal>::conv_my_flags(*rhs);
            }
        }
        impl PartialOrd for MyFlags {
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
        impl MyFlags {
            #[allow(non_upper_case_globals)]
            pub const Z: Self = Self::_or_panic(MyFlag::Z as u128);
            #[allow(non_upper_case_globals)]
            pub const A: Self = Self::_or_panic(MyFlag::A as u128);
            #[allow(non_upper_case_globals)]
            pub const B: Self = Self::_or_panic(MyFlag::B as u128);
            #[allow(non_upper_case_globals)]
            pub const C: Self = Self::_or_panic(MyFlag::C as u128);
            #[must_use]
            #[inline(always)]
            pub const fn bits(self) -> u128 {
                return MyFlags::raw(self);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u128) -> Self {
                return Self::_or_panic(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> Self {
                return Self::from_bits_retain(0);
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> Self {
                return Self::from_bits_retain(KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> Self {
                return Self::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn known_bits(self) -> u128 {
                return self.bits() & KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn unknown_bits(self) -> u128 {
                return self.bits() & !KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_known_bits(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_unknown_bits(self) -> Self {
                return Self::from_bits_retain(self.unknown_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_unknown_bits(self) -> bool {
                return self.unknown_bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(bits: u128) -> Option<Self> {
                return if bits & !KNOWN != 0 {
                    None
                }
                else {
                    Some(Self::from_bits_retain(bits))
                };
            }
            #[inline(always)]
            pub const fn try_as_known_bits_only(self) -> Result<Self, Self> {
                return if self.contains_unknown_bits() {
                    Err(self)
                }
                else {
                    Ok(self)
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(bits: u128) -> Self {
                return Self::from_bits_retain(bits & KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub fn from_name(name: &str) -> Option<Self> {
                return match MyFlag::from_name(name) {
                    Some(flag) => Some(flag.into_value()),
                    None => None,
                };
            }
            #[inline(always)]
            pub const fn into_flag(self) -> Result<MyFlag, Self> {
                let items = MyFlag::items();
                let max = items.len();
                let mut i = 0;
                while i < max {
                    let flag = items[i];
                    if flag.raw() == self.bits() {
                        return Ok(flag);
                    }
                    i += 1;
                }
                return Err(self);
            }
            #[inline(always)]
            pub fn iter_known_flags(self) -> impl Iterator<Item = MyFlag> {
                return __IterFlags {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter(self) -> impl Iterator<Item = Self> {
                return __IterValues {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter_names(
                self
            ) -> impl Iterator<Item = (&'static str, Self)> {
                return self
                    .iter_known_flags()
                    .map(|flag| (flag.name(), flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_defined_names()
            -> impl Iterator<Item = (&'static str, Self)> {
                return MyFlag::iter()
                    .map(|flag| (flag.name(), flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_equal_names(
                self
            ) -> impl Iterator<Item = &'static str> {
                return MyFlag::iter()
                    .filter(move |flag| {
                        return flag.raw() == self.bits();
                    })
                    .map(|flag| flag.name());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(self) -> bool {
                return self.bits() == 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_all(self) -> bool {
                return self.bits() & KNOWN == KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_exactly_all_known_bits(self) -> bool {
                return self.bits() == KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersects(
                self,
                that: Self,
            ) -> bool {
                return self.bits() & that.bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub fn contains<__T>(
                self,
                that: __T,
            ) -> bool
            where
                __T: Into<Self>,
            {
                return self.contains_all(that.into());
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_all(
                self,
                that: Self,
            ) -> bool {
                return self.bits() & that.bits() == that.bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn truncated(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }
            #[inline(always)]
            pub const fn truncate(&mut self) {
                *self = self.truncated();
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() | that.bits());
            }
            #[inline(always)]
            pub const fn insert(
                &mut self,
                that: Self,
            ) {
                *self = self.inserted(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn removed(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & !that.bits());
            }
            #[inline(always)]
            pub const fn remove(
                &mut self,
                that: Self,
            ) {
                *self = self.removed(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn toggled(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() ^ that.bits());
            }
            #[inline(always)]
            pub const fn toggle(
                &mut self,
                that: Self,
            ) {
                *self = self.toggled(that);
            }
            #[inline(always)]
            pub const fn set(
                &mut self,
                that: Self,
                value: bool,
            ) {
                if value {
                    self.insert(that);
                }
                else {
                    self.remove(that);
                }
            }
            #[inline(always)]
            pub const fn clear(&mut self) {
                *self = Self::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersection(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & that.bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn union(
                self,
                that: Self,
            ) -> Self {
                return self.inserted(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn difference(
                self,
                that: Self,
            ) -> Self {
                return self.removed(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn symmetric_difference(
                self,
                that: Self,
            ) -> Self {
                return self.toggled(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn complemented(self) -> Self {
                return Self::from_bits_retain(!self.bits() & KNOWN);
            }
            #[inline(always)]
            pub const fn complement(&mut self) {
                *self = self.complemented();
            }
        }
        impl From<MyFlag> for MyFlags {
            #[inline(always)]
            fn from(flag: MyFlag) -> Self {
                return flag.into_value();
            }
        }
        impl core::ops::Not for MyFlags {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.complemented();
            }
        }
        impl MyFlag {
            #[must_use]
            #[inline(always)]
            pub const fn name(self) -> &'static str {
                return match self {
                    MyFlag::Z => "Z",
                    MyFlag::A => "A",
                    MyFlag::B => "B",
                    MyFlag::C => "C",
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn items() -> &'static [Self] {
                const ITEMS: &'static [MyFlag] = &[
                    MyFlag::Z,
                    MyFlag::A,
                    MyFlag::B,
                    MyFlag::C,
                ];
                return ITEMS;
            }
            #[must_use]
            #[inline(always)]
            pub fn from_name(name: &str) -> Option<Self> {
                return match name {
                    "Z" => Some(MyFlag::Z),
                    "A" => Some(MyFlag::A),
                    "B" => Some(MyFlag::B),
                    "C" => Some(MyFlag::C),
                    _ => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u128 {
                return self as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_value(self) -> MyFlags {
                return MyFlags::from_bits_retain(self.raw());
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> MyFlags {
                return MyFlags::from_bits_retain(KNOWN);
            }
            #[inline(always)]
            pub fn iter() -> impl Iterator<Item = Self> {
                return __IterItems { index: 0 };
            }
            #[inline(always)]
            pub fn iter_values() -> impl Iterator<Item = MyFlags> {
                return __IterValues {
                    source: KNOWN,
                    remaining: KNOWN,
                    index: 0,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                that: Self,
            ) -> MyFlags {
                return self.into_value().inserted(that.into_value());
            }
        }
        impl MyFlag {
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u128) -> MyFlags {
                return MyFlags::from_bits_retain(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> MyFlags {
                return MyFlags::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> MyFlags {
                return MyFlags::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(bits: u128) -> Option<MyFlags> {
                return MyFlags::from_bits(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(bits: u128) -> MyFlags {
                return MyFlags::from_bits_truncate(bits);
            }
            #[inline(always)]
            pub fn iter_defined_names()
            -> impl Iterator<Item = (&'static str, MyFlags)> {
                return MyFlags::iter_defined_names();
            }
        }
        impl core::fmt::Display for MyFlag {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.name(), f);
            }
        }
        impl<__T> core::ops::BitAnd<__T> for MyFlag
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: __T,
            ) -> Self::Output {
                let rhs = __FlagSeal::conv_my_flag(rhs);
                return MyFlags::from_bits_retain(self.raw() & rhs);
            }
        }
        impl<__T> core::ops::BitOr<__T> for MyFlag
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: __T,
            ) -> Self::Output {
                let rhs = __FlagSeal::conv_my_flag(rhs);
                return MyFlags::from_bits_retain(self.raw() | rhs);
            }
        }
        impl<__T> core::ops::BitXor<__T> for MyFlag
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: __T,
            ) -> Self::Output {
                let rhs = __FlagSeal::conv_my_flag(rhs);
                return MyFlags::from_bits_retain(self.raw() ^ rhs);
            }
        }
        impl core::ops::Shl<u32> for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() << rhs;
            }
        }
        impl core::ops::Shr<u32> for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() >> rhs;
            }
        }
        impl PartialEq<MyFlags> for MyFlag {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &MyFlags,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialEq<MyFlag> for MyFlags {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &MyFlag,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialOrd<MyFlags> for MyFlag {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &MyFlags,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&rhs.raw());
            }
        }
        impl core::ops::Not for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        struct __IterItems {
            index: usize,
        }
        impl Iterator for __IterItems {
            type Item = MyFlag;
            fn next(&mut self) -> Option<Self::Item> {
                let items = MyFlag::items();
                if self.index < items.len() {
                    let next = items[self.index];
                    self.index += 1;
                    return Some(next);
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let left = MyFlag::items().len() - self.index;
                return (left, Some(left));
            }
        }
        struct __IterFlags {
            source: u128,
            remaining: u128,
            index: usize,
        }
        impl Iterator for __IterFlags {
            type Item = MyFlag;
            fn next(&mut self) -> Option<Self::Item> {
                let items = MyFlag::items();
                while self.index < items.len() && self.remaining != 0 {
                    let flag = items[self.index];
                    let bits = flag.raw();
                    self.index += 1;
                    if self.source & bits == bits && self.remaining & bits != 0
                    {
                        self.remaining &= !bits;
                        return Some(flag);
                    }
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                return (0, Some(self.remaining.count_ones() as usize));
            }
        }
        struct __IterValues {
            source: u128,
            remaining: u128,
            index: usize,
        }
        impl Iterator for __IterValues {
            type Item = MyFlags;
            fn next(&mut self) -> Option<Self::Item> {
                let items = MyFlag::items();
                while self.index < items.len() && self.remaining != 0 {
                    let flag = items[self.index];
                    let bits = flag.raw();
                    self.index += 1;
                    if self.source & bits == bits && self.remaining & bits != 0
                    {
                        self.remaining &= !bits;
                        return Some(flag.into_value());
                    }
                }
                if self.remaining != 0 {
                    let unknown = self.remaining;
                    self.remaining = 0;
                    return Some(<Self::Item>::from_bits_retain(unknown));
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let most = self.remaining.count_ones() as usize;
                let least = if most == 0 { 0 } else { 1 };
                return (least, Some(most));
            }
        }
        trait __FlagSeal {
            fn conv_my_flag(self) -> u128;
        }
        trait __FlagBit: __FlagSeal {}
        impl __FlagSeal for MyFlag {
            #[inline(always)]
            fn conv_my_flag(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl __FlagBit for MyFlag {}
        impl __FlagSeal for MyFlags {
            #[inline(always)]
            fn conv_my_flag(self) -> u128 {
                return MyFlags::raw(self);
            }
        }
        impl __FlagBit for MyFlags {}
        impl core::fmt::Display for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __source = self.bits();
                let mut __remaining = __source;
                let mut first = true;
                let items = MyFlag::items();
                let mut __index = 0;
                while __index < items.len() {
                    let flag = items[__index];
                    let bits = flag.raw();
                    __index += 1;
                    if __source & bits == bits && __remaining & bits != 0 {
                        if !first {
                            formatter.write_str(" | ")?;
                        }
                        formatter.write_str(flag.name())?;
                        first = false;
                        __remaining &= !bits;
                    }
                }
                if __remaining != 0 {
                    if !first {
                        formatter.write_str(" | ")?;
                    }
                    return core::fmt::Write::write_fmt(
                        formatter,
                        format_args!(
                            "0x{:x}",
                            __remaining as ::core::primitive::u128,
                        ),
                    );
                }
                return Ok(());
            }
        }
        impl core::str::FromStr for MyFlag {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(__source.trim()).ok_or(());
            }
        }
        impl core::str::FromStr for MyFlags {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __source = __source.trim();
                let mut bits: u128 = 0;
                if !__source.is_empty() {
                    for part in __source.split('|') {
                        let part = part.trim();
                        if part.is_empty() {
                            return Err(());
                        }
                        let value = if let Some(hex) = part.strip_prefix("0x") {
                            if hex.is_empty() {
                                return Err(());
                            }
                            match <u128>::from_str_radix(hex, 16) {
                                Ok(value) => value as u128,
                                Err(_) => {
                                    return Err(());
                                }
                            }
                        }
                        else {
                            match MyFlag::from_name(part) {
                                Some(flag) => flag.raw(),
                                None => {
                                    return Err(());
                                }
                            }
                        };
                        bits |= value;
                    }
                }
                return Ok(Self(bits));
            }
        }
    };
}
#[allow(unused_imports)]
pub use __my_flag::MyFlag;
#[allow(unused_imports)]
pub use __my_flag::MyFlags;
#[doc(hidden)]
#[allow(dead_code)]
#[allow(non_snake_case)]
mod __typekin_marker_tree_for_MyFlag {
    trait MarkerTreeRoot {}
    #[allow(private_bounds)]
    pub trait FlagState:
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
    pub struct Enabled;

    impl MarkerTreeRoot for Enabled {}
    impl FlagState for Enabled {}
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
    pub struct Disabled;

    impl MarkerTreeRoot for Disabled {}
    impl FlagState for Disabled {}
}
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyFlag::Disabled;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyFlag::Enabled;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyFlag::FlagState;

const A_BITS: u128 = MyFlag::A.into_value().bits();

fn main() {
    let lhs = MyFlag::A;
    let rhs = MyFlag::B.into_value();

    assert_eq!(lhs.to_string(), "A");
    assert_eq!(A_BITS, 10);
    assert_eq!(lhs.into_value().to_string(), "A");
    assert_eq!(
        "A | 0x1".parse::<MyFlags>().unwrap().bits(),
        MyFlag::B.raw(),
    );
    println!("{:?}", (lhs & rhs) == (lhs & rhs));
    println!("{}", rhs & lhs);
    println!("{}", lhs & rhs);
    println!("{}", lhs);

    for x in MyFlag::items() {
        println!("{}", x.name());
    }

    let v: MyFlags = MyFlag::C & MyFlag::B;
    println!("auto-conv: {:?}", v);
}
