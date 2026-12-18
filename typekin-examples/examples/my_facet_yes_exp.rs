// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! The default mode implements the runtime traits. The prelude brings
//! methods such as `checked_add` into scope; operators need no import.

use typekin::prelude::*;

#[doc(hidden)]
mod my_u32_with_rt {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct MyU32WithRt(u32);

    #[doc(hidden)]
    pub struct MyU32WithRtItems;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::rt::assert_layout::<MyU32WithRt, u32>();
        pub struct Token;

        impl typekin::rt::Seal<MyU32WithRt, Token> for super::MyFriend {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return super::MyFriend::my_conv(self);
            }
        }
        impl typekin::rt::TryMake<MyU32WithRt, Token> for super::MyFriend {}
        impl typekin::rt::Make<MyU32WithRt, Token> for super::MyFriend {}
        impl typekin::rt::Grant<(Token, Self)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        impl typekin::rt::Grant<(Token, u16)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        impl typekin::rt::Grant<(Token, u32)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, true, true, true>;
        }
        impl typekin::rt::Grant<(Token, u8)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::Grant<(Token, usize)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::rt::Aspects>:
            typekin::rt::ApplyAdd<W, Token>
            + typekin::rt::ApplySub<W, Token>
            + typekin::rt::ApplyMul<W, Token>
            + typekin::rt::ApplyDiv<W, Token>
            + typekin::rt::ApplyRem<W, Token>
        {
        }
        impl MathRhs<MyU32WithRt> for MyU32WithRt {}
        impl typekin::rt::MathSlots<MyU32WithRt, Token> for MyU32WithRt {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        impl MathRhs<MyU32WithRt> for u32 {}
        impl<T> typekin::rt::MathSlots<T, Token> for MyU32WithRt
        where
            T: typekin::rt::Math<MyU32WithRt, Token>,
        {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        trait BitRhs<W: typekin::rt::Aspects>:
            typekin::rt::ApplyBitAnd<W, Token>
            + typekin::rt::ApplyBitOr<W, Token>
            + typekin::rt::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<MyU32WithRt> for MyU32WithRt {}
        impl typekin::rt::BitSlots<MyU32WithRt, Token> for MyU32WithRt {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl BitRhs<MyU32WithRt> for u32 {}
        impl<T> typekin::rt::BitSlots<T, Token> for MyU32WithRt
        where
            T: typekin::rt::Bit<MyU32WithRt, Token>,
        {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl MyU32WithRt {
            pub const BITS: u32 = u32::BITS;
        }
        impl MyU32WithRt {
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
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).isqrt(),
                );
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
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return MyU32WithRtItems::result_or_panic(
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
            pub const fn to_be(self) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).to_be(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).to_le(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(value: Self) -> Self {
                return MyU32WithRtItems::result_or_panic(u32::from_be(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return MyU32WithRtItems::result_or_panic(u32::from_le(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32WithRtItems::result_or_panic(u32::from_ne_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32WithRtItems::result_or_panic(u32::from_be_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32WithRtItems::result_or_panic(u32::from_le_bytes(
                    bytes,
                ));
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
                return MyU32WithRtItems::result_or_panic(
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
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => MyU32WithRtItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => MyU32WithRtItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => MyU32WithRtItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).pow(exp),
                );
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
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => MyU32WithRtItems::make(value),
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
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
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
                    Some(value) => MyU32WithRtItems::make(value),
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
                return MyU32WithRtItems::result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => MyU32WithRtItems::make(value),
                    None => None,
                };
            }
        }
        impl MyU32WithRt {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> MyU32WithRt
            where
                T: typekin::rt::Make<MyU32WithRt, Token>,
            {
                return <T as typekin::rt::Make<MyU32WithRt, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<MyU32WithRt, u32>
            where
                T: typekin::rt::TryMake<MyU32WithRt, Token>,
            {
                return<T as typekin::rt::TryMake<MyU32WithRt, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> MyU32WithRt {
                return MyU32WithRtItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0;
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
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(MyU32WithRtItems::or_panic(it));
            }
        }
        impl MyU32WithRtItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> MyU32WithRt {
                return MyU32WithRt(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: u32) -> MyU32WithRt {
                return MyU32WithRt(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u32) -> Option<MyU32WithRt> {
                return Some(MyU32WithRt(value));
            }
        }
        impl MyU32WithRt {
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
        impl typekin::proof::IntKin for MyU32WithRt {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, u32::BITS)
                    .with_extremes(Self(u32::MIN), Self(u32::MAX), "")
                    .with_declaration(12813270663402020734u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u32> for MyU32WithRt {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU32WithRt {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::rt::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<MyU32WithRt> for usize {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<MyU32WithRt> for isize {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for u32 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for u64 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for u128 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for i64 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for i128 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for f64 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<MyU32WithRt> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<MyU32WithRt> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<MyU32WithRt> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<MyU32WithRt> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<MyU32WithRt> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<MyU32WithRt> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<MyU32WithRt> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<MyU32WithRt> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyU32WithRt").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU32WithRt {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for MyU32WithRt {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for MyU32WithRt {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for MyU32WithRt {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::rt::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::rt::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::rt::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for MyU32WithRt
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::rt::Seal<MyU32WithRt, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for MyU32WithRt
        where
            u32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                return <Self as typekin::rt::Compare<Token>>::compare_friend(
                    self,
                    rhs,
                );
            }
        }
        impl typekin::rt::Typekin for MyU32WithRt {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::rt::conversions::U32;
            const FAILURE_VALUE: &'static str = "MyU32WithRt: value rejected";
            const FAILURE_RESULT: &'static str =
                "MyU32WithRt: operation result rejected";
            const FAILURE_MAP: &'static str =
                "MyU32WithRt: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "MyU32WithRt: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyU32WithRt: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyU32WithRt: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(MyU32WithRtItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl typekin::rt::Construct for MyU32WithRt {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return MyU32WithRtItems::or_panic(it);
            }
        }
        impl typekin::rt::TypekinCore for MyU32WithRt {
            type Operations = typekin::rt::DefaultUnsignedCore;
        }
        impl typekin::rt::Aspects for MyU32WithRt {
            type Arith = typekin::rt::Primitive;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::TypekinMath<Token> for MyU32WithRt {
            type Operations = typekin::rt::DefaultIntegerOps;
        }
    };
}
#[allow(unused_imports)]
pub use my_u32_with_rt::MyU32WithRt;

#[derive(Copy, Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

// Stable const methods remain inherent, just as in `my_rt_no`.
const ONES: u32 = MyU32WithRt::make(0b1101).count_ones();
const HIGH_BYTE: u8 = MyU32WithRt::make(0x1234_5678).byte3();

fn main() {
    assert_eq!(ONES, 3);
    assert_eq!(HIGH_BYTE, 0x12);
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32WithRt::of(lhs);
    let rhs = MyU32WithRt::of(rhs);
    // Automatic widening, self and a custom conversion share one protocol.
    assert_eq!(MyU32WithRt::of(13_u8), lhs);
    assert_eq!(MyU32WithRt::of(lhs), lhs);
    assert_eq!(MyU32WithRt::of(MyFriend(3)), rhs);
    assert_eq!(lhs.checked_add(rhs).map(MyU32WithRt::raw), Some(19));

    let range = (1..4)
        .map(MyU32WithRt::make)
        .map(MyU32WithRt::raw)
        .collect::<Vec<_>>();
    assert_eq!(
        range,
        [
            1,
            2,
            3
        ]
    );

    println!("{:?}", lhs + rhs);
}
