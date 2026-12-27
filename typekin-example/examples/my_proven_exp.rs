// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Closure proofs: operations that cannot leave the domain skip their check.
//! They are on by default for every integer. `prove = [...]` lists operations
//! that must be proven: expansion fails with a counterexample otherwise.

#[doc(hidden)]
mod percent {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `..=100`, storage = `#[repr(u8)]` enum"]
    pub struct Percent(PercentStorage);

    #[doc(hidden)]
    pub struct PercentItems;

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[repr(u8)]
    enum PercentStorage {
        V0 = 0,
        V1 = 1,
        V2 = 2,
        V3 = 3,
        V4 = 4,
        V5 = 5,
        V6 = 6,
        V7 = 7,
        V8 = 8,
        V9 = 9,
        V10 = 10,
        V11 = 11,
        V12 = 12,
        V13 = 13,
        V14 = 14,
        V15 = 15,
        V16 = 16,
        V17 = 17,
        V18 = 18,
        V19 = 19,
        V20 = 20,
        V21 = 21,
        V22 = 22,
        V23 = 23,
        V24 = 24,
        V25 = 25,
        V26 = 26,
        V27 = 27,
        V28 = 28,
        V29 = 29,
        V30 = 30,
        V31 = 31,
        V32 = 32,
        V33 = 33,
        V34 = 34,
        V35 = 35,
        V36 = 36,
        V37 = 37,
        V38 = 38,
        V39 = 39,
        V40 = 40,
        V41 = 41,
        V42 = 42,
        V43 = 43,
        V44 = 44,
        V45 = 45,
        V46 = 46,
        V47 = 47,
        V48 = 48,
        V49 = 49,
        V50 = 50,
        V51 = 51,
        V52 = 52,
        V53 = 53,
        V54 = 54,
        V55 = 55,
        V56 = 56,
        V57 = 57,
        V58 = 58,
        V59 = 59,
        V60 = 60,
        V61 = 61,
        V62 = 62,
        V63 = 63,
        V64 = 64,
        V65 = 65,
        V66 = 66,
        V67 = 67,
        V68 = 68,
        V69 = 69,
        V70 = 70,
        V71 = 71,
        V72 = 72,
        V73 = 73,
        V74 = 74,
        V75 = 75,
        V76 = 76,
        V77 = 77,
        V78 = 78,
        V79 = 79,
        V80 = 80,
        V81 = 81,
        V82 = 82,
        V83 = 83,
        V84 = 84,
        V85 = 85,
        V86 = 86,
        V87 = 87,
        V88 = 88,
        V89 = 89,
        V90 = 90,
        V91 = 91,
        V92 = 92,
        V93 = 93,
        V94 = 94,
        V95 = 95,
        V96 = 96,
        V97 = 97,
        V98 = 98,
        V99 = 99,
        V100 = 100,
    }
    impl PercentStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (0 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_percent_6fb2e49ce6302edf {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Percent::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Percent as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 8048746846592446175u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Percent: literal not in ..=100: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_6FB2E49CE6302EDF: Percent = {
                #[allow(clippy::redundant_pattern)]
                let value = match Percent::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Percent as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 8048746846592446175u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Percent: literal not in ..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_6FB2E49CE6302EDF
        }};
    }
    #[doc = " A compile-time checked [`Percent`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_percent_6fb2e49ce6302edf as percent;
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
        typekin::facet::assert_layout::<Percent, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Percent {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Percent {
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
        impl MathRhs<Percent> for Percent {}
        impl typekin::facet::MathSlots<Percent, Token> for Percent {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        impl MathRhs<Percent> for u8 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Percent
        where
            T: typekin::facet::Math<Percent, Token>,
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
        impl BitRhs<Percent> for Percent {}
        impl typekin::facet::BitSlots<Percent, Token> for Percent {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Percent> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Percent
        where
            T: typekin::facet::Bit<Percent, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Percent {
            pub const BITS: u32 = u8::BITS;
        }
        impl Percent {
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
                return PercentItems::proven(Self::raw(self).isqrt());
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return PercentItems::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => PercentItems::make_proven(value),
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
                return PercentItems::result_or_panic(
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
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return PercentItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return PercentItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return PercentItems::result_or_panic(u8::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return PercentItems::result_or_panic(u8::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PercentItems::result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PercentItems::result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PercentItems::result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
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
                return PercentItems::proven(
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
                return PercentItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => PercentItems::make_proven(value),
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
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
                return PercentItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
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
                return PercentItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Percent {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Percent
            where
                T: typekin::facet::Make<Percent, Token>,
            {
                return <T as typekin::facet::Make<Percent, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Percent, u8>
            where
                T: typekin::facet::TryMake<Percent, Token>,
            {
                return<T as typekin::facet::TryMake<Percent, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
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
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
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
            pub const fn into_i8(self) -> i8 {
                return Self::raw(self) as i8;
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
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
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
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw > 100 { 100 } else { raw };
                debug_assert!(
                    self::PercentItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match PercentStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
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
                let raw = rounded as u8;
                let raw = if raw > 100 { 100 } else { raw };
                debug_assert!(
                    self::PercentItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match PercentStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value) = PercentStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl PercentItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value <= 100;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Percent {
                if it <= 100 {
                    if let Some(value) = PercentStorage::store(it) {
                        return Percent(value);
                    }
                }
                core::panic!("Percent: value not in ..=100")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> Percent {
                debug_assert!(
                    self::PercentItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Percent(match PercentStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u8) -> Percent {
                if value <= 100 {
                    if let Some(value) = PercentStorage::store(value) {
                        return Percent(value);
                    }
                }
                core::panic!("Percent: operation result not in ..=100")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u8) -> Option<Percent> {
                if value <= 100 {
                    if let Some(value) = PercentStorage::store(value) {
                        return Some(Percent(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u8) -> Option<Percent> {
                return Some(PercentItems::proven(value));
            }
        }
        impl Percent {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for Percent {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 100),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = PercentItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self(match PercentStorage::store(u8::MIN) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Percent: value outside the stored range"
                                )
                            }
                        }),
                        Self(match PercentStorage::store(100) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Percent: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("..=100")
                    .with_declaration(8048746846592446175u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Percent {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value <= 100 {
                    if let Some(value) = PercentStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Percent> for usize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for isize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for f32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for f64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Percent")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Percent {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl typekin::facet::AddRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = PercentItems::or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs - rhs;
                let value = PercentItems::or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u8, Token> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs - rhs;
                let value = PercentItems::or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_sub(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs / rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u8, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs / rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Percent {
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
        impl typekin::facet::RemRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs % rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u8, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs % rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Percent {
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
        impl typekin::facet::BitAndRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs & rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u8, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs & rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs & rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Percent {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Percent {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Percent {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Percent {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Percent {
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
        impl core::ops::ShlAssign<u32> for Percent {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Percent {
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
                return PercentItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Percent {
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
        impl core::ops::Not for Percent {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Percent
        where
            u8: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Percent
        where
            u8: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for Percent {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Percent: value not in ..=100";
            const FAILURE_RESULT: &'static str =
                "Percent: operation result not in ..=100";
            const FAILURE_MAP: &'static str =
                "Percent: map result not in ..=100";
            const FAILURE_OVERFLOW: &'static str =
                "Percent: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Percent: division by zero";
            const FAILURE_SYNTAX: &'static str = "Percent: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value) = PercentStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0 as u8;
            }
        }
        impl typekin::facet::TryIntoPrim for Percent {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::CoreBits for Percent {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return PercentItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return PercentItems::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Percent {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return PercentItems::proven(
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
                return PercentItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Percent {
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
        impl typekin::facet::Aspects for Percent {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Percent {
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
pub use percent::Percent;
#[allow(unused_imports)]
pub use percent::percent;

#[doc(hidden)]
mod port {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..=1023 | 49152..`, storage = `NonZeroU16`"]
    pub struct Port(core::num::NonZeroU16);

    #[doc(hidden)]
    pub struct PortItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_port_3b9cf883dc2108c3 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let value = match Port::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<Port as ::typekin::proof::IntKin> ::DOMAIN.declaration()==4295581389822167235u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Port: literal not in 1..=1023 | 49_152..=65_535: ", ::core::stringify!($value)),),
                    };
                    value
                }
            }
        };
        ($value: expr) => {
            {
                const TYPEKIN_LIT_3B9CF883DC2108C3: Port = {
                    #[allow(clippy::redundant_pattern)]let value = match Port::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<Port as ::typekin::proof::IntKin> ::DOMAIN.declaration()==4295581389822167235u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Port: literal not in 1..=1023 | 49_152..=65_535: ", ::core::stringify!($value)),),
                    };
                    value
                };
                TYPEKIN_LIT_3B9CF883DC2108C3
            }
        };
    }
    #[doc = " A compile-time checked [`Port`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_port_3b9cf883dc2108c3 as port;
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
        typekin::facet::assert_layout::<Port, u16>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Port {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for Port {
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
        impl MathRhs<Port> for Port {}
        impl typekin::facet::MathSlots<Port, Token> for Port {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Port> for u16 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Port
        where
            T: typekin::facet::Math<Port, Token>,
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
        impl BitRhs<Port> for Port {}
        impl typekin::facet::BitSlots<Port, Token> for Port {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::Override;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Port> for u16 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Port
        where
            T: typekin::facet::Bit<Port, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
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
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return PortItems::proven(Self::raw(self).isqrt());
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return PortItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => PortItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return PortItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => PortItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return PortItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => PortItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return PortItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => PortItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return PortItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => PortItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return PortItems::result_or_panic(u16::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return PortItems::result_or_panic(u16::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return PortItems::result_or_panic(u16::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return PortItems::result_or_panic(u16::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return PortItems::result_or_panic(u16::from_le_bytes(bytes));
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
                return PortItems::result_or_panic(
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                    Some(value) => PortItems::make(value),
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(Self::raw(self).pow(exp));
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
                return PortItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                return PortItems::result_or_panic(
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
                    Some(value) => PortItems::make(value),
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
                T: typekin::facet::Make<Port, Token>,
            {
                return <T as typekin::facet::Make<Port, Token>>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Port, u16>
            where
                T: typekin::facet::TryMake<Port, Token>,
            {
                return <T as typekin::facet::TryMake<Port, Token>>::try_make(
                    it,
                );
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
                return if t as u16 == r && t >= 0 {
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
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as u16 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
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
        }
        impl PortItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return (value >= 1) & (value <= 1023) || value >= 49_152;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u16) -> Port {
                return if (it >= 1) & (it <= 1023) || it >= 49_152 {
                    Port({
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
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u16) -> Port {
                debug_assert!(
                    self::PortItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Port({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Port: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u16) -> Port {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Port({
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
            pub(self) const fn make(value: u16) -> Option<Port> {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Some(Port({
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
            pub(self) const fn make_proven(value: u16) -> Option<Port> {
                return Some(PortItems::proven(value));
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
        impl typekin::proof::IntKin for Port {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, u16::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 1023),
                        typekin::proof::IntPiece::new(49152, 65535),
                    ]))
                    .with_extremes(
                        Self({
                            let value = 1;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("Port: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU16::new_unchecked(value)
                            }
                        }),
                        Self({
                            let value = u16::MAX;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("Port: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU16::new_unchecked(value)
                            }
                        }),
                    )
                    .with_domain_dsl("1..=1023 | 49_152..=65_535")
                    .with_declaration(4295581389822167235u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u16> for Port {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return <&u16 as From<&core::num::NonZeroU16>>::from(&self.0);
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
                return value.raw() as Self;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Port> for isize {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for u16 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for u32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for u64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for u128 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for i32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for i64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for i128 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for f32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Port> for f64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Port> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Port> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Port> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Port> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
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
        impl<T: MathRhs<Self>> core::ops::Add<T> for Port {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Port {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Port {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Port {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Port {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Port {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl typekin::facet::BitOrRhs<Port, Token> for Port {
            type Output = Port;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(self);
                let rhs = Port::raw(rhs);
                let value = lhs | rhs;
                let value = PortItems::proven(value);
                return value;
            }
            type Value = Port;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                self,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(self);
                let rhs = Port::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => PortItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Port {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Port {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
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
                return typekin::facet::Shift::<Token>::shl(self, rhs);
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
                return typekin::facet::Shift::<Token>::shr(self, rhs);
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
                return typekin::facet::Unary::<Token>::not(self);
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
            u16: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u16 as typekin::facet::Seal<Port, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Port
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
        impl typekin::facet::Typekin for Port {
            type Raw = u16;
            type Error = u16;
            type Conversions = typekin::facet::conversions::U16;
            const FAILURE_VALUE: &'static str =
                "Port: value not in 1..=1023 | 49_152..=65_535";
            const FAILURE_RESULT: &'static str =
                "Port: operation result not in 1..=1023 | 49_152..=65_535";
            const FAILURE_MAP: &'static str =
                "Port: map result not in 1..=1023 | 49_152..=65_535";
            const FAILURE_OVERFLOW: &'static str = "Port: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Port: division by zero";
            const FAILURE_SYNTAX: &'static str = "Port: text not a u16";
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: u16) -> Result<Self, u16> {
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
            #[inline(always)]
            fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 65535);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::CoreBits for Port {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return PortItems::proven(Self::raw(self).isqrt());
            }
        }
        impl typekin::facet::TypekinCore for Port {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                true,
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
        impl typekin::facet::Aspects for Port {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Port {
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
pub use port::Port;
#[allow(unused_imports)]
pub use port::port;

#[doc(hidden)]
mod spread {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `-1000..=1000`, storage = `i32`"]
    pub struct Spread(i32);

    #[doc(hidden)]
    pub struct SpreadItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_spread_bdb81eed4ad839cb {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Spread::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Spread as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 13670710673394907595u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Spread: literal not in abs in ..=1000: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_BDB81EED4AD839CB: Spread = {
                #[allow(clippy::redundant_pattern)]
                let value = match Spread::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Spread as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 13670710673394907595u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Spread: literal not in abs in ..=1000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_BDB81EED4AD839CB
        }};
    }
    #[doc = " A compile-time checked [`Spread`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_spread_bdb81eed4ad839cb as spread;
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
        typekin::facet::assert_layout::<Spread, i32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Spread {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i32)> for Spread {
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
        impl MathRhs<Spread> for Spread {}
        impl MathRhs<Spread> for i32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Spread
        where
            T: typekin::facet::Math<Spread, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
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
        impl BitRhs<Spread> for Spread {}
        impl typekin::facet::BitSlots<Spread, Token> for Spread {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Spread> for i32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Spread
        where
            T: typekin::facet::Bit<Spread, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Spread {
            pub const BITS: u32 = i32::BITS;
        }
        impl Spread {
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
                return SpreadItems::proven(Self::raw(self).isqrt());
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
                return SpreadItems::result_or_panic(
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
                    Some(value) => SpreadItems::make(value),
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
                return SpreadItems::result_or_panic(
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
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return SpreadItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return SpreadItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return SpreadItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return SpreadItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => SpreadItems::make(value),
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
                return SpreadItems::result_or_panic(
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
                    Some(value) => SpreadItems::make(value),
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
                return SpreadItems::proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<i32>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<i32>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<i32>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return SpreadItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return SpreadItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return SpreadItems::result_or_panic(i32::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return SpreadItems::result_or_panic(i32::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<i32>()]) -> Self {
                return SpreadItems::result_or_panic(i32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<i32>()]) -> Self {
                return SpreadItems::result_or_panic(i32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<i32>()]) -> Self {
                return SpreadItems::result_or_panic(i32::from_le_bytes(bytes));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn abs(self) -> Self {
                return SpreadItems::proven(Self::raw(self).abs());
            }
            #[must_use]
            #[inline(always)]
            pub const fn unsigned_abs(self) -> u32 {
                return Self::raw(self).unsigned_abs();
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
            pub const fn signum(self) -> Self {
                return SpreadItems::proven(Self::raw(self).signum());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return SpreadItems::proven(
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
                return SpreadItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_positive(self) -> bool {
                return Self::raw(self).is_positive();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_negative(self) -> bool {
                return Self::raw(self).is_negative();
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
                    Some(value) => SpreadItems::make_proven(value),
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
                    Some(value) => SpreadItems::make_proven(value),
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
                    Some(value) => SpreadItems::make(value),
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
                return SpreadItems::proven(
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
                    Some(value) => SpreadItems::make_proven(value),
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
                return SpreadItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_unsigned(self) -> u32 {
                return Self::raw(self).cast_unsigned();
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Self::raw(self).checked_abs() {
                    Some(value) => SpreadItems::make_proven(value),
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
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            pub fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_neg() {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Spread {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Spread
            where
                T: typekin::facet::Make<Spread, Token>,
            {
                return <T as typekin::facet::Make<Spread, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Spread, i32>
            where
                T: typekin::facet::TryMake<Spread, Token>,
            {
                return <T as typekin::facet::TryMake<Spread, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (-1000 <= raw) & (raw <= 1000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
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
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as i32 == r && r >= 0 {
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
                return if t as i32 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as i32 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as i32 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as i32 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                return if t as i32 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as i32 == r { Ok(t) } else { Err(()) };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn make_clamped(raw: i32) -> Self {
                let raw = if raw < -1000 {
                    -1000
                }
                else if raw > 1000 {
                    1000
                }
                else {
                    raw
                };
                debug_assert!(
                    self::SpreadItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(raw);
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
                let raw = rounded as i32;
                let raw = if raw < -1000 {
                    -1000
                }
                else if raw > 1000 {
                    1000
                }
                else {
                    raw
                };
                debug_assert!(
                    self::SpreadItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(raw));
            }
            #[inline(always)]
            pub const fn try_make(it: i32) -> Result<Self, i32> {
                return if it.unsigned_abs() <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
        }
        impl SpreadItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: i32) -> bool {
                return value.unsigned_abs() <= 1000;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: i32) -> Spread {
                return if it.unsigned_abs() <= 1000 {
                    Spread(it)
                }
                else {
                    core::panic!("Spread: value not in abs in ..=1000")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) const fn proven(raw: i32) -> Spread {
                debug_assert!(
                    self::SpreadItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Spread(raw);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: i32) -> Spread {
                return if value.unsigned_abs() <= 1000 {
                    Spread(value)
                }
                else {
                    core::panic!(
                        "Spread: operation result not in abs in ..=1000"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: i32) -> Option<Spread> {
                return if value.unsigned_abs() <= 1000 {
                    Some(Spread(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make_proven(value: i32) -> Option<Spread> {
                return Some(SpreadItems::proven(value));
            }
        }
        impl typekin::proof::IntKin for Spread {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(true, i32::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(-1000, 1000),
                    ]))
                    .with_extremes(Self(-1000), Self(1000))
                    .with_domain_dsl("abs in ..=1000")
                    .with_declaration(13670710673394907595u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<i32> for Spread {
            #[inline(always)]
            fn as_ref(&self) -> &i32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Spread {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <i32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value.unsigned_abs() <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Spread> for isize {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Spread> for i16 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Spread> for i32 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Spread> for i64 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Spread> for i128 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Spread> for f32 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Spread> for f64 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Spread> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        impl TryFrom<Spread> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Spread> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Spread> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<Spread> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl TryFrom<Spread> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl TryFrom<Spread> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Spread")
                    .field(&{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (-1000 <= raw) & (raw <= 1000);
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
        impl core::hash::Hash for Spread {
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
                        let held = (-1000 <= raw) & (raw <= 1000);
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
        impl typekin::facet::AddRhs<Spread, Token> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = SpreadItems::or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_add(
                self,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Spread {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Spread {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Spread, Token> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_sub(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_sub(rhs) }
                };
                let value = SpreadItems::or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_sub(
                self,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Spread {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Spread {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<Spread, Token> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = SpreadItems::or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_mul(
                self,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => SpreadItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Spread {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Spread {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Spread, Token> for Spread {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                let value = lhs / rhs;
                let value = SpreadItems::proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_div(
                self,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<i32, Token> for Spread {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: i32,
            ) -> Self::Output {
                let lhs = Spread::raw(self);
                let rhs =
                    <i32 as typekin::facet::Seal<Spread, Token>>::conversion(
                        rhs,
                    );
                let value = lhs / rhs;
                let value = SpreadItems::proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_div(
                self,
                rhs: i32,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(self);
                let rhs =
                    <i32 as typekin::facet::Seal<Spread, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Spread {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Spread {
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
        impl typekin::facet::RemRhs<Spread, Token> for Spread {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                let value = lhs % rhs;
                let value = SpreadItems::proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_rem(
                self,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(self);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<i32, Token> for Spread {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: i32,
            ) -> Self::Output {
                let lhs = Spread::raw(self);
                let rhs =
                    <i32 as typekin::facet::Seal<Spread, Token>>::conversion(
                        rhs,
                    );
                let value = lhs % rhs;
                let value = SpreadItems::proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_rem(
                self,
                rhs: i32,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(self);
                let rhs =
                    <i32 as typekin::facet::Seal<Spread, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Spread {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Spread {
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
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Spread {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Spread {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Spread {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Spread {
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
        impl core::ops::ShlAssign<u32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Spread {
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
                return SpreadItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Spread {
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
        impl core::ops::Neg for Spread {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return SpreadItems::proven(value);
            }
        }
        impl core::ops::Not for Spread {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<i32> for Spread
        where
            i32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &i32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <i32 as typekin::facet::Seal<Spread, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<i32> for Spread
        where
            i32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &i32,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for Spread {
            type Raw = i32;
            type Error = i32;
            type Conversions = typekin::facet::conversions::I16;
            const FAILURE_VALUE: &'static str =
                "Spread: value not in abs in ..=1000";
            const FAILURE_RESULT: &'static str =
                "Spread: operation result not in abs in ..=1000";
            const FAILURE_MAP: &'static str =
                "Spread: map result not in abs in ..=1000";
            const FAILURE_OVERFLOW: &'static str =
                "Spread: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Spread: division by zero";
            const FAILURE_SYNTAX: &'static str = "Spread: text not an i32";
            #[inline(always)]
            fn try_construct(it: i32) -> Result<Self, i32> {
                return if it.unsigned_abs() <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> i32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (-1000 <= raw) & (raw <= 1000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::TryIntoPrim for Spread {
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
        }
        impl typekin::facet::CoreBits for Spread {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return SpreadItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return SpreadItems::proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Spread {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return SpreadItems::proven(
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
                return SpreadItems::proven(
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
                    Some(value) => SpreadItems::make_proven(value),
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
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return SpreadItems::proven(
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
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SignedCoreBits for Spread {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SignedCoreMath for Spread {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn abs(self) -> Self {
                return SpreadItems::proven(Self::raw(self).abs());
            }
            #[inline(always)]
            fn signum(self) -> Self {
                return SpreadItems::proven(Self::raw(self).signum());
            }
            #[inline(always)]
            fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_abs(self) -> Option<Self> {
                return match Self::raw(self).checked_abs() {
                    Some(value) => SpreadItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Spread {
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
            >;
        }
        impl typekin::facet::Aspects for Spread {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Spread {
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
pub use spread::Spread;
#[allow(unused_imports)]
pub use spread::spread;

// Functions of yours are opaque to typekin's proofs. Where there are at most
// 256 values to try, rustc proves the listed operations by checking every
// valid operand: every value of a `u8` or `i8`,
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[doc(hidden)]
mod even {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `is_even`, storage = `u8`"]
    pub struct Even(u8);

    #[doc(hidden)]
    pub struct EvenItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_even_62d464b482bdab1a {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Even::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Even as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 7121427637229955866u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Even: literal rejected by is_even: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_62D464B482BDAB1A: Even = {
                #[allow(clippy::redundant_pattern)]
                let value = match Even::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Even as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 7121427637229955866u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Even: literal rejected by is_even: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_62D464B482BDAB1A
        }};
    }
    #[doc = " A compile-time checked [`Even`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_even_62d464b482bdab1a as even;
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
        typekin::facet::assert_layout::<Even, u8>();
        const _: () = EvenItems::CLOSURE_PROOF_0;
        const _: () = EvenItems::CLOSURE_PROOF_1;
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Even {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Even {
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
        impl MathRhs<Even> for Even {}
        impl typekin::facet::MathSlots<Even, Token> for Even {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Even> for u8 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Even
        where
            T: typekin::facet::Math<Even, Token>,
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
        impl BitRhs<Even> for Even {}
        impl typekin::facet::BitSlots<Even, Token> for Even {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Even> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Even
        where
            T: typekin::facet::Bit<Even, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Even {
            pub const BITS: u32 = u8::BITS;
        }
        impl Even {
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
                return EvenItems::result_or_panic(Self::raw(self).isqrt());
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
                return EvenItems::result_or_panic(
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
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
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
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return EvenItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return EvenItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return EvenItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return EvenItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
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
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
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
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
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
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return EvenItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return EvenItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return EvenItems::result_or_panic(u8::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return EvenItems::result_or_panic(u8::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return EvenItems::result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return EvenItems::result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return EvenItems::result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return EvenItems::result_or_panic(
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
                return EvenItems::result_or_panic(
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
                    Some(value) => EvenItems::make(value),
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
                    Some(value) => EvenItems::make(value),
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
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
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
                return EvenItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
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
                    Some(value) => EvenItems::make(value),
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
                return EvenItems::result_or_panic(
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
                    Some(value) => EvenItems::make(value),
                    None => None,
                };
            }
        }
        impl Even {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Even
            where
                T: typekin::facet::Make<Even, Token>,
            {
                return <T as typekin::facet::Make<Even, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Even, u8>
            where
                T: typekin::facet::TryMake<Even, Token>,
            {
                return <T as typekin::facet::TryMake<Even, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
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
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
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
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u8 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return if super::is_even(it) {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
        }
        impl EvenItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return super::is_even(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Even {
                return if super::is_even(it) {
                    Even(it)
                }
                else {
                    core::panic!("Even: value rejected by is_even")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) const fn proven(raw: u8) -> Even {
                debug_assert!(
                    self::EvenItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Even(raw);
            }
            #[doc(hidden)]
            const CLOSURE_VALUES: typekin::proof::internal::closure::Values = {
                let candidates =
                    typekin::proof::internal::closure::Values::of_pieces(
                        false,
                        u8::BITS,
                        &[typekin::proof::IntPiece::new(0, 255)],
                    );
                let mut valid = typekin::proof::internal::closure::Values::new(
                    false,
                    u8::BITS,
                );
                let mut index = 0;
                while index < candidates.len() {
                    let raw = candidates.get(index);
                    let value = raw as u8;
                    if EvenItems::is_valid(value) {
                        valid.insert(raw);
                    }
                    index += 1;
                }
                valid
            };
            #[doc(hidden)]
            const CLOSURE_PROOF_0: () =
                typekin::proof::internal::closure::prove_closed(
                    &EvenItems::CLOSURE_VALUES,
                    typekin::proof::internal::closure::IntOp::Add,
                    typekin::proof::internal::closure::OverflowPolicy::Wrapping,
                    typekin::proof::internal::closure::Operand::Valid,
                    "Even + Even not closed: result rejected by is_even: ",
                    ("", " + ", ""),
                );
            #[doc(hidden)]
            const CLOSURE_PROOF_1: () =
                typekin::proof::internal::closure::prove_closed(
                    &EvenItems::CLOSURE_VALUES,
                    typekin::proof::internal::closure::IntOp::BitAnd,
                    typekin::proof::internal::closure::OverflowPolicy::Wrapping,
                    typekin::proof::internal::closure::Operand::Every,
                    "Even & u8 not closed: result rejected by is_even: ",
                    ("", " & ", ""),
                );
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u8) -> Even {
                return if super::is_even(value) {
                    Even(value)
                }
                else {
                    core::panic!("Even: operation result rejected by is_even")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u8) -> Option<Even> {
                return if super::is_even(value) {
                    Some(Even(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make_proven(value: u8) -> Option<Even> {
                return Some(EvenItems::proven(value));
            }
        }
        impl Even {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for Even {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain =  typekin::proof::IntDomain::new(false, u8::BITS).without_form("the domain of Even calls self::is_even, opaque to subdomain proofs").with_table(&const {
                    let mut table = [false;
                    256];
                    let mut index = 0;
                    while index<256 {
                        let value: u8 = index as u8;
                        table[index] = EvenItems::is_valid(value);
                        index+=1;
                    }
                    table
                }).with_domain_dsl("self::is_even(_)").with_declaration(7121427637229955866u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u8> for Even {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Even {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if super::is_even(value) {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Even> for usize {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for isize {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for u8 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for u16 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for u32 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for u64 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for u128 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for i16 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for i32 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for i64 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for i128 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for f32 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Even> for f64 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Even> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Even) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Even").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Even {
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
        impl typekin::facet::AddRhs<Even, Token> for Even {
            type Output = Even;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(self);
                let rhs = Even::raw(rhs);
                let value = lhs + rhs;
                let value = EvenItems::proven(value);
                return value;
            }
            type Value = Even;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_add(
                self,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(self);
                let rhs = Even::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => EvenItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Even {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Even {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Even {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Even {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Even {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Even {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Even {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Even {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Even {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Even {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl typekin::facet::BitAndRhs<Even, Token> for Even {
            type Output = Even;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn bitand(
                self,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(self);
                let rhs = Even::raw(rhs);
                let value = lhs & rhs;
                let value = EvenItems::proven(value);
                return value;
            }
            type Value = Even;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_bitand(
                self,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(self);
                let rhs = Even::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => EvenItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u8, Token> for Even {
            type Output = Even;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Even::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Even, Token>>::conversion(rhs);
                let value = lhs & rhs;
                let value = EvenItems::proven(value);
                return value;
            }
            type Value = Even;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_bitand(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Even, Token>>::conversion(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => EvenItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Even {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Even {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Even {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Even {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Even {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Even {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Even {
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
        impl core::ops::ShlAssign<u32> for Even {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Even {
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
        impl core::ops::ShrAssign<u32> for Even {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Even {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Even
        where
            u8: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::facet::Seal<Even, Token>>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Even
        where
            u8: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for Even {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::U8;
            const FAILURE_VALUE: &'static str =
                "Even: value rejected by is_even";
            const FAILURE_RESULT: &'static str =
                "Even: operation result rejected by is_even";
            const FAILURE_MAP: &'static str =
                "Even: map result rejected by is_even";
            const FAILURE_OVERFLOW: &'static str = "Even: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Even: division by zero";
            const FAILURE_SYNTAX: &'static str = "Even: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return if super::is_even(it) {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        impl typekin::facet::TypekinCore for Even {
            type Operations = typekin::facet::DefaultUnsignedCore;
        }
        impl typekin::facet::Aspects for Even {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Even {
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
pub use even::Even;
#[allow(unused_imports)]
pub use even::even;

// or the values the rest of the domain admits: here 251 multiples of 4.
const fn is_sparse(value: u16) -> bool {
    return value.count_ones() <= 4;
}

#[doc(hidden)]
mod slots {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `..=1000 & mul(4)` ∩ `is_sparse`, storage = `u16`"]
    pub struct Slots(u16);

    #[doc(hidden)]
    pub struct SlotsItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_slots_a93893b65a0d9ce3 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let value = match Slots::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<Slots as ::typekin::proof::IntKin> ::DOMAIN.declaration()==12193658402509790435u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Slots: literal not in ..=1000 & mul(4) or rejected by is_sparse: ", ::core::stringify!($value)),),
                    };
                    value
                }
            }
        };
        ($value: expr) => {
            {
                const TYPEKIN_LIT_A93893B65A0D9CE3: Slots = {
                    #[allow(clippy::redundant_pattern)]let value = match Slots::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<Slots as ::typekin::proof::IntKin> ::DOMAIN.declaration()==12193658402509790435u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Slots: literal not in ..=1000 & mul(4) or rejected by is_sparse: ", ::core::stringify!($value)),),
                    };
                    value
                };
                TYPEKIN_LIT_A93893B65A0D9CE3
            }
        };
    }
    #[doc = " A compile-time checked [`Slots`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_slots_a93893b65a0d9ce3 as slots;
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
        typekin::facet::assert_layout::<Slots, u16>();
        const _: () = SlotsItems::CLOSURE_PROOF_0;
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Slots {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for Slots {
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
        impl MathRhs<Slots> for Slots {}
        impl typekin::facet::MathSlots<Slots, Token> for Slots {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Slots> for u16 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Slots
        where
            T: typekin::facet::Math<Slots, Token>,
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
        impl BitRhs<Slots> for Slots {}
        impl typekin::facet::BitSlots<Slots, Token> for Slots {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Slots> for u16 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Slots
        where
            T: typekin::facet::Bit<Slots, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Slots {
            pub const BITS: u32 = u16::BITS;
        }
        impl Slots {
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
                return SlotsItems::result_or_panic(Self::raw(self).isqrt());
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
                return SlotsItems::result_or_panic(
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
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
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
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return SlotsItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return SlotsItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return SlotsItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return SlotsItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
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
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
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
                return match if n >= u16::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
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
                return match if n >= u16::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return SlotsItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return SlotsItems::result_or_panic(u16::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return SlotsItems::result_or_panic(u16::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return SlotsItems::result_or_panic(u16::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return SlotsItems::result_or_panic(u16::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return SlotsItems::result_or_panic(u16::from_le_bytes(bytes));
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
                return SlotsItems::result_or_panic(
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
                return SlotsItems::result_or_panic(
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
                    Some(value) => SlotsItems::make(value),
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
                    Some(value) => SlotsItems::make(value),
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
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(Self::raw(self).pow(exp));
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
                return SlotsItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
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
                    Some(value) => SlotsItems::make(value),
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
                return SlotsItems::result_or_panic(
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
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
        }
        impl Slots {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Slots
            where
                T: typekin::facet::Make<Slots, Token>,
            {
                return <T as typekin::facet::Make<Slots, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Slots, u16>
            where
                T: typekin::facet::TryMake<Slots, Token>,
            {
                return <T as typekin::facet::TryMake<Slots, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 1000);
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
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return if it <= 1000 && it % 4 == 0 && super::is_sparse(it) {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
        }
        impl SlotsItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return value <= 1000
                    && value % 4 == 0
                    && super::is_sparse(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u16) -> Slots {
                return if it <= 1000 && it % 4 == 0 && super::is_sparse(it) {
                    Slots(it)
                }
                else {
                    core::panic!(
                        "Slots: value not in ..=1000 & mul(4) or rejected by is_sparse"
                    )
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) const fn proven(raw: u16) -> Slots {
                debug_assert!(
                    self::SlotsItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Slots(raw);
            }
            #[doc(hidden)]
            const CLOSURE_VALUES: typekin::proof::internal::closure::Values = {
                let candidates =
                    typekin::proof::internal::closure::Values::of_pieces(
                        false,
                        u16::BITS,
                        &[typekin::proof::IntPiece::new(0, 1000).with_step(4)],
                    );
                let mut valid = typekin::proof::internal::closure::Values::new(
                    false,
                    u16::BITS,
                );
                let mut index = 0;
                while index < candidates.len() {
                    let raw = candidates.get(index);
                    let value = raw as u16;
                    if SlotsItems::is_valid(value) {
                        valid.insert(raw);
                    }
                    index += 1;
                }
                valid
            };
            #[doc(hidden)]
            const CLOSURE_PROOF_0: () =
                typekin::proof::internal::closure::prove_closed(
                    &SlotsItems::CLOSURE_VALUES,
                    typekin::proof::internal::closure::IntOp::BitAnd,
                    typekin::proof::internal::closure::OverflowPolicy::Wrapping,
                    typekin::proof::internal::closure::Operand::Valid,
                    "Slots & Slots not closed: result not in ..=1000 & mul(4) or rejected by is_sparse: ",
                    ("", " & ", ""),
                );
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u16) -> Slots {
                return if value <= 1000
                    && value % 4 == 0
                    && super::is_sparse(value)
                {
                    Slots(value)
                }
                else {
                    core::panic!(
                        "Slots: operation result not in ..=1000 & mul(4) or rejected by is_sparse"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u16) -> Option<Slots> {
                return if value <= 1000
                    && value % 4 == 0
                    && super::is_sparse(value)
                {
                    Some(Slots(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make_proven(value: u16) -> Option<Slots> {
                return Some(SlotsItems::proven(value));
            }
        }
        impl Slots {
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
        impl typekin::proof::IntKin for Slots {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain =  typekin::proof::IntDomain::new(false, u16::BITS).without_form("the domain of Slots calls self::is_sparse, opaque to subdomain proofs").with_domain_dsl("..=1000 & mul(4) & self::is_sparse(_)").with_declaration(12193658402509790435u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u16> for Slots {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Slots {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value <= 1000
                    && value % 4 == 0
                    && super::is_sparse(value)
                {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Slots> for usize {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for isize {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for u16 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for u32 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for u64 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for u128 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for i16 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for i32 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for i64 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for i128 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for f32 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Slots> for f64 {
            #[inline(always)]
            fn from(value: Slots) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Slots> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Slots) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Slots> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Slots) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Slots {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Slots")
                    .field(&{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 1000);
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
        impl core::hash::Hash for Slots {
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
                        let held = (0 <= raw) & (raw <= 1000);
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
        impl typekin::facet::AddRhs<Slots, Token> for Slots {
            type Output = Slots;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Slots,
            ) -> Self::Output {
                let lhs = Slots::raw(self);
                let rhs = Slots::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = SlotsItems::or_panic(value);
                return value;
            }
            type Value = Slots;
            #[inline(always)]
            fn checked_add(
                self,
                rhs: Slots,
            ) -> Option<Self::Value> {
                let lhs = Slots::raw(self);
                let rhs = Slots::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => SlotsItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Slots {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Slots {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Slots {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Slots {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Slots {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl typekin::facet::BitAndRhs<Slots, Token> for Slots {
            type Output = Slots;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn bitand(
                self,
                rhs: Slots,
            ) -> Self::Output {
                let lhs = Slots::raw(self);
                let rhs = Slots::raw(rhs);
                let value = lhs & rhs;
                let value = SlotsItems::proven(value);
                return value;
            }
            type Value = Slots;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            fn checked_bitand(
                self,
                rhs: Slots,
            ) -> Option<Self::Value> {
                let lhs = Slots::raw(self);
                let rhs = Slots::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => SlotsItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Slots {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Slots {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Slots {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Slots {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Slots {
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
        impl core::ops::ShlAssign<u32> for Slots {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Slots {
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
        impl core::ops::ShrAssign<u32> for Slots {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Slots {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Slots {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Slots {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Slots {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Slots {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for Slots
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
                    <u16 as typekin::facet::Seal<Slots, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Slots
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
        impl typekin::facet::Typekin for Slots {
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
                "Slots: value not in ..=1000 & mul(4) or rejected by is_sparse";
            const FAILURE_RESULT: &'static str = "Slots: operation result not in ..=1000 & mul(4) or rejected by is_sparse";
            const FAILURE_MAP: &'static str = "Slots: map result not in ..=1000 & mul(4) or rejected by is_sparse";
            const FAILURE_OVERFLOW: &'static str = "Slots: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Slots: division by zero";
            const FAILURE_SYNTAX: &'static str = "Slots: text not a u16";
            #[inline(always)]
            fn try_construct(it: u16) -> Result<Self, u16> {
                return if it <= 1000 && it % 4 == 0 && super::is_sparse(it) {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 1000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::TryIntoPrim for Slots {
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
        impl typekin::facet::TypekinCore for Slots {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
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
        impl typekin::facet::Aspects for Slots {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Slots {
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
pub use slots::Slots;
#[allow(unused_imports)]
pub use slots::slots;

fn main() {
    let half = Percent::try_make(50).unwrap();
    let third = Percent::try_make(33).unwrap();

    // Proven: these compile to the bare `u8` operations.
    let ratio = half / third;
    let middle = half.midpoint(third);

    let ssh = Port::try_make(22).unwrap();
    let dynamic = Port::try_make(50_000).unwrap();

    // `Port | Port` is proven; `Port | u16` still validates.
    let combined = ssh | dynamic;

    let low = Spread::try_make(-1000).unwrap();
    let seven = Spread::try_make(7).unwrap();
    let step = low / seven;

    let six = Even::try_make(6).unwrap();
    let sum = six + six;
    let masked = six & 0b11;

    let wide = Slots::try_make(960).unwrap();
    let narrow = Slots::try_make(520).unwrap();
    let shared = wide & narrow;

    println!("{} {}", ratio.raw(), middle.raw());
    println!("{}", combined.raw());
    println!("{}", step.raw());
    println!("{} {}", sum.raw(), masked.raw());
    println!("{}", shared.raw());
}
