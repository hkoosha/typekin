// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Generic parameters only tell types apart: they take no space, and every
//! method and operator works for each of them. `Offset<Sent>` and
//! `Offset<Received>` hold the same number, but can't be mixed up.

struct Sent;
struct Received;

#[doc(hidden)]
mod __chunk_len {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = " How many bytes a chunk has."]
    #[doc = "\n\ndomain = `1..=1400`, storage = `NonZeroU16`"]
    pub(super) struct ChunkLen(core::num::NonZeroU16);

    #[doc(hidden)]
    pub struct ChunkLenItems;

    #[doc = " A compile-time checked [`ChunkLen`] literal."]
    #[allow(unused_macros)]
    macro_rules! chunk_len {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let __value = match ChunkLen::try_make($value) {
                        ::core::result::Result::Ok(__value @ _) => {
                            const _: () = ::core::assert!(
                                <ChunkLen as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 6651217871050711858u64
                            );
                            __value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "ChunkLen: literal not in 1..=1400: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    __value
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_5C4DDF69FFB52332: ChunkLen = {
                #[allow(clippy::redundant_pattern)]
                let __value = match ChunkLen::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
                        const _: () = ::core::assert!(
                            <ChunkLen as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 6651217871050711858u64
                        );
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "ChunkLen: literal not in 1..=1400: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                __value
            };
            __TYPEKIN_LIT_5C4DDF69FFB52332
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use chunk_len;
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
        typekin::facet::assert_layout::<ChunkLen, u16>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for ChunkLen {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for ChunkLen {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<ChunkLen> for ChunkLen {}
        impl typekin::facet::MathSlots<ChunkLen, Token> for ChunkLen {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<ChunkLen> for u16 {}
        impl<T> typekin::facet::MathSlots<T, Token> for ChunkLen
        where
            T: typekin::facet::Math<ChunkLen, Token>,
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
        impl BitRhs<ChunkLen> for ChunkLen {}
        impl typekin::facet::BitSlots<ChunkLen, Token> for ChunkLen {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<ChunkLen> for u16 {}
        impl<T> typekin::facet::BitSlots<T, Token> for ChunkLen
        where
            T: typekin::facet::Bit<ChunkLen, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl ChunkLen {
            pub const BITS: u32 = u16::BITS;
        }
        impl ChunkLen {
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
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return ChunkLenItems::proven(Self::raw(self).isqrt());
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
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => ChunkLenItems::make(value),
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
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => ChunkLenItems::make(value),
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
                return ChunkLenItems::result_or_panic(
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
                    Some(value) => ChunkLenItems::make(value),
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
                return ChunkLenItems::result_or_panic(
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
                    Some(value) => ChunkLenItems::make(value),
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
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u16::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => ChunkLenItems::make(value),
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
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u16::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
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
                return ChunkLenItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return ChunkLenItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return ChunkLenItems::result_or_panic(u16::from_be(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return ChunkLenItems::result_or_panic(u16::from_le(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return ChunkLenItems::result_or_panic(u16::from_ne_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return ChunkLenItems::result_or_panic(u16::from_be_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return ChunkLenItems::result_or_panic(u16::from_le_bytes(
                    bytes,
                ));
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
                return ChunkLenItems::result_or_panic(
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
                return ChunkLenItems::result_or_panic(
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
                    Some(value) => ChunkLenItems::make(value),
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
                    Some(value) => ChunkLenItems::make(value),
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
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return ChunkLenItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => ChunkLenItems::make_proven(value),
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
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).pow(exp),
                );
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
                return ChunkLenItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => ChunkLenItems::make(value),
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
                return ChunkLenItems::result_or_panic(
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
                    Some(value) => ChunkLenItems::make(value),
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
                return ChunkLenItems::result_or_panic(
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
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
        }
        impl ChunkLen {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> ChunkLen
            where
                T: typekin::facet::Make<ChunkLen, Token>,
            {
                return <T as typekin::facet::Make<ChunkLen, Token>>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<ChunkLen, u16>
            where
                T: typekin::facet::TryMake<ChunkLen, Token, Rejection = u16>,
            {
                return<T as typekin::facet::TryMake<ChunkLen, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 1400);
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
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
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
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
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
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as u16 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u16 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u16) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 1400 {
                    1400
                }
                else {
                    raw
                };
                debug_assert!(
                    self::ChunkLenItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ChunkLen: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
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
                let raw = rounded as u16;
                let raw = if raw < 1 {
                    1
                }
                else if raw > 1400 {
                    1400
                }
                else {
                    raw
                };
                debug_assert!(
                    self::ChunkLenItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ChunkLen: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1400) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("ChunkLen: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
        }
        impl ChunkLenItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return (value >= 1) & (value <= 1400);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u16) -> ChunkLen {
                return if (it >= 1) & (it <= 1400) {
                    ChunkLen({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("ChunkLen: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("ChunkLen: value not in 1..=1400")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u16) -> ChunkLen {
                debug_assert!(
                    self::ChunkLenItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return ChunkLen({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ChunkLen: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u16) -> ChunkLen {
                return if (value >= 1) & (value <= 1400) {
                    ChunkLen({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("ChunkLen: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("ChunkLen: operation result not in 1..=1400")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u16) -> Option<ChunkLen> {
                return if (value >= 1) & (value <= 1400) {
                    Some(ChunkLen({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("ChunkLen: zero cannot be stored")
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
            pub(self) const fn make_proven(value: u16) -> Option<ChunkLen> {
                return Some(ChunkLenItems::proven(value));
            }
        }
        impl ChunkLen {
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
        impl typekin::proof::IntKin for ChunkLen {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u16::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 1400),
                    ]))
                    .with_extremes(
                        Self({
                            let value = 1;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("ChunkLen: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU16::new_unchecked(value)
                            }
                        }),
                        Self({
                            let value = 1400;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("ChunkLen: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU16::new_unchecked(value)
                            }
                        }),
                    )
                    .with_domain_dsl("1..=1400")
                    .with_declaration(6651217871050711858u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u16> for ChunkLen {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return <&u16 as From<&core::num::NonZeroU16>>::from(&self.0);
            }
        }
        impl core::str::FromStr for ChunkLen {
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
                return if (value >= 1) & (value <= 1400) {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("ChunkLen: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<ChunkLen> for usize {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for isize {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for u16 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for u32 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for u64 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for u128 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for i16 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for i32 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for i64 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for i128 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for f32 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ChunkLen> for f64 {
            #[inline(always)]
            fn from(value: ChunkLen) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<ChunkLen> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ChunkLen) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<ChunkLen> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ChunkLen) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for ChunkLen {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("ChunkLen")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 1400);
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
        impl core::hash::Hash for ChunkLen {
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
                        let held = (1 <= raw) & (raw <= 1400);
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
        impl typekin::facet::AddRhs<ChunkLen, Token> for ChunkLen {
            type Output = ChunkLen;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: ChunkLen,
            ) -> Self::Output {
                let lhs = ChunkLen::raw(self);
                let rhs = ChunkLen::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = ChunkLenItems::or_panic(value);
                return value;
            }
            type Value = ChunkLen;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: ChunkLen,
            ) -> Option<Self::Value> {
                let lhs = ChunkLen::raw(self);
                let rhs = ChunkLen::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => ChunkLenItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for ChunkLen {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for ChunkLen {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for ChunkLen {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for ChunkLen {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for ChunkLen {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for ChunkLen {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for ChunkLen {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for ChunkLen {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for ChunkLen {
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
        impl core::ops::ShlAssign<u32> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for ChunkLen {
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
        impl core::ops::ShrAssign<u32> for ChunkLen {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for ChunkLen {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for ChunkLen {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for ChunkLen {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for ChunkLen {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for ChunkLen {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for ChunkLen
        where
            u16: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u16 as typekin::facet::Seal<ChunkLen, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for ChunkLen
        where
            u16: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for ChunkLen {
            type Raw = u16;
            type Error = u16;
            type Conversions = typekin::facet::Targets<
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
            >;
            const FAILURE_VALUE: &'static str =
                "ChunkLen: value not in 1..=1400";
            const FAILURE_RESULT: &'static str =
                "ChunkLen: operation result not in 1..=1400";
            const FAILURE_MAP: &'static str =
                "ChunkLen: map result not in 1..=1400";
            const FAILURE_OVERFLOW: &'static str =
                "ChunkLen: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "ChunkLen: division by zero";
            const FAILURE_SYNTAX: &'static str = "ChunkLen: text not a u16";
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1400) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("ChunkLen: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 1400);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::TryIntoPrim for ChunkLen {
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
        }
        impl typekin::facet::CoreBits for ChunkLen {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return ChunkLenItems::proven(Self::raw(self).isqrt());
            }
        }
        impl typekin::facet::CoreMath for ChunkLen {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return ChunkLenItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => ChunkLenItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for ChunkLen {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for ChunkLen {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for ChunkLen {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
use __chunk_len::ChunkLen;
#[allow(unused_imports)]
use __chunk_len::chunk_len;

#[doc(hidden)]
mod __offset {
    #[repr(transparent)]
    #[doc = " How many bytes went in one direction."]
    #[doc = "\n\ndomain = `..=1000000`, storage = `u32`"]
    pub(super) struct Offset<Direction>(
        u32,
        core::marker::PhantomData<(
            fn(
                core::marker::PhantomData<Direction>,
            ) -> core::marker::PhantomData<Direction>,
            core::marker::PhantomData<Direction>,
        )>,
    );

    #[doc(hidden)]
    pub struct OffsetItems<Direction>(
        core::marker::PhantomData<
            fn() -> (core::marker::PhantomData<Direction>,),
        >,
    );

    #[doc = " A compile-time checked [`Offset`] literal."]
    #[allow(unused_macros)]
    macro_rules! offset {
        (const [$($args: tt)*]: $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let __value = match Offset:: < $($args)* > ::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const fn __declaration<__T: ::typekin::proof::IntKin+ ::core::marker::Copy>(_: &__T)-> ::core::primitive::u64 {
                                return<__T as ::typekin::proof::IntKin> ::DOMAIN.declaration();
                            }::core::assert!(__declaration(&__value)==14808567293574836463u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Offset: literal not in ..=1_000_000: ", ::core::stringify!($value)),),
                    };
                    __value
                }
            }
        };
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let __value = match Offset::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const fn __declaration<__T: ::typekin::proof::IntKin+ ::core::marker::Copy>(_: &__T)-> ::core::primitive::u64 {
                                return<__T as ::typekin::proof::IntKin> ::DOMAIN.declaration();
                            }::core::assert!(__declaration(&__value)==14808567293574836463u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Offset: literal not in ..=1_000_000: ", ::core::stringify!($value)),),
                    };
                    __value
                }
            }
        };
        ([$($args: tt)*]: $value: expr) => {
            {
                const __TYPEKIN_LIT_CD82997E8DFEF0EF: Offset< $($args)* >  = {
                    #[allow(clippy::redundant_pattern)]let __value = match Offset:: < $($args)* > ::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const fn __declaration<__T: ::typekin::proof::IntKin+ ::core::marker::Copy>(_: &__T)-> ::core::primitive::u64 {
                                return<__T as ::typekin::proof::IntKin> ::DOMAIN.declaration();
                            }::core::assert!(__declaration(&__value)==14808567293574836463u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Offset: literal not in ..=1_000_000: ", ::core::stringify!($value)),),
                    };
                    __value
                };
                __TYPEKIN_LIT_CD82997E8DFEF0EF
            }
        };
        ($value: expr) => {
            ::core::compile_error!("`offset!` needs generic arguments: `offset!([Args]: value)`, or `offset!(const value)` to infer them")
        };
    }
    #[allow(unused_imports)]
    pub(crate) use offset;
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
    impl<Direction> Copy for Offset<Direction> {}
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
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl<Direction> Clone for Offset<Direction> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                Self(self.0, core::marker::PhantomData)
            };
        }
    }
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
        impl<Direction> OffsetItems<Direction> {
            const LAYOUT_ASSERT: () = {
                typekin::facet::assert_layout::<Offset<Direction>, u32>();
            };
        }
        const _: () = {
            let source = &<super::ChunkLen as typekin::proof::IntKin>::DOMAIN;
            let target =
                typekin::proof::internal::int_within::RawInt::of_unsigned(
                    u32::BITS,
                );
            if let Some(table) = typekin::proof::internal::int_within::table(
                source,
                target,
                Some("ChunkLen not within Offset: value outside u32: "),
            ) {
                let mut values = table;
                while let Some(raw) = values.next_value() {
                    let value = raw as u32;
                    typekin::proof::internal::int_within::table_check(
                        raw,
                        value <= 1_000_000,
                        "ChunkLen not within Offset: value not in ..=1_000_000: ",
                    );
                }
            }
            else {
                typekin::proof::internal::int_within::int_from_int(
                    source,
                    target,
                    Ok(&[typekin::proof::IntPiece::new(0, 1000000)]),
                    (
                        "ChunkLen not within Offset: value outside u32: ",
                        "ChunkLen not within Offset: value not in ..=1_000_000: ",
                        "cannot prove ChunkLen within Offset: ",
                        "cannot prove ChunkLen within Offset: steps above the subdomain proof budget of 65536: ",
                    ),
                );
            }
        };
        pub struct Token;

        impl<Direction> typekin::facet::Seal<Offset<Direction>, Token>
            for super::ChunkLen
        {
            #[inline(always)]
            #[track_caller]
            fn conversion(self) -> u32 {
                let wide = <super::ChunkLen>::raw(self);
                let raw = wide as u32;
                if const {
                    !<super::ChunkLen as typekin::proof::IntKin>::DOMAIN
                        .is_vouched()
                } {
                    let fits = if const {
                        <super::ChunkLen as typekin::proof::IntKin>::DOMAIN
                            .signed()
                    } && (wide as i128) < 0
                    {
                        false
                    }
                    else {
                        wide as u128 <= u32::MAX as u128
                    };
                    if !fits {
                        core::panic!(
                            "Offset: value outside the published domain of ChunkLen"
                        )
                    }
                    if !OffsetItems::<Direction>::is_valid(raw) {
                        core::panic!("Offset: value not in ..=1_000_000")
                    }
                }
                return raw;
            }
        }
        impl<Direction> typekin::facet::Bit<Offset<Direction>, Token>
            for super::ChunkLen
        {
        }
        impl<Direction> typekin::facet::TryMake<Offset<Direction>, Token>
            for super::ChunkLen
        {
            type Rejection = u32;
            #[doc = " Cannot fail validation: every value of the source lies in the target's domain."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Offset<Direction>, u32> {
                let raw = <Self as typekin::facet::Seal<
                    Offset<Direction>,
                    Token,
                >>::conversion(self);
                return Ok(OffsetItems::<Direction>::within(raw));
            }
        }
        impl<Direction> typekin::facet::Make<Offset<Direction>, Token>
            for super::ChunkLen
        {
            #[doc = " Cannot fail validation: every value of the source lies in the target's domain."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Offset<Direction> {
                let raw = <Self as typekin::facet::Seal<
                    Offset<Direction>,
                    Token,
                >>::conversion(self);
                return OffsetItems::<Direction>::within(raw);
            }
        }
        impl<Direction> typekin::facet::Math<Offset<Direction>, Token>
            for super::ChunkLen
        {
        }
        impl<Direction> typekin::facet::Grant<(Token, Self)> for Offset<Direction> {
            type Rights = typekin::facet::Rights<true, true, true, false, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
        {
        }
        impl<Direction> MathRhs<Offset<Direction>> for super::ChunkLen {}
        impl<Direction> MathRhs<Offset<Direction>> for Offset<Direction> {}
        impl<Direction, T> typekin::facet::MathSlots<T, Token> for Offset<Direction>
        where
            T: typekin::facet::Math<Offset<Direction>, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::Disabled;
            type Div = typekin::facet::Disabled;
            type Rem = typekin::facet::Disabled;
        }
        impl<Direction> Offset<Direction> {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Offset<Direction>
            where
                T: typekin::facet::Make<Offset<Direction>, Token>,
            {
                return<T as typekin::facet::Make<Offset<Direction> , Token> > ::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Offset<Direction>, u32>
            where
                T: typekin::facet::TryMake<
                        Offset<Direction>,
                        Token,
                        Rejection = u32,
                    >,
            {
                return <T as typekin::facet::TryMake<
                    Offset<Direction>,
                    Token,
                >>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 1000000);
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
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "16")]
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
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn make_clamped(raw: u32) -> Self {
                let raw = if raw > 1000000 { 1000000 } else { raw };
                debug_assert!(
                    self::OffsetItems::<Direction>::is_valid(raw),
                    "typekin clamp violated",
                );
                return {
                    let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                    Self(raw, core::marker::PhantomData)
                };
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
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
                let raw = if raw > 1000000 { 1000000 } else { raw };
                debug_assert!(
                    self::OffsetItems::<Direction>::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some({
                    let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                    Self(raw, core::marker::PhantomData)
                });
            }
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return if it <= 1_000_000 {
                    Ok({
                        let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                        Self(it, core::marker::PhantomData)
                    })
                }
                else {
                    Err(it)
                };
            }
        }
        impl<Direction> OffsetItems<Direction> {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value <= 1_000_000;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u32) -> Offset<Direction> {
                return if it <= 1_000_000 {
                    {
                        let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                        Offset::<Direction>(it, core::marker::PhantomData)
                    }
                }
                else {
                    core::panic!("Offset: value not in ..=1_000_000")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) const fn proven(raw: u32) -> Offset<Direction> {
                debug_assert!(
                    self::OffsetItems::<Direction>::is_valid(raw),
                    "typekin closure proof violated",
                );
                return {
                    let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                    Offset::<Direction>(raw, core::marker::PhantomData)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) fn within(raw: u32) -> Offset<Direction> {
                debug_assert!(
                    self::OffsetItems::<Direction>::is_valid(raw),
                    "typekin within proof violated",
                );
                return {
                    let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                    Offset::<Direction>(raw, core::marker::PhantomData)
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make_proven(
                value: u32
            ) -> Option<Offset<Direction>> {
                return Some(OffsetItems::<Direction>::proven(value));
            }
        }
        impl<Direction> typekin::proof::IntKin for Offset<Direction> {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 1000000),
                    ]))
                    .with_extremes(
                        {
                            let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                            Self(u32::MIN, core::marker::PhantomData)
                        },
                        {
                            let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                            Self(1000000, core::marker::PhantomData)
                        },
                    )
                    .with_domain_dsl("..=1_000_000")
                    .with_declaration(14808567293574836463u64);
                unsafe { domain.vouched() }
            };
        }
        impl<Direction> AsRef<u32> for Offset<Direction> {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl<Direction> core::str::FromStr for Offset<Direction> {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value <= 1_000_000 {
                    Ok({
                        let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                        Self(value, core::marker::PhantomData)
                    })
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<Direction> From<Offset<Direction>> for usize {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<Direction> From<Offset<Direction>> for isize {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for u32 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for u64 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for u128 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for i32 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for i64 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for i128 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for f32 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Offset<Direction>> for f64 {
            #[inline(always)]
            fn from(value: Offset<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<Direction> TryFrom<Offset<Direction>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Offset<Direction>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<Direction> TryFrom<Offset<Direction>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Offset<Direction>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl<Direction> TryFrom<Offset<Direction>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Offset<Direction>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl<Direction> TryFrom<Offset<Direction>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Offset<Direction>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl<Direction> TryFrom<Offset<Direction>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Offset<Direction>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl<Direction> TryFrom<Offset<Direction>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Offset<Direction>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl<Direction> core::fmt::Debug for Offset<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Offset")
                    .field(&{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 1000000);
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
        impl<Direction> core::hash::Hash for Offset<Direction> {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 1000000);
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
        impl<Direction> Eq for Offset<Direction> {}
        impl<Direction> Ord for Offset<Direction> {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return Ord::cmp(&Self::raw(*self), &Self::raw(*that));
            }
        }
        impl<Direction, T: MathRhs<Self>> core::ops::Add<T> for Offset<Direction> {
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
        impl<Direction, T: MathRhs<Self>> core::ops::AddAssign<T>
            for Offset<Direction>
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<Direction> typekin::facet::SubRhs<super::ChunkLen, Token>
            for Offset<Direction>
        {
            type Output = Offset<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: super::ChunkLen,
            ) -> Self::Output {
                let lhs = <Offset<Direction>>::raw(self);
                let rhs = <super::ChunkLen as typekin::facet::Seal<
                    Offset<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = match lhs.checked_sub(rhs) {
                    Some(value) => value,
                    None => {
                        core::panic!("Offset: arithmetic overflow")
                    }
                };
                let value = OffsetItems::<Direction>::proven(value);
                return value;
            }
            type Value = Offset<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_sub(
                self,
                rhs: super::ChunkLen,
            ) -> Option<Self::Value> {
                let lhs = <Offset<Direction>>::raw(self);
                let rhs = <super::ChunkLen as typekin::facet::Seal<
                    Offset<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => OffsetItems::<Direction>::make_proven(value),
                    None => None,
                };
            }
        }
        impl<Direction> typekin::facet::SubRhs<Offset<Direction>, Token>
            for Offset<Direction>
        {
            type Output = Offset<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Offset<Direction>,
            ) -> Self::Output {
                let lhs = <Offset<Direction>>::raw(self);
                let rhs = <Offset<Direction> as typekin::facet::Seal<
                    Offset<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = match lhs.checked_sub(rhs) {
                    Some(value) => value,
                    None => {
                        core::panic!("Offset: arithmetic overflow")
                    }
                };
                let value = OffsetItems::<Direction>::proven(value);
                return value;
            }
            type Value = Offset<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_sub(
                self,
                rhs: Offset<Direction>,
            ) -> Option<Self::Value> {
                let lhs = <Offset<Direction>>::raw(self);
                let rhs = <Offset<Direction> as typekin::facet::Seal<
                    Offset<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => OffsetItems::<Direction>::make_proven(value),
                    None => None,
                };
            }
        }
        impl<Direction, T: MathRhs<Self>> core::ops::Sub<T> for Offset<Direction> {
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
        impl<Direction, T: MathRhs<Self>> core::ops::SubAssign<T>
            for Offset<Direction>
        {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<Direction> core::fmt::Binary for Offset<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl<Direction> core::fmt::Octal for Offset<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl<Direction> core::fmt::LowerHex for Offset<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl<Direction> core::fmt::UpperHex for Offset<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<Direction> PartialEq<Offset<Direction>> for Offset<Direction>
        where
            Offset<Direction>:
                typekin::facet::Seal<Offset<Direction>, Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Offset<Direction>,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <Offset<Direction> as typekin::facet::Seal<
                    Offset<Direction>,
                    Token,
                >>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl<Direction> PartialOrd<Offset<Direction>> for Offset<Direction>
        where
            Offset<Direction>:
                typekin::facet::Seal<Offset<Direction>, Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Offset<Direction>,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl<Direction> typekin::facet::Typekin for Offset<Direction> {
            type Raw = u32;
            type Error = u32;
            #[cfg(target_pointer_width = "16")]
            type Conversions = typekin::facet::Targets<
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
            >;
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            type Conversions = typekin::facet::Targets<
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
            >;
            const FAILURE_VALUE: &'static str =
                "Offset: value not in ..=1_000_000";
            const FAILURE_RESULT: &'static str =
                "Offset: operation result not in ..=1_000_000";
            const FAILURE_MAP: &'static str =
                "Offset: map result not in ..=1_000_000";
            const FAILURE_OVERFLOW: &'static str =
                "Offset: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Offset: division by zero";
            const FAILURE_SYNTAX: &'static str = "Offset: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return if it <= 1_000_000 {
                    Ok({
                        let () = OffsetItems::<Direction>::LAYOUT_ASSERT;
                        Self(it, core::marker::PhantomData)
                    })
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 1000000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl<Direction> typekin::facet::TryIntoPrim for Offset<Direction> {
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
        }
        impl<Direction> typekin::facet::TypekinCore for Offset<Direction> {
            type Operations = typekin::facet::MapOps;
        }
        impl<Direction> typekin::facet::Aspects for Offset<Direction> {
            type Arith = typekin::facet::Sequential;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl<Direction> typekin::facet::TypekinMath<Token> for Offset<Direction> {
            type Operations = typekin::facet::MathOps<
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
    };
}
#[allow(unused_imports)]
use __offset::Offset;
#[allow(unused_imports)]
use __offset::offset;

#[doc(hidden)]
mod __confirmed {
    #[repr(transparent)]
    #[doc = " The other side has received everything up to here. Only an `Offset` of the"]
    #[doc = " same direction is a friend."]
    #[doc = "\n\ndomain = `..=2000000`, storage = `u64`"]
    pub(super) struct Confirmed<Direction>(
        u64,
        core::marker::PhantomData<(
            fn(
                core::marker::PhantomData<Direction>,
            ) -> core::marker::PhantomData<Direction>,
            core::marker::PhantomData<Direction>,
        )>,
    );

    #[doc(hidden)]
    pub struct ConfirmedItems<Direction>(
        core::marker::PhantomData<
            fn() -> (core::marker::PhantomData<Direction>,),
        >,
    );

    #[doc = " A compile-time checked [`Confirmed`] literal."]
    #[allow(unused_macros)]
    macro_rules! confirmed {
        (const [$($args: tt)*]: $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let __value = match Confirmed:: < $($args)* > ::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const fn __declaration<__T: ::typekin::proof::IntKin+ ::core::marker::Copy>(_: &__T)-> ::core::primitive::u64 {
                                return<__T as ::typekin::proof::IntKin> ::DOMAIN.declaration();
                            }::core::assert!(__declaration(&__value)==738353261019918955u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Confirmed: literal not in ..=2_000_000: ", ::core::stringify!($value)),),
                    };
                    __value
                }
            }
        };
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let __value = match Confirmed::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const fn __declaration<__T: ::typekin::proof::IntKin+ ::core::marker::Copy>(_: &__T)-> ::core::primitive::u64 {
                                return<__T as ::typekin::proof::IntKin> ::DOMAIN.declaration();
                            }::core::assert!(__declaration(&__value)==738353261019918955u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Confirmed: literal not in ..=2_000_000: ", ::core::stringify!($value)),),
                    };
                    __value
                }
            }
        };
        ([$($args: tt)*]: $value: expr) => {
            {
                const __TYPEKIN_LIT_0A3F286101D7F26B: Confirmed< $($args)* >  = {
                    #[allow(clippy::redundant_pattern)]let __value = match Confirmed:: < $($args)* > ::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const fn __declaration<__T: ::typekin::proof::IntKin+ ::core::marker::Copy>(_: &__T)-> ::core::primitive::u64 {
                                return<__T as ::typekin::proof::IntKin> ::DOMAIN.declaration();
                            }::core::assert!(__declaration(&__value)==738353261019918955u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Confirmed: literal not in ..=2_000_000: ", ::core::stringify!($value)),),
                    };
                    __value
                };
                __TYPEKIN_LIT_0A3F286101D7F26B
            }
        };
        ($value: expr) => {
            ::core::compile_error!("`confirmed!` needs generic arguments: `confirmed!([Args]: value)`, or `confirmed!(const value)` to infer them")
        };
    }
    #[allow(unused_imports)]
    pub(crate) use confirmed;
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
    impl<Direction> Copy for Confirmed<Direction> {}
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
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl<Direction> Clone for Confirmed<Direction> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                Self(self.0, core::marker::PhantomData)
            };
        }
    }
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
        impl<Direction> ConfirmedItems<Direction> {
            const LAYOUT_ASSERT: () = {
                typekin::facet::assert_layout::<Confirmed<Direction>, u64>();
            };
        }
        pub struct Token;

        impl<Direction> typekin::facet::Seal<Confirmed<Direction>, Token>
            for super::Offset<Direction>
        {
            #[inline(always)]
            #[track_caller]
            fn conversion(self) -> u64 {
                let () = ConfirmedItems::<Direction>::WITHIN_PROOF_0;
                let wide = <super::Offset<Direction>>::raw(self);
                let raw = wide as u64;
                if const {
                    ! <super::Offset<Direction>as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                } {
                    let fits = if const {
                        <super::Offset<Direction>as typekin::proof::IntKin> ::DOMAIN.signed()
                    } && (wide as i128) < 0
                    {
                        false
                    }
                    else {
                        wide as u128 <= u64::MAX as u128
                    };
                    if !fits {
                        core::panic!(
                            "Confirmed: value outside the published domain of Offset<Direction>"
                        )
                    }
                    if !ConfirmedItems::<Direction>::is_valid(raw) {
                        core::panic!("Confirmed: value not in ..=2_000_000")
                    }
                }
                return raw;
            }
        }
        impl<Direction> typekin::facet::TryMake<Confirmed<Direction>, Token>
            for super::Offset<Direction>
        {
            type Rejection = u64;
            #[doc = " Cannot fail validation: every value of the source lies in the target's domain."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Confirmed<Direction>, u64> {
                let raw = <Self as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(self);
                return Ok(ConfirmedItems::<Direction>::within(raw));
            }
        }
        impl<Direction> typekin::facet::Make<Confirmed<Direction>, Token>
            for super::Offset<Direction>
        {
            #[doc = " Cannot fail validation: every value of the source lies in the target's domain."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Confirmed<Direction> {
                let raw = <Self as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(self);
                return ConfirmedItems::<Direction>::within(raw);
            }
        }
        impl<Direction> typekin::facet::Grant<(Token, Self)> for Confirmed<Direction> {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        impl<Direction> typekin::facet::Grant<(Token, u64)> for Confirmed<Direction> {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl<Direction> MathRhs<Confirmed<Direction>> for Confirmed<Direction> {}
        impl<Direction> MathRhs<Confirmed<Direction>> for u64 {}
        impl<Direction, T> typekin::facet::MathSlots<T, Token> for Confirmed<Direction>
        where
            T: typekin::facet::Math<Confirmed<Direction>, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl<Direction> BitRhs<Confirmed<Direction>> for Confirmed<Direction> {}
        impl<Direction> BitRhs<Confirmed<Direction>> for u64 {}
        impl<Direction, T> typekin::facet::BitSlots<T, Token> for Confirmed<Direction>
        where
            T: typekin::facet::Bit<Confirmed<Direction>, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl<Direction> Confirmed<Direction> {
            pub const BITS: u32 = u64::BITS;
        }
        impl<Direction> Confirmed<Direction> {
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
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return ConfirmedItems::<Direction>::proven(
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
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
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
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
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
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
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
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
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
                return match if n >= u64::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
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
                return ConfirmedItems::<Direction>::result_or_panic(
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
                return match if n >= u64::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u64>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u64>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u64>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).to_be(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).to_le(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    u64::from_be(Self::raw(value)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    u64::from_le(Self::raw(value)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u64>()]) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    u64::from_ne_bytes(bytes),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u64>()]) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    u64::from_be_bytes(bytes),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u64>()]) -> Self {
                return ConfirmedItems::<Direction>::result_or_panic(
                    u64::from_le_bytes(bytes),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u64 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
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
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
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
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i64 {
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
                return ConfirmedItems::<Direction>::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => ConfirmedItems::<Direction>::make(value),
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
                return ConfirmedItems::<Direction>::result_or_panic(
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
                    Some(value) => ConfirmedItems::<Direction>::make(value),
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
                return ConfirmedItems::<Direction>::result_or_panic(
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
                    Some(value) => ConfirmedItems::<Direction>::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction> Confirmed<Direction> {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Confirmed<Direction>
            where
                T: typekin::facet::Make<Confirmed<Direction>, Token>,
            {
                return <T as typekin::facet::Make<
                    Confirmed<Direction>,
                    Token,
                >>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Confirmed<Direction>, u64>
            where
                T: typekin::facet::TryMake<
                        Confirmed<Direction>,
                        Token,
                        Rejection = u64,
                    >,
            {
                return <T as typekin::facet::TryMake<
                    Confirmed<Direction>,
                    Token,
                >>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u64 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 2000000);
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
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as u64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as u64 == r && t >= 0 {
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
                return if t as u64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as u64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u64 == r && t >= 0 {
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
                return if t as u64 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn make_clamped(raw: u64) -> Self {
                let raw = if raw > 2000000 { 2000000 } else { raw };
                debug_assert!(
                    self::ConfirmedItems::<Direction>::is_valid(raw),
                    "typekin clamp violated",
                );
                return {
                    let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                    Self(raw, core::marker::PhantomData)
                };
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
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
                let raw = rounded as u64;
                let raw = if raw > 2000000 { 2000000 } else { raw };
                debug_assert!(
                    self::ConfirmedItems::<Direction>::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some({
                    let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                    Self(raw, core::marker::PhantomData)
                });
            }
            #[inline(always)]
            pub const fn try_make(it: u64) -> Result<Self, u64> {
                return if it <= 2_000_000 {
                    Ok({
                        let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                        Self(it, core::marker::PhantomData)
                    })
                }
                else {
                    Err(it)
                };
            }
        }
        impl<Direction> ConfirmedItems<Direction> {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u64) -> bool {
                return value <= 2_000_000;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u64) -> Confirmed<Direction> {
                return if it <= 2_000_000 {
                    {
                        let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                        Confirmed::<Direction>(it, core::marker::PhantomData)
                    }
                }
                else {
                    core::panic!("Confirmed: value not in ..=2_000_000")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) const fn proven(raw: u64) -> Confirmed<Direction> {
                debug_assert!(
                    self::ConfirmedItems::<Direction>::is_valid(raw),
                    "typekin closure proof violated",
                );
                return {
                    let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                    Confirmed::<Direction>(raw, core::marker::PhantomData)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) fn within(raw: u64) -> Confirmed<Direction> {
                debug_assert!(
                    self::ConfirmedItems::<Direction>::is_valid(raw),
                    "typekin within proof violated",
                );
                return {
                    let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                    Confirmed::<Direction>(raw, core::marker::PhantomData)
                };
            }
            #[doc(hidden)]
            const WITHIN_PROOF_0: () = {
                let source =  & <super::Offset<Direction>as typekin::proof::IntKin> ::DOMAIN;
                let target =
                    typekin::proof::internal::int_within::RawInt::of_unsigned(
                        u64::BITS,
                    );
                if let Some(table) = typekin::proof::internal::int_within::table(
                    source,
                    target,
                    Some(
                        "Offset<Direction> not within Confirmed: value outside u64: ",
                    ),
                ) {
                    let mut values = table;
                    while let Some(raw) = values.next_value() {
                        let value = raw as u64;
                        typekin::proof::internal::int_within::table_check(
                            raw,
                            ConfirmedItems::<Direction>::is_valid(value),
                            "Offset<Direction> not within Confirmed: value not in ..=2_000_000: ",
                        );
                    }
                }
                else {
                    typekin::proof::internal::int_within::int_from_int(
                        source,
                        target,
                        Ok(&[typekin::proof::IntPiece::new(0, 2000000)]),
                        (
                            "Offset<Direction> not within Confirmed: value outside u64: ",
                            "Offset<Direction> not within Confirmed: value not in ..=2_000_000: ",
                            "cannot prove Offset<Direction> within Confirmed: ",
                            "cannot prove Offset<Direction> within Confirmed: steps above the subdomain proof budget of 65536: ",
                        ),
                    );
                }
            };
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(
                value: u64
            ) -> Confirmed<Direction> {
                return if value <= 2_000_000 {
                    {
                        let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                        Confirmed::<Direction>(value, core::marker::PhantomData)
                    }
                }
                else {
                    core::panic!(
                        "Confirmed: operation result not in ..=2_000_000"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(
                value: u64
            ) -> Option<Confirmed<Direction>> {
                return if value <= 2_000_000 {
                    Some({
                        let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                        Confirmed::<Direction>(value, core::marker::PhantomData)
                    })
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make_proven(
                value: u64
            ) -> Option<Confirmed<Direction>> {
                return Some(ConfirmedItems::<Direction>::proven(value));
            }
        }
        impl<Direction> Confirmed<Direction> {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte4(self) -> u8 {
                return (Self::raw(self) >> 8 * 4usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte5(self) -> u8 {
                return (Self::raw(self) >> 8 * 5usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte6(self) -> u8 {
                return (Self::raw(self) >> 8 * 6usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte7(self) -> u8 {
                return (Self::raw(self) >> 8 * 7usize & 0xFF as u64) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u64) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u64) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word2(self) -> u16 {
                return (Self::raw(self) >> 16 * 2usize & 0xFFFF as u64) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word3(self) -> u16 {
                return (Self::raw(self) >> 16 * 3usize & 0xFFFF as u64) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u64)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword1(self) -> u32 {
                return (Self::raw(self) >> 32 * 1usize & 0xFFFFFFFF as u64)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn qword0(self) -> u64 {
                return (Self::raw(self) >> 64 * 0usize
                    & 0xFFFFFFFFFFFFFFFF as u64) as u64;
            }
        }
        impl<Direction> typekin::proof::IntKin for Confirmed<Direction> {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u64::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 2000000),
                    ]))
                    .with_extremes(
                        {
                            let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                            Self(u64::MIN, core::marker::PhantomData)
                        },
                        {
                            let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                            Self(2000000, core::marker::PhantomData)
                        },
                    )
                    .with_domain_dsl("..=2_000_000")
                    .with_declaration(738353261019918955u64);
                unsafe { domain.vouched() }
            };
        }
        impl<Direction> AsRef<u64> for Confirmed<Direction> {
            #[inline(always)]
            fn as_ref(&self) -> &u64 {
                return &self.0;
            }
        }
        impl<Direction> core::str::FromStr for Confirmed<Direction> {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u64 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value <= 2_000_000 {
                    Ok({
                        let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                        Self(value, core::marker::PhantomData)
                    })
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<Direction> From<Confirmed<Direction>> for usize {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<Direction> From<Confirmed<Direction>> for isize {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for u32 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for u64 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for u128 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for i32 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for i64 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for i128 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for f32 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<Direction> From<Confirmed<Direction>> for f64 {
            #[inline(always)]
            fn from(value: Confirmed<Direction>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<Direction> TryFrom<Confirmed<Direction>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(
                value: Confirmed<Direction>
            ) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<Direction> TryFrom<Confirmed<Direction>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(
                value: Confirmed<Direction>
            ) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl<Direction> TryFrom<Confirmed<Direction>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(
                value: Confirmed<Direction>
            ) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl<Direction> TryFrom<Confirmed<Direction>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(
                value: Confirmed<Direction>
            ) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl<Direction> TryFrom<Confirmed<Direction>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(
                value: Confirmed<Direction>
            ) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl<Direction> TryFrom<Confirmed<Direction>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(
                value: Confirmed<Direction>
            ) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl<Direction> core::fmt::Debug for Confirmed<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Confirmed")
                    .field(&{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 2000000);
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
        impl<Direction> core::hash::Hash for Confirmed<Direction> {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 2000000);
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
        impl<Direction> Eq for Confirmed<Direction> {}
        impl<Direction> Ord for Confirmed<Direction> {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return Ord::cmp(&Self::raw(*self), &Self::raw(*that));
            }
        }
        impl<Direction, T: MathRhs<Self>> core::ops::Add<T> for Confirmed<Direction> {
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
        impl<Direction, T: MathRhs<Self>> core::ops::AddAssign<T>
            for Confirmed<Direction>
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<Direction> typekin::facet::SubRhs<Confirmed<Direction>, Token>
            for Confirmed<Direction>
        {
            type Output = Confirmed<Direction>;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Confirmed<Direction>,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs - rhs;
                let value = ConfirmedItems::<Direction>::or_panic(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_sub(
                self,
                rhs: Confirmed<Direction>,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction> typekin::facet::SubRhs<u64, Token> for Confirmed<Direction> {
            type Output = Confirmed<Direction>;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u64,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs - rhs;
                let value = ConfirmedItems::<Direction>::or_panic(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_sub(
                self,
                rhs: u64,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction, T: MathRhs<Self>> core::ops::Sub<T> for Confirmed<Direction> {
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
        impl<Direction, T: MathRhs<Self>> core::ops::SubAssign<T>
            for Confirmed<Direction>
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<Direction, T: MathRhs<Self>> core::ops::Mul<T> for Confirmed<Direction> {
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
        impl<Direction, T: MathRhs<Self>> core::ops::MulAssign<T>
            for Confirmed<Direction>
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<Direction> typekin::facet::DivRhs<Confirmed<Direction>, Token>
            for Confirmed<Direction>
        {
            type Output = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Confirmed<Direction>,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs / rhs;
                let value = ConfirmedItems::<Direction>::proven(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_div(
                self,
                rhs: Confirmed<Direction>,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction> typekin::facet::DivRhs<u64, Token> for Confirmed<Direction> {
            type Output = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u64,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs / rhs;
                let value = ConfirmedItems::<Direction>::proven(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_div(
                self,
                rhs: u64,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction, T: MathRhs<Self>> core::ops::Div<T> for Confirmed<Direction> {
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
        impl<Direction, T: MathRhs<Self>> core::ops::DivAssign<T>
            for Confirmed<Direction>
        {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<Direction> typekin::facet::RemRhs<Confirmed<Direction>, Token>
            for Confirmed<Direction>
        {
            type Output = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Confirmed<Direction>,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs % rhs;
                let value = ConfirmedItems::<Direction>::proven(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_rem(
                self,
                rhs: Confirmed<Direction>,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction> typekin::facet::RemRhs<u64, Token> for Confirmed<Direction> {
            type Output = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u64,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs % rhs;
                let value = ConfirmedItems::<Direction>::proven(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_rem(
                self,
                rhs: u64,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction, T: MathRhs<Self>> core::ops::Rem<T> for Confirmed<Direction> {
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
        impl<Direction, T: MathRhs<Self>> core::ops::RemAssign<T>
            for Confirmed<Direction>
        {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<Direction> typekin::facet::BitAndRhs<Confirmed<Direction>, Token>
            for Confirmed<Direction>
        {
            type Output = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn bitand(
                self,
                rhs: Confirmed<Direction>,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs & rhs;
                let value = ConfirmedItems::<Direction>::proven(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_bitand(
                self,
                rhs: Confirmed<Direction>,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction> typekin::facet::BitAndRhs<u64, Token> for Confirmed<Direction> {
            type Output = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn bitand(
                self,
                rhs: u64,
            ) -> Self::Output {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                let value = lhs & rhs;
                let value = ConfirmedItems::<Direction>::proven(value);
                return value;
            }
            type Value = Confirmed<Direction>;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_bitand(
                self,
                rhs: u64,
            ) -> Option<Self::Value> {
                let lhs = <Confirmed<Direction>>::raw(self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction, T: BitRhs<Self>> core::ops::BitAnd<T> for Confirmed<Direction> {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<Direction, T: BitRhs<Self>> core::ops::BitAndAssign<T>
            for Confirmed<Direction>
        {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<Direction, T: BitRhs<Self>> core::ops::BitOr<T> for Confirmed<Direction> {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<Direction, T: BitRhs<Self>> core::ops::BitOrAssign<T>
            for Confirmed<Direction>
        {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<Direction, T: BitRhs<Self>> core::ops::BitXor<T> for Confirmed<Direction> {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<Direction, T: BitRhs<Self>> core::ops::BitXorAssign<T>
            for Confirmed<Direction>
        {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<Direction> core::ops::Shl<u32> for Confirmed<Direction> {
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
        impl<Direction> core::ops::ShlAssign<u32> for Confirmed<Direction> {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl<Direction> core::ops::Shr<u32> for Confirmed<Direction> {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return ConfirmedItems::<Direction>::proven(value);
            }
        }
        impl<Direction> core::ops::ShrAssign<u32> for Confirmed<Direction> {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl<Direction> core::ops::Not for Confirmed<Direction> {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl<Direction> core::fmt::Binary for Confirmed<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl<Direction> core::fmt::Octal for Confirmed<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl<Direction> core::fmt::LowerHex for Confirmed<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl<Direction> core::fmt::UpperHex for Confirmed<Direction> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<Direction> PartialEq<Confirmed<Direction>> for Confirmed<Direction>
        where
            Confirmed<Direction>:
                typekin::facet::Seal<Confirmed<Direction>, Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Confirmed<Direction>,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <Confirmed<Direction> as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl<Direction> PartialEq<u64> for Confirmed<Direction>
        where
            u64: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u64 as typekin::facet::Seal<
                    Confirmed<Direction>,
                    Token,
                >>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl<Direction> PartialOrd<Confirmed<Direction>> for Confirmed<Direction>
        where
            Confirmed<Direction>:
                typekin::facet::Seal<Confirmed<Direction>, Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Confirmed<Direction>,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl<Direction> PartialOrd<u64> for Confirmed<Direction>
        where
            u64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u64,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl<Direction> typekin::facet::Typekin for Confirmed<Direction> {
            type Raw = u64;
            type Error = u64;
            #[cfg(target_pointer_width = "16")]
            type Conversions = typekin::facet::Targets<
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
            >;
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            type Conversions = typekin::facet::Targets<
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
            >;
            const FAILURE_VALUE: &'static str =
                "Confirmed: value not in ..=2_000_000";
            const FAILURE_RESULT: &'static str =
                "Confirmed: operation result not in ..=2_000_000";
            const FAILURE_MAP: &'static str =
                "Confirmed: map result not in ..=2_000_000";
            const FAILURE_OVERFLOW: &'static str =
                "Confirmed: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Confirmed: division by zero";
            const FAILURE_SYNTAX: &'static str = "Confirmed: text not a u64";
            #[inline(always)]
            fn try_construct(it: u64) -> Result<Self, u64> {
                return if it <= 2_000_000 {
                    Ok({
                        let () = ConfirmedItems::<Direction>::LAYOUT_ASSERT;
                        Self(it, core::marker::PhantomData)
                    })
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u64 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 2000000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl<Direction> typekin::facet::TryIntoPrim for Confirmed<Direction> {
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
        }
        impl<Direction> typekin::facet::CoreBits for Confirmed<Direction> {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).isqrt(),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction> typekin::facet::CoreMath for Confirmed<Direction> {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return ConfirmedItems::<Direction>::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => {
                        ConfirmedItems::<Direction>::make_proven(value)
                    }
                    None => None,
                };
            }
        }
        impl<Direction> typekin::facet::TypekinCore for Confirmed<Direction> {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl<Direction> typekin::facet::Aspects for Confirmed<Direction> {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl<Direction> typekin::facet::TypekinMath<Token> for Confirmed<Direction> {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
use __confirmed::Confirmed;
#[allow(unused_imports)]
use __confirmed::confirmed;

fn main() {
    let sent = Offset::<Sent>::try_make(3000).unwrap();
    let received = Offset::<Received>::try_make(3000).unwrap();
    let len = ChunkLen::try_make(1400).unwrap();

    // Rejected by the types: `sent + received` and `sent == received`.
    assert_eq!(sent.raw(), received.raw());
    assert_eq!((sent + len).raw(), 4400);
    assert_eq!((sent + sent - len).raw(), 4600);
    // Every `ChunkLen` is a valid `Offset`, so this needs no check.
    assert_eq!(Offset::<Received>::of(len).raw(), 1400);
    // Rejected by the types: `Confirmed::<Sent>::of(received)`.
    assert_eq!(Confirmed::<Sent>::of(sent).raw(), 3000);
    assert_eq!(size_of::<Offset<Sent>>(), size_of::<u32>());
}
