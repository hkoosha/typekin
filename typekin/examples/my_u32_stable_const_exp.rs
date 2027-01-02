// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! By default, everything that typekin's minimum Rust version can call in a
//! constant is `const`. Operators and `of` need const traits, so they are only
//! `const` with typekin's `nightly` feature, as in `my_facet_nightly`. Use
//! `without = konst`, as in `my_u32_non_const`, for a runtime validator.

#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        const_unsigned_bigint_helpers,
        derive_const
    )
)]

use typekin::prelude::*;

#[doc(hidden)]
mod __my_u32 {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct MyU32(u32);

    #[doc(hidden)]
    pub struct MyU32Items;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<MyU32, u32>();
        pub struct Token;

        impl typekin::facet::Seal<MyU32, Token> for super::MyFriend {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return super::MyFriend::my_conv(self);
            }
        }
        impl typekin::facet::TryMake<MyU32, Token> for super::MyFriend {
            type Rejection = u32;
            #[inline(always)]
            fn try_make(self) -> Result<MyU32, u32> {
                return <MyU32 as typekin::facet::Typekin>::try_construct(
                    <Self as typekin::facet::Seal<MyU32, Token>>::conversion(
                        self,
                    ),
                );
            }
        }
        impl typekin::facet::Make<MyU32, Token> for super::MyFriend {}
        impl typekin::facet::Grant<(Token, Self)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for MyU32 {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        impl typekin::facet::Grant<(Token, u8)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::facet::Grant<(Token, usize)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<MyU32> for MyU32 {}
        impl typekin::facet::MathSlots<MyU32, Token> for MyU32 {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<MyU32> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for MyU32
        where
            T: typekin::facet::Math<MyU32, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<MyU32> for MyU32 {}
        impl typekin::facet::BitSlots<MyU32, Token> for MyU32 {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<MyU32> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for MyU32
        where
            T: typekin::facet::Bit<MyU32, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl MyU32 {
            pub const BITS: u32 = u32::BITS;
        }
        impl MyU32 {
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
                return MyU32Items::result_or_panic(Self::raw(self).isqrt());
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
                return MyU32Items::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return MyU32Items::result_or_panic(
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
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => MyU32Items::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return MyU32Items::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => MyU32Items::make(value),
                    None => None,
                };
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
                return MyU32Items::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return MyU32Items::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(value: Self) -> Self {
                return MyU32Items::result_or_panic(u32::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return MyU32Items::result_or_panic(u32::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32Items::result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32Items::result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32Items::result_or_panic(u32::from_le_bytes(bytes));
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
                return MyU32Items::result_or_panic(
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
                return MyU32Items::result_or_panic(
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
                    Some(value) => MyU32Items::make(value),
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
                    Some(value) => MyU32Items::make(value),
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
                    Some(value) => MyU32Items::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return MyU32Items::result_or_panic(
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
                return MyU32Items::result_or_panic(Self::raw(self).pow(exp));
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
                return MyU32Items::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => MyU32Items::make(value),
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
                return MyU32Items::result_or_panic(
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
                    Some(value) => MyU32Items::make(value),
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
                return MyU32Items::result_or_panic(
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
                    Some(value) => MyU32Items::make(value),
                    None => None,
                };
            }
        }
        impl MyU32 {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> MyU32
            where
                T: typekin::facet::Make<MyU32, Token>,
            {
                return <T as typekin::facet::Make<MyU32, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<MyU32, u32>
            where
                T: typekin::facet::TryMake<MyU32, Token, Rejection = u32>,
            {
                return <T as typekin::facet::TryMake<MyU32, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> MyU32 {
                return MyU32Items::or_panic(it);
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
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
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
                return Ok(MyU32Items::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u32) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("MyU32: value rejected")
                    }
                };
            }
        }
        impl MyU32Items {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> MyU32 {
                return MyU32(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: u32) -> MyU32 {
                return MyU32(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u32) -> Option<MyU32> {
                return Some(MyU32(value));
            }
        }
        impl MyU32 {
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
        impl typekin::proof::IntKin for MyU32 {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_extremes(Self(u32::MIN), Self(u32::MAX))
                    .with_domain_dsl("_");
        }
        impl AsRef<u32> for MyU32 {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU32 {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<MyU32> for usize {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<MyU32> for isize {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32> for u32 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32> for u64 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32> for u128 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32> for i64 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32> for i128 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32> for f64 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<MyU32> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<MyU32> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<MyU32> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<MyU32> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<MyU32> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<MyU32> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<MyU32> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<MyU32> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyU32").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU32 {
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
        impl<T: MathRhs<Self>> core::ops::Add<T> for MyU32 {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for MyU32 {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for MyU32 {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for MyU32 {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for MyU32 {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for MyU32 {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for MyU32 {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for MyU32 {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for MyU32 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for MyU32 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerExp for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for MyU32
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
                    <u32 as typekin::facet::Seal<MyU32, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for MyU32
        where
            u32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for MyU32 {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str = "MyU32: value rejected";
            const FAILURE_RESULT: &'static str =
                "MyU32: operation result rejected";
            const FAILURE_MAP: &'static str = "MyU32: map result rejected";
            const FAILURE_OVERFLOW: &'static str = "MyU32: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyU32: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyU32: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(MyU32Items::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for MyU32 {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return MyU32Items::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for MyU32 {
            type Operations = typekin::facet::DefaultUnsignedCore;
        }
        impl typekin::facet::Aspects for MyU32 {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for MyU32 {
            type Operations = typekin::facet::DefaultIntegerOps;
        }
    };
}
#[allow(unused_imports)]
pub use __my_u32::MyU32;

#[derive(Clone, Copy)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

const LHS: MyU32 = MyU32::make(0b1101);
const ROTATED: MyU32 = LHS.rotate_left(1);
const SHIFTED: MyU32 = LHS.funnel_shl(MyU32::make(1 << 31), 1);

fn main() {
    assert_eq!(ROTATED.raw(), 0b11010);
    // The freed bit comes from the top of the second value.
    assert_eq!(SHIFTED.raw(), 0b11011);
    let rhs = MyU32::of(0b0110u32);

    assert_eq!(LHS.checked_add(rhs).map(MyU32::raw), Some(19));
    println!("{}", (LHS + rhs).raw());
}
