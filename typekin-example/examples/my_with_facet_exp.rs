// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! The default mode implements `typekin::facet` traits for generic callers.
//! Enable `typekin`'s `facet_std` for `std` float math and `String` text,
//! or just `facet_alloc` for `String` text alone.
//! The prelude brings in methods like `map`, `checked_add`, and `try_push`.
//! Stable `const fn`s such as `count_ones` and `next` stay inherent.

use typekin::facet::{
    Limit,
    Nominal,
    Typekin,
};
use typekin::prelude::*;

#[doc(hidden)]
mod port {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[doc = "\n\ndomain = `1..=1023`, storage = `NonZeroU16`"]
    pub(super) struct Port(core::num::NonZeroU16);

    #[doc(hidden)]
    pub struct PortItems;

    #[doc = " A compile-time checked [`Port`] literal."]
    #[allow(unused_macros)]
    macro_rules! port {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Port::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Port as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 4295581389822167235u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Port: literal not in 1..=1023: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_3B9CF883DC2108C3: Port = {
                #[allow(clippy::redundant_pattern)]
                let value = match Port::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Port as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 4295581389822167235u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Port: literal not in 1..=1023: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_3B9CF883DC2108C3
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use port;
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
                T: typekin::facet::TryMake<Port, Token, Rejection = u16>,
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
                    let held = (1 <= raw) & (raw <= 1023);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) {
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
                return (value >= 1) & (value <= 1023);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u16) -> Port {
                return if (it >= 1) & (it <= 1023) {
                    Port({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Port: value not in 1..=1023")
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
        }
        impl typekin::proof::IntKin for Port {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u16::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 1023),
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
                            let value = 1023;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!("Port: zero cannot be stored")
                            }
                            unsafe {
                                core::num::NonZeroU16::new_unchecked(value)
                            }
                        }),
                    )
                    .with_domain_dsl("1..=1023")
                    .with_declaration(4295581389822167235u64);
                unsafe { domain.vouched() }
            };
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
                        let held = (1 <= raw) & (raw <= 1023);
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
                        let held = (1 <= raw) & (raw <= 1023);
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
        impl typekin::facet::Typekin for Port {
            type Raw = u16;
            type Error = u16;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str = "Port: value not in 1..=1023";
            const FAILURE_RESULT: &'static str =
                "Port: operation result not in 1..=1023";
            const FAILURE_MAP: &'static str =
                "Port: map result not in 1..=1023";
            const FAILURE_OVERFLOW: &'static str = "Port: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Port: division by zero";
            const FAILURE_SYNTAX: &'static str = "Port: text not a u16";
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) {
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
                    let held = (1 <= raw) & (raw <= 1023);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
    };
}
#[allow(unused_imports)]
use port::Port;
#[allow(unused_imports)]
use port::port;

#[doc(hidden)]
mod count {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub(super) struct Count(u32);

    #[doc(hidden)]
    pub struct CountItems;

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
        typekin::facet::assert_layout::<Count, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Count {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for Count {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for Count {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Count {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::facet::Grant<(Token, usize)> for Count {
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
        impl MathRhs<Count> for Count {}
        impl typekin::facet::MathSlots<Count, Token> for Count {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Count> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Count
        where
            T: typekin::facet::Math<Count, Token>,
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
        impl BitRhs<Count> for Count {}
        impl typekin::facet::BitSlots<Count, Token> for Count {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Count> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Count
        where
            T: typekin::facet::Bit<Count, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Count {
            pub const BITS: u32 = u32::BITS;
        }
        impl Count {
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
                return CountItems::result_or_panic(Self::raw(self).isqrt());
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
                return CountItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return CountItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return CountItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return CountItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return CountItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return CountItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return CountItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return CountItems::result_or_panic(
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
                return CountItems::result_or_panic(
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
                    Some(value) => CountItems::make(value),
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
                return CountItems::result_or_panic(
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
                    Some(value) => CountItems::make(value),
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
                return CountItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return CountItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(value: Self) -> Self {
                return CountItems::result_or_panic(u32::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return CountItems::result_or_panic(u32::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return CountItems::result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return CountItems::result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return CountItems::result_or_panic(u32::from_le_bytes(bytes));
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
                return CountItems::result_or_panic(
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
                return CountItems::result_or_panic(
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
                    Some(value) => CountItems::make(value),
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
                    Some(value) => CountItems::make(value),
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
                    Some(value) => CountItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return CountItems::result_or_panic(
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
                return CountItems::result_or_panic(Self::raw(self).pow(exp));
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
                return CountItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => CountItems::make(value),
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
                return CountItems::result_or_panic(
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
                    Some(value) => CountItems::make(value),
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
                return CountItems::result_or_panic(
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
                    Some(value) => CountItems::make(value),
                    None => None,
                };
            }
        }
        impl Count {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> Count
            where
                T: typekin::facet::Make<Count, Token>,
            {
                return <T as typekin::facet::Make<Count, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Count, u32>
            where
                T: typekin::facet::TryMake<Count, Token, Rejection = u32>,
            {
                return <T as typekin::facet::TryMake<Count, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> Count {
                return CountItems::or_panic(it);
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
                return Ok(CountItems::or_panic(it));
            }
        }
        impl CountItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> Count {
                return Count(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: u32) -> Count {
                return Count(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u32) -> Option<Count> {
                return Some(Count(value));
            }
        }
        impl Count {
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
        impl typekin::proof::IntKin for Count {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_extremes(Self(u32::MIN), Self(u32::MAX))
                    .with_domain_dsl("_")
                    .with_declaration(16837323079156721857u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u32> for Count {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Count {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Count> for usize {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<Count> for isize {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Count> for u32 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Count> for u64 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Count> for u128 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Count> for i64 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Count> for i128 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Count> for f64 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Count> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<Count> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Count> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Count> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Count> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Count> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<Count> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<Count> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Count").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Count {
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
        impl<T: MathRhs<Self>> core::ops::Add<T> for Count {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Count {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Count {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Count {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Count {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Count {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Count {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Count {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Count {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Count {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Count {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Count {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Count {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Count {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Count {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Count {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Count {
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
        impl core::ops::ShlAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Count {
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
        impl core::ops::ShrAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Count {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for Count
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
                    <u32 as typekin::facet::Seal<Count, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for Count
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
        impl typekin::facet::Typekin for Count {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str = "Count: value rejected";
            const FAILURE_RESULT: &'static str =
                "Count: operation result rejected";
            const FAILURE_MAP: &'static str = "Count: map result rejected";
            const FAILURE_OVERFLOW: &'static str = "Count: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Count: division by zero";
            const FAILURE_SYNTAX: &'static str = "Count: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(CountItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for Count {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return CountItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for Count {
            type Operations = typekin::facet::DefaultUnsignedCore;
        }
        impl typekin::facet::Aspects for Count {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Count {
            type Operations = typekin::facet::DefaultIntegerOps;
        }
    };
}
#[allow(unused_imports)]
use count::Count;

#[doc(hidden)]
mod retries {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..=10`, storage = `#[repr(u8)]` enum"]
    pub(super) struct Retries(RetriesStorage);

    #[doc(hidden)]
    pub struct RetriesItems;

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
    enum RetriesStorage {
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
    }
    impl RetriesStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 10) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " A compile-time checked [`Retries`] literal."]
    #[allow(unused_macros)]
    macro_rules! retries {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Retries::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Retries as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 16640952476397635270u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Retries: literal not in 1..=10: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_E6F08A1C17D686C6: Retries = {
                #[allow(clippy::redundant_pattern)]
                let value = match Retries::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Retries as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 16640952476397635270u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Retries: literal not in 1..=10: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_E6F08A1C17D686C6
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use retries;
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
        typekin::facet::assert_layout::<Retries, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Retries {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Retries {
            type Rights =
                typekin::facet::Rights<false, false, false, false, true>;
        }
        impl Retries {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Retries
            where
                T: typekin::facet::Make<Retries, Token>,
            {
                return <T as typekin::facet::Make<Retries, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Retries, u8>
            where
                T: typekin::facet::TryMake<Retries, Token, Rejection = u8>,
            {
                return<T as typekin::facet::TryMake<Retries, Token> > ::try_make(it);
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
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(
                    self::RetriesItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match RetriesStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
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
                let raw = if raw < 1 {
                    1
                }
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(
                    self::RetriesItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match RetriesStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = RetriesStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl RetriesItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 10);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Retries {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = RetriesStorage::store(it) {
                        return Retries(value);
                    }
                }
                core::panic!("Retries: value not in 1..=10")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> Retries {
                debug_assert!(
                    self::RetriesItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Retries(match RetriesStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            }
        }
        impl typekin::proof::IntKin for Retries {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 10),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = RetriesItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self(match RetriesStorage::store(1) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Retries: value outside the stored range"
                                )
                            }
                        }),
                        Self(match RetriesStorage::store(10) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Retries: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("1..=10")
                    .with_declaration(16640952476397635270u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Retries {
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
                if (value >= 1) & (value <= 10) {
                    if let Some(value) = RetriesStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Retries> for usize {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for isize {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for u8 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for u16 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for u32 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for u64 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for u128 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for i8 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for i16 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for i32 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for i64 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for i128 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for f32 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retries> for f64 {
            #[inline(always)]
            fn from(value: Retries) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Retries")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Retries {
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
        impl core::fmt::Binary for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Retries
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
                    <u8 as typekin::facet::Seal<Retries, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Retries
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
        impl typekin::facet::Typekin for Retries {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Retries: value not in 1..=10";
            const FAILURE_RESULT: &'static str =
                "Retries: operation result not in 1..=10";
            const FAILURE_MAP: &'static str =
                "Retries: map result not in 1..=10";
            const FAILURE_OVERFLOW: &'static str =
                "Retries: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Retries: division by zero";
            const FAILURE_SYNTAX: &'static str = "Retries: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = RetriesStorage::store(it) {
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
        impl typekin::facet::TypekinCore for Retries {
            type Operations = typekin::facet::MapOps;
        }
    };
}
#[allow(unused_imports)]
use retries::Retries;
#[allow(unused_imports)]
use retries::retries;

#[doc(hidden)]
mod ticket {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..=3`, storage = `#[repr(u8)]` enum"]
    pub(super) struct Ticket(TicketStorage);

    #[doc(hidden)]
    pub struct TicketItems;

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
    enum TicketStorage {
        V1 = 1,
        V2 = 2,
        V3 = 3,
    }
    impl TicketStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 3) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " A compile-time checked [`Ticket`] literal."]
    #[allow(unused_macros)]
    macro_rules! ticket {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Ticket::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Ticket as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 4479229200555504854u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Ticket: literal not in 1..=3: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_3E296B39D6AAF4D6: Ticket = {
                #[allow(clippy::redundant_pattern)]
                let value = match Ticket::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Ticket as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 4479229200555504854u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Ticket: literal not in 1..=3: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_3E296B39D6AAF4D6
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use ticket;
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
        typekin::facet::assert_layout::<Ticket, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Ticket {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl Ticket {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Ticket
            where
                T: typekin::facet::Make<Ticket, Token>,
            {
                return <T as typekin::facet::Make<Ticket, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Ticket, u8>
            where
                T: typekin::facet::TryMake<Ticket, Token, Rejection = u8>,
            {
                return <T as typekin::facet::TryMake<Ticket, Token>>::try_make(
                    it,
                );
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
            pub const FIRST: Self = Self(match TicketStorage::store(1) {
                Some(value) => value,
                None => {
                    core::panic!("Ticket: value outside the stored range")
                }
            });
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next(self) -> Self {
                let lhs = Self::raw(self);
                let rhs: u8 = 1;
                let it = match lhs.checked_add(rhs) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: arithmetic overflow")
                    }
                };
                return TicketItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_next(self) -> Self {
                let lhs = self.0 as u8;
                let rhs: u8 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return self;
                };
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = TicketStorage::store(it) {
                        return Self(value);
                    }
                }
                return self;
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next(self) -> Option<Self> {
                let lhs = Self::raw(self);
                let rhs: u8 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return None;
                };
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = TicketStorage::store(it) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 3 {
                    3
                }
                else {
                    raw
                };
                debug_assert!(
                    self::TicketItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match TicketStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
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
                let raw = if raw < 1 {
                    1
                }
                else if raw > 3 {
                    3
                }
                else {
                    raw
                };
                debug_assert!(
                    self::TicketItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match TicketStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = TicketStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl TicketItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 3);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn or_panic(it: u8) -> Ticket {
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = TicketStorage::store(it) {
                        return Ticket(value);
                    }
                }
                core::panic!("Ticket: value not in 1..=3")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> Ticket {
                debug_assert!(
                    self::TicketItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Ticket(match TicketStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            }
        }
        impl typekin::proof::IntKin for Ticket {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 3),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = TicketItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self(match TicketStorage::store(1) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Ticket: value outside the stored range"
                                )
                            }
                        }),
                        Self(match TicketStorage::store(3) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Ticket: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("1..=3")
                    .with_declaration(4479229200555504854u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Ticket {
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
                if (value >= 1) & (value <= 3) {
                    if let Some(value) = TicketStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Ticket> for usize {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for isize {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for u8 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for u16 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for u32 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for u64 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for u128 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for i8 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for i16 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for i32 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for i64 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for i128 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for f32 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Ticket> for f64 {
            #[inline(always)]
            fn from(value: Ticket) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Ticket").field(&(self.0 as u8)).finish();
            }
        }
        impl core::hash::Hash for Ticket {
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
        impl core::fmt::Binary for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl typekin::facet::Typekin for Ticket {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Ticket: value not in 1..=3";
            const FAILURE_RESULT: &'static str =
                "Ticket: operation result not in 1..=3";
            const FAILURE_MAP: &'static str = "Ticket: map result not in 1..=3";
            const FAILURE_OVERFLOW: &'static str =
                "Ticket: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Ticket: division by zero";
            const FAILURE_SYNTAX: &'static str = "Ticket: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = TicketStorage::store(it) {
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
        impl typekin::facet::TryIntoPrim for Ticket {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::TypekinCore for Ticket {
            type Operations = typekin::facet::MapOps;
        }
        impl typekin::facet::Counter for Ticket {}
    };
}
#[allow(unused_imports)]
use ticket::Ticket;
#[allow(unused_imports)]
use ticket::ticket;

#[doc(hidden)]
mod share {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[cfg_attr(
        not(any(target_arch = "aarch64", target_arch = "arm")),
        derive(::core::cmp::PartialOrd)
    )]
    #[doc = "\n\ndomain = `0.0..=1.0`, storage = `f64`"]
    pub(super) struct Share(f64);

    #[doc(hidden)]
    pub struct ShareItems;

    #[doc = " A compile-time checked [`Share`] literal."]
    #[allow(unused_macros)]
    macro_rules! share {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Share::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Share as ::typekin::proof::FloatKin>::DOMAIN
                                    .declaration()
                                    == 2009848546910293533u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Share: literal not in 0.0..=1.0: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_1BE46A9AD2EC4E1D: Share = {
                #[allow(clippy::redundant_pattern)]
                let value = match Share::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Share as ::typekin::proof::FloatKin>::DOMAIN
                                .declaration()
                                == 2009848546910293533u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Share: literal not in 0.0..=1.0: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_1BE46A9AD2EC4E1D
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use share;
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
        typekin::facet::assert_layout::<Share, f64>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Share {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, f64)> for Share {
            type Rights =
                typekin::facet::Rights<false, false, true, false, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<Share> for Share {}
        impl typekin::facet::MathSlots<Share, Token> for Share {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Share> for f64 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Share
        where
            T: typekin::facet::Math<Share, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl Share {
            #[doc = " Always `false`: no value in the type's domain is NaN."]
            #[must_use]
            #[inline(always)]
            pub const fn is_nan(self) -> bool {
                return false;
            }
            #[doc = " Always `true`: every value in the type's domain is finite."]
            #[must_use]
            #[inline(always)]
            pub const fn is_finite(self) -> bool {
                return true;
            }
            #[doc = " Always `false`: no value in the type's domain is infinite."]
            #[must_use]
            #[inline(always)]
            pub const fn is_infinite(self) -> bool {
                return false;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_normal(self) -> bool {
                return Self::raw(self).is_normal();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_subnormal(self) -> bool {
                return Self::raw(self).is_subnormal();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_sign_positive(self) -> bool {
                return Self::raw(self).is_sign_positive();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_sign_negative(self) -> bool {
                return Self::raw(self).is_sign_negative();
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs(self) -> Self {
                return Self(Self::raw(self).abs());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn signum(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).signum());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn copysign(
                self,
                sign: Self,
            ) -> Self {
                return ShareItems::result_or_panic(
                    Self::raw(self).copysign(Self::raw(sign)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_copysign(
                self,
                sign: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).copysign(Self::raw(sign))) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn recip(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).recip());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_recip(self) -> Option<Self> {
                return match Some(Self::raw(self).recip()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_degrees(self) -> Self {
                return ShareItems::result_or_panic(
                    Self::raw(self).to_degrees(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_degrees(self) -> Option<Self> {
                return match Some(Self::raw(self).to_degrees()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_radians(self) -> Self {
                return ShareItems::result_or_panic(
                    Self::raw(self).to_radians(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_radians(self) -> Option<Self> {
                return match Some(Self::raw(self).to_radians()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_up(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).next_up());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_up(self) -> Option<Self> {
                return match Some(Self::raw(self).next_up()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_down(self) -> Self {
                return ShareItems::result_or_panic(
                    Self::raw(self).next_down(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_down(self) -> Option<Self> {
                return match Some(Self::raw(self).next_down()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                that: Self,
            ) -> Self {
                return ShareItems::result_or_panic(
                    Self::raw(self).midpoint(Self::raw(that)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(that))) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn min(
                self,
                that: Self,
            ) -> Self {
                return Self(Self::raw(self).min(Self::raw(that)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_min(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).min(Self::raw(that))) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn max(
                self,
                that: Self,
            ) -> Self {
                return Self(Self::raw(self).max(Self::raw(that)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_max(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).max(Self::raw(that))) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn clamp(
                self,
                min: Self,
                max: Self,
            ) -> Self {
                return Self(
                    Self::raw(self).clamp(Self::raw(min), Self::raw(max)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn classify(self) -> core::num::FpCategory {
                return Self::raw(self).classify();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_bits(self) -> u64 {
                return Self::raw(self).to_bits();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_bits(bits: u64) -> Self {
                return ShareItems::result_or_panic(f64::from_bits(bits));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return ShareItems::result_or_panic(f64::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return ShareItems::result_or_panic(f64::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return ShareItems::result_or_panic(f64::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn floor(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).floor());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_floor(self) -> Option<Self> {
                return match Some(Self::raw(self).floor()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ceil(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).ceil());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ceil(self) -> Option<Self> {
                return match Some(Self::raw(self).ceil()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn round(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).round());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_round(self) -> Option<Self> {
                return match Some(Self::raw(self).round()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn round_ties_even(self) -> Self {
                return ShareItems::result_or_panic(
                    Self::raw(self).round_ties_even(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_round_ties_even(self) -> Option<Self> {
                return match Some(Self::raw(self).round_ties_even()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn trunc(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).trunc());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_trunc(self) -> Option<Self> {
                return match Some(Self::raw(self).trunc()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn fract(self) -> Self {
                return ShareItems::result_or_panic(Self::raw(self).fract());
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_fract(self) -> Option<Self> {
                return match Some(Self::raw(self).fract()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn mul_add(
                self,
                a: Self,
                b: Self,
            ) -> Self {
                return ShareItems::result_or_panic(
                    Self::raw(self).mul_add(Self::raw(a), Self::raw(b)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_mul_add(
                self,
                a: Self,
                b: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).mul_add(Self::raw(a), Self::raw(b)),
                ) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
        }
        impl Share {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Share
            where
                T: typekin::facet::Make<Share, Token>,
            {
                return <T as typekin::facet::Make<Share, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Share, f64>
            where
                T: typekin::facet::TryMake<Share, Token, Rejection = f64>,
            {
                return <T as typekin::facet::TryMake<Share, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f64 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r && r < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r && r < 9223372036854775808.0 {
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
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as f64 == r && r < 18446744073709551616.0 {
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
                return if t as f64 == r
                    && r < 340282366920938463463374607431768211456.0
                {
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
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as f64 == r && r < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let r = Self::raw(self);
                let t = r as i128;
                return if t as f64 == r
                    && r < 170141183460469231731687303715884105728.0
                {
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
                return if t as f64 == r || r.is_nan() {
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
            pub const fn make_clamped(raw: f64) -> Self {
                let raw = if raw < 0.0 {
                    0.0
                }
                else if raw > 1.0 {
                    1.0
                }
                else {
                    raw
                };
                if raw.is_nan() {
                    core::panic!("Share: value not in 0.0..=1.0")
                }
                if cfg!(debug_assertions) && !ShareItems::is_valid(raw) {
                    core::panic!("Share: value not in 0.0..=1.0")
                }
                return Self(raw);
            }
            #[inline(always)]
            pub const fn try_make(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
        }
        impl ShareItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: f64) -> bool {
                return value >= 0.0 && value <= 1.0;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: f64) -> Share {
                return if it >= 0.0 && it <= 1.0 {
                    Share(it)
                }
                else {
                    core::panic!("Share: value not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: f64) -> Share {
                return if value >= 0.0 && value <= 1.0 {
                    Share(value)
                }
                else {
                    core::panic!("Share: operation result not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: f64) -> Option<Share> {
                return if value >= 0.0 && value <= 1.0 {
                    Some(Share(value))
                }
                else {
                    None
                };
            }
        }
        impl typekin::proof::FloatKin for Share {
            const DOMAIN: typekin::proof::FloatDomain<Self> = {
                let domain = typekin::proof::FloatDomain::new(
                    typekin::proof::FloatKind::F64,
                )
                .with_form(typekin::proof::FloatForm::f64(
                    &[typekin::proof::FloatInterval::f64(0.0, 1.0)],
                    typekin::proof::FloatFlags::ZEROS,
                ))
                .with_extremes(Self(0.0), Self(1.0))
                .with_domain_dsl("0.0..=1.0")
                .with_declaration(2009848546910293533u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<f64> for Share {
            #[inline(always)]
            fn as_ref(&self) -> &f64 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Share {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <f64 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value >= 0.0 && value <= 1.0 {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Share> for f64 {
            #[inline(always)]
            fn from(value: Share) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Share> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        impl TryFrom<Share> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Share> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Share> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Share> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<Share> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl TryFrom<Share> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl TryFrom<Share> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Share> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<Share> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<Share> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i64(value);
            }
        }
        impl TryFrom<Share> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i128(value);
            }
        }
        impl TryFrom<Share> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for Share {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Share").field(&self.0).finish();
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Share {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Share {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Share {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Share {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Share {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Share {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Share {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Share {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Share {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Share {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl core::ops::Neg for Share {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::neg(self);
            }
        }
        impl PartialEq<f64> for Share
        where
            f64: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::facet::Seal<Share, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
        impl PartialOrd<f64> for Share
        where
            f64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::facet::Seal<Share, Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    < <f64 as typekin::facet::Seal<Share, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    <= <f64 as typekin::facet::Seal<Share, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    > <f64 as typekin::facet::Seal<Share, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    >= <f64 as typekin::facet::Seal<Share, Token>>::conversion(
                        *rhs,
                    );
            }
        }
        #[cfg(not(any(target_arch = "aarch64", target_arch = "arm")))]
        impl PartialOrd<f64> for Share
        where
            f64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
        impl PartialOrd for Share {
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
        impl core::fmt::LowerExp for Share {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Share {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl core::iter::Sum for Share {
            #[inline(always)]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return ShareItems::result_or_panic(raw);
            }
        }
        impl<'item> core::iter::Sum<&'item Share> for Share {
            #[inline(always)]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return ShareItems::result_or_panic(raw);
            }
        }
        impl core::iter::Product for Share {
            #[inline(always)]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return ShareItems::result_or_panic(raw);
            }
        }
        impl<'item> core::iter::Product<&'item Share> for Share {
            #[inline(always)]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return ShareItems::result_or_panic(raw);
            }
        }
        impl typekin::facet::Typekin for Share {
            type Raw = f64;
            type Error = f64;
            type Conversions = typekin::facet::conversions::F64;
            const FAILURE_VALUE: &'static str = "Share: value not in 0.0..=1.0";
            const FAILURE_RESULT: &'static str =
                "Share: operation result not in 0.0..=1.0";
            const FAILURE_MAP: &'static str =
                "Share: map result not in 0.0..=1.0";
            const FAILURE_OVERFLOW: &'static str = "Share: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Share: division by zero";
            const FAILURE_SYNTAX: &'static str = "Share: text not an f64";
            #[inline(always)]
            fn try_construct(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> f64 {
                return self.0;
            }
        }
        impl typekin::facet::CoreFloat for Share {
            #[doc = " Always `false`: no value in the type's domain is NaN."]
            #[inline(always)]
            fn is_nan(self) -> bool {
                return false;
            }
            #[doc = " Always `true`: every value in the type's domain is finite."]
            #[inline(always)]
            fn is_finite(self) -> bool {
                return true;
            }
            #[doc = " Always `false`: no value in the type's domain is infinite."]
            #[inline(always)]
            fn is_infinite(self) -> bool {
                return false;
            }
            #[inline(always)]
            fn abs(self) -> Self {
                return Self(Self::raw(self).abs());
            }
            #[inline(always)]
            fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreFloatUnordered for Share {
            #[inline(always)]
            fn min(
                self,
                that: Self,
            ) -> Self {
                return Self(Self::raw(self).min(Self::raw(that)));
            }
            #[inline(always)]
            fn checked_min(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).min(Self::raw(that))) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[inline(always)]
            fn max(
                self,
                that: Self,
            ) -> Self {
                return Self(Self::raw(self).max(Self::raw(that)));
            }
            #[inline(always)]
            fn checked_max(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).max(Self::raw(that))) {
                    Some(value) => ShareItems::make(value),
                    None => None,
                };
            }
            #[inline(always)]
            #[track_caller]
            fn clamp(
                self,
                min: Self,
                max: Self,
            ) -> Self {
                return Self(
                    Self::raw(self).clamp(Self::raw(min), Self::raw(max)),
                );
            }
        }
        impl typekin::facet::TypekinCore for Share {
            type Operations = typekin::facet::ValidatedFloatStdOps;
        }
        impl typekin::facet::Aspects for Share {
            type Arith = typekin::facet::Float;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Share {
            type Operations = typekin::facet::CheckedFloatOps;
        }
    };
}
#[allow(unused_imports)]
use share::Share;
#[allow(unused_imports)]
use share::share;

#[doc(hidden)]
mod tag {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub(super) struct Tag(String);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub(super) struct TagLiteral(&'static str);

    #[doc(hidden)]
    pub struct TagItems;

    #[doc = " A compile-time checked [`Tag`] literal."]
    #[allow(unused_macros)]
    macro_rules! tag {
        (const $value: expr) => {{
            let value = Tag::__TYPEKIN.literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let proof = match Tag::__TYPEKIN.literal($value) {
                            ::core::option::Option::Some(proof @ _) => proof,
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "Tag: literal rejected by len: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        proof
                    }
                },
            );
            const _: () = ::core::assert!(
                <Tag as ::typekin::proof::TextKin>::DOMAIN.declaration()
                    == 14044575622528162972u64
            );
            value
        }};
        ($value: expr) => {{
            const _: () = {
                {
                    #[allow(clippy::redundant_pattern)]
                    let proof = match Tag::__TYPEKIN.literal($value) {
                        ::core::option::Option::Some(proof @ _) => proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Tag: literal rejected by len: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    proof
                };
            };
            let value = Tag::__TYPEKIN.literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let proof = match Tag::__TYPEKIN.literal($value) {
                            ::core::option::Option::Some(proof @ _) => proof,
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "Tag: literal rejected by len: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        proof
                    }
                },
            );
            const _: () = ::core::assert!(
                <Tag as ::typekin::proof::TextKin>::DOMAIN.declaration()
                    == 14044575622528162972u64
            );
            value
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use tag;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl TagItems {
            #[inline]
            fn check_from(
                value: &str,
                base: usize,
            ) -> Result<(), ()> {
                return if 1u64 <= value.len() as u64
                    && value.len() as u64 <= 8u64
                {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[inline]
            fn check(value: &str) -> Result<(), ()> {
                return TagItems::check_from(value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                1u64 <= value.len() as u64 && value.len() as u64 <= 8u64
            }
        }
        impl Tag {
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return match TagItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match TagItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Result<Self, ()>
            where
                F: FnOnce(&mut String),
            {
                let mut value = self.0;
                function(&mut value);
                return Self::try_make(value);
            }
            #[must_use]
            #[inline(always)]
            pub fn into_inner(self) -> String {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl Tag {
            #[must_use]
            #[inline(always)]
            pub const fn as_str(&self) -> &str {
                return self.0.as_str();
            }
            #[must_use]
            #[inline(always)]
            pub const fn as_bytes(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.as_str().len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.as_str().is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl typekin::facet::Typekin for Tag {
            type Raw = String;
            type Error = ();
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str = "Tag: value rejected by len";
            const FAILURE_RESULT: &'static str =
                "Tag: operation result rejected by len";
            const FAILURE_MAP: &'static str = "Tag: map result rejected by len";
            const FAILURE_OVERFLOW: &'static str = "Tag: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Tag: division by zero";
            const FAILURE_SYNTAX: &'static str = "Tag: text not ";
            #[inline(always)]
            fn try_construct(it: String) -> Result<Self, ()> {
                let value = it;
                return match TagItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> String {
                return self.0;
            }
        }
        impl typekin::facet::Text for Tag {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl typekin::facet::TextString for Tag {
            #[inline(always)]
            fn as_string(&self) -> &String {
                return &self.0;
            }
        }
        impl typekin::facet::TextEdit for Tag {
            #[inline(always)]
            fn try_push(
                self,
                character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push(character);
                return match TagItems::check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push_str(text);
                return match TagItems::check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::ops::Add<&str> for Tag {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match {
                    let mut value = self.0;
                    let base = value.len();
                    value.push_str(text);
                    match TagItems::check_from(value.as_str(), base) {
                        Ok(()) => Ok(Self(value)),
                        Err(error) => Err(error),
                    }
                } {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "Tag: text addition result rejected by len"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for Tag {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for Tag {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for Tag {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for Tag {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for Tag {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Tag")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Tag {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), state);
            }
        }
        impl PartialEq<str> for Tag {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for Tag {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
            }
        }
        impl From<Tag> for String {
            #[inline(always)]
            fn from(value: Tag) -> Self {
                return value.into_inner();
            }
        }
        impl core::str::FromStr for Tag {
            type Err = ();
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, ()> {
                return match TagItems::check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for Tag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match TagItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for Tag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match TagItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::fmt::Display for Tag {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl typekin::proof::TextKin for Tag {
            const DOMAIN: typekin::proof::TextDomain<Self> = unsafe {
                typekin::proof::TextDomain::<Tag>::new(
                    typekin::proof::TextOwner::String,
                )
                .with_length(1u64, 8u64)
                .with_domain_dsl("len = 1..=8")
                .with_declaration(14044575622528162972u64)
                .vouched()
            };
        }
        impl Tag {
            #[doc(hidden)]
            pub const __TYPEKIN: TagItems = TagItems;
        }
        impl TagItems {
            #[must_use]
            #[inline(always)]
            pub const fn literal(
                &self,
                value: &'static str,
            ) -> Option<TagLiteral> {
                return if 1u64 <= value.len() as u64
                    && value.len() as u64 <= 8u64
                {
                    Some(TagLiteral(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn literal_proven(
                &self,
                proof: TagLiteral,
            ) -> Tag {
                debug_assert!(
                    self::TagItems::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Tag(<String as From<&str>>::from(proof.0));
            }
        }
    };
}
#[allow(unused_imports)]
use tag::Tag;
#[allow(unused_imports)]
use tag::TagLiteral;
#[allow(unused_imports)]
use tag::tag;
const _: fn(Tag) -> String = Tag::into_inner;

#[doc(hidden)]
mod perm {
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
    #[repr(u8)]
    pub(super) enum Perm {
        Read = 0b001,
        Write = 0b010,
        Exec = 0b100,
    }
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
        ::core::marker::Copy,
    )]
    #[repr(transparent)]
    pub(super) struct PermValue(u8);

    #[doc(hidden)]
    pub struct PermValueItems;

    #[doc(hidden)]
    pub struct PermItems;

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
        use typekin::facet::FlagEnum as _;
        const KNOWN: u8 =
            0 as u8 | Perm::Read as u8 | Perm::Write as u8 | Perm::Exec as u8;
        typekin::facet::assert_layout::<PermValue, u8>();
        pub struct Token;

        impl typekin::facet::Seal<PermValue, Token> for Perm {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return Perm::raw(self);
            }
        }
        impl typekin::facet::Bit<PermValue, Token> for Perm {}
        impl typekin::facet::TryMake<PermValue, Token> for Perm {
            type Rejection = u8;
            #[inline(always)]
            fn try_make(self) -> Result<PermValue, u8> {
                return<PermValue as typekin::facet::Typekin> ::try_construct(<Self as typekin::facet::Seal<PermValue, Token> > ::conversion(self),);
            }
        }
        impl typekin::facet::Make<PermValue, Token> for Perm {}
        impl typekin::facet::Grant<(Token, Self)> for PermValue {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for PermValue {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<PermValue> for PermValue {}
        impl typekin::facet::BitSlots<PermValue, Token> for PermValue {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<PermValue> for Perm {}
        impl BitRhs<PermValue> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for PermValue
        where
            T: typekin::facet::Bit<PermValue, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl PermValue {
            pub const BITS: u32 = u8::BITS;
        }
        impl PermValue {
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
                return PermValueItems::result_or_panic(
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
                return PermValueItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return PermValueItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return PermValueItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return PermValueItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return PermValueItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return PermValueItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return PermValueItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return PermValueItems::result_or_panic(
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
                return PermValueItems::result_or_panic(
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
                    Some(value) => PermValueItems::make(value),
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
                return PermValueItems::result_or_panic(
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
                    Some(value) => PermValueItems::make(value),
                    None => None,
                };
            }
        }
        impl PermValue {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> PermValue
            where
                T: typekin::facet::Make<PermValue, Token>,
            {
                return <T as typekin::facet::Make<PermValue, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<PermValue, u8>
            where
                T: typekin::facet::TryMake<PermValue, Token, Rejection = u8>,
            {
                return<T as typekin::facet::TryMake<PermValue, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u8) -> PermValue {
                return PermValueItems::or_panic(it);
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
                return Ok(PermValueItems::or_panic(it));
            }
        }
        impl PermValueItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u8) -> PermValue {
                return PermValue(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: u8) -> PermValue {
                return PermValue(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u8) -> Option<PermValue> {
                return Some(PermValue(value));
            }
        }
        impl PermValue {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for PermValue {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_table(&[true; 256])
                    .with_extremes(Self(u8::MIN), Self(u8::MAX))
                    .with_domain_dsl("_")
                    .with_declaration(5506781018415847341u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u8> for PermValue {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl From<PermValue> for usize {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for isize {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for u8 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for u16 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for u32 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for u64 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for u128 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for i16 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for i32 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for i64 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PermValue> for i128 {
            #[inline(always)]
            fn from(value: PermValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<PermValue> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: PermValue) -> Result<Self, Self::Error> {
                return <PermValue>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("PermValue").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for PermValue {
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
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for PermValue {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for PermValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for PermValue {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for PermValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for PermValue {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for PermValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for PermValue {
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
        impl core::ops::ShlAssign<u32> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for PermValue {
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
        impl core::ops::ShrAssign<u32> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::fmt::Binary for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for PermValue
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
                    <u8 as typekin::facet::Seal<PermValue, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for PermValue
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
        impl typekin::facet::Typekin for PermValue {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::Targets<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                false,
                false,
            >;
            const FAILURE_VALUE: &'static str = "PermValue: value rejected";
            const FAILURE_RESULT: &'static str =
                "PermValue: operation result rejected";
            const FAILURE_MAP: &'static str = "PermValue: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "PermValue: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "PermValue: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "PermValue: text not Perm names and hex bits";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return Ok(PermValueItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for PermValue {
            #[inline(always)]
            fn construct(it: u8) -> Self {
                return PermValueItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for PermValue {
            type Operations = typekin::facet::UnsignedBitOps;
        }
        impl typekin::facet::Aspects for PermValue {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for PermValue {
            type Operations = typekin::facet::ShiftOps;
        }
        impl PermValue {
            #[allow(non_upper_case_globals)]
            pub const Read: Self = PermValueItems::or_panic(Perm::Read as u8);
            #[allow(non_upper_case_globals)]
            pub const Write: Self = PermValueItems::or_panic(Perm::Write as u8);
            #[allow(non_upper_case_globals)]
            pub const Exec: Self = PermValueItems::or_panic(Perm::Exec as u8);
            #[must_use]
            #[inline(always)]
            pub const fn bits(self) -> u8 {
                return PermValue::raw(self);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u8) -> Self {
                return PermValueItems::or_panic(bits);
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
            pub const fn known_bits(self) -> u8 {
                return self.bits() & KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn unknown_bits(self) -> u8 {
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
            pub const fn from_bits(bits: u8) -> Option<Self> {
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
            pub const fn from_bits_truncate(bits: u8) -> Self {
                return Self::from_bits_retain(bits & KNOWN);
            }
            #[inline(always)]
            pub const fn into_flag(self) -> Result<Perm, Self> {
                let items = Perm::items();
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
        impl From<Perm> for PermValue {
            #[inline(always)]
            fn from(flag: Perm) -> Self {
                return flag.into_value();
            }
        }
        impl core::ops::Not for PermValue {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.complemented();
            }
        }
        impl Perm {
            #[must_use]
            #[inline(always)]
            pub const fn name(self) -> &'static str {
                return match self {
                    Perm::Read => "Read",
                    Perm::Write => "Write",
                    Perm::Exec => "Exec",
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn items() -> &'static [Self] {
                const ITEMS: &'static [Perm] = &[
                    Perm::Read,
                    Perm::Write,
                    Perm::Exec,
                ];
                return ITEMS;
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_value(self) -> PermValue {
                return PermValue::from_bits_retain(self.raw());
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> PermValue {
                return PermValue::from_bits_retain(KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                that: Self,
            ) -> PermValue {
                return self.into_value().inserted(that.into_value());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u8) -> PermValue {
                return PermValue::from_bits_retain(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> PermValue {
                return PermValue::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> PermValue {
                return PermValue::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(bits: u8) -> Option<PermValue> {
                return PermValue::from_bits(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(bits: u8) -> PermValue {
                return PermValue::from_bits_truncate(bits);
            }
        }
        impl core::fmt::Display for Perm {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.name(), f);
            }
        }
        impl<T> core::ops::BitAnd<T> for Perm
        where
            T: typekin::facet::Bit<PermValue, FlagToken>
                + typekin::facet::Seal<PermValue, FlagToken>,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs =  <T as typekin::facet::Seal<PermValue, FlagToken> > ::conversion(rhs);
                return PermValue::from_bits_retain(self.raw() & rhs);
            }
        }
        impl<T> core::ops::BitOr<T> for Perm
        where
            T: typekin::facet::Bit<PermValue, FlagToken>
                + typekin::facet::Seal<PermValue, FlagToken>,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs =  <T as typekin::facet::Seal<PermValue, FlagToken> > ::conversion(rhs);
                return PermValue::from_bits_retain(self.raw() | rhs);
            }
        }
        impl<T> core::ops::BitXor<T> for Perm
        where
            T: typekin::facet::Bit<PermValue, FlagToken>
                + typekin::facet::Seal<PermValue, FlagToken>,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs =  <T as typekin::facet::Seal<PermValue, FlagToken> > ::conversion(rhs);
                return PermValue::from_bits_retain(self.raw() ^ rhs);
            }
        }
        impl core::ops::Shl<u32> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() << rhs;
            }
        }
        impl core::ops::Shr<u32> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() >> rhs;
            }
        }
        impl PartialEq<PermValue> for Perm {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PermValue,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialEq<Perm> for PermValue {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Perm,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialOrd<PermValue> for Perm {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PermValue,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&rhs.raw());
            }
        }
        impl core::ops::Not for Perm {
            type Output = PermValue;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        impl typekin::facet::FlagEnum for Perm {
            type Value = PermValue;
            #[inline(always)]
            fn name(self) -> &'static str {
                return Self::name(self);
            }
            #[inline(always)]
            fn items() -> &'static [Self] {
                return Self::items();
            }
            #[inline(always)]
            fn from_name(name: &str) -> Option<Self> {
                return match name {
                    "Read" => Some(Perm::Read),
                    "Write" => Some(Perm::Write),
                    "Exec" => Some(Perm::Exec),
                    _ => None,
                };
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return Self::raw(self);
            }
            const FAILURE_FLAG_NAME: &'static str = "Perm: unknown flag name";
            const FAILURE_FLAG_VALUE: &'static str = "Perm: unknown flag value";
        }
        impl typekin::facet::FlagEnumNonConst for Perm {}
        impl typekin::facet::FlagSet for PermValue {
            type Flag = Perm;
            const ALL: u8 = KNOWN;
        }
        impl typekin::facet::FlagSetNonConst for PermValue {}
        pub struct FlagToken;

        impl typekin::facet::Seal<PermValue, FlagToken> for Perm {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return Perm::raw(self);
            }
        }
        impl typekin::facet::Bit<PermValue, FlagToken> for Perm {}
        impl typekin::facet::Seal<PermValue, FlagToken> for PermValue {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return PermValue::raw(self);
            }
        }
        impl typekin::facet::Bit<PermValue, FlagToken> for PermValue {}
        impl core::fmt::Display for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return typekin::facet::flags::format::<Perm>(
                    self.bits(),
                    formatter,
                );
            }
        }
        impl core::str::FromStr for Perm {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(source).ok_or(());
            }
        }
        impl core::str::FromStr for PermValue {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let bits = match typekin::facet::flags::parse::<Perm>(source) {
                    Ok(bits) => bits,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(bits));
            }
        }
    };
}
#[allow(unused_imports)]
use perm::Perm;
#[allow(unused_imports)]
use perm::PermValue;

#[doc(hidden)]
mod frame {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub(super) struct Frame(u8);

    #[doc = " The field values of [`Frame`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
    )]
    pub(super) struct FrameValues {
        pub(crate) on: bool,
    }
    #[doc(hidden)]
    pub struct FrameItems;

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
        typekin::facet::assert_layout::<Frame, u8>();
        pub struct Token;

        impl Frame {
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return if FrameItems::fields_valid(it) {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
        }
        impl FrameItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return FrameItems::fields_valid(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Frame {
                return if FrameItems::fields_valid(it) {
                    Frame(it)
                }
                else {
                    core::panic!(
                        "Frame: value has unclaimed bits set or an invalid field"
                    )
                };
            }
        }
        impl typekin::proof::IntKin for Frame {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 1),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = FrameItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_domain_dsl("#[bit(0)] on: bool")
                    .with_declaration(12835024685248607683u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::hash::Hash for Frame {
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
        impl typekin::facet::Typekin for Frame {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str =
                "Frame: value has unclaimed bits set or an invalid field";
            const FAILURE_RESULT: &'static str = "Frame: operation result has unclaimed bits set or an invalid field";
            const FAILURE_MAP: &'static str =
                "Frame: map result has unclaimed bits set or an invalid field";
            const FAILURE_OVERFLOW: &'static str = "Frame: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Frame: division by zero";
            const FAILURE_SYNTAX: &'static str = "Frame: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return if FrameItems::fields_valid(it) {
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
        impl FrameItems {
            #[must_use]
            #[inline(always)]
            const fn fields_valid(raw: u8) -> bool {
                if raw & 0xfe != 0 {
                    return false;
                }
                return true;
            }
        }
        impl Frame {
            #[must_use]
            #[inline(always)]
            pub const fn make(values: FrameValues) -> Self {
                let raw: u8 = (values.on as u8) << 0;
                debug_assert!(
                    self::FrameItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(raw);
            }
            #[must_use]
            #[inline(always)]
            pub const fn fields(self) -> FrameValues {
                return FrameValues { on: Self::on(self) };
            }
            #[must_use]
            #[inline(always)]
            pub(crate) const fn on(self) -> bool {
                let raw: u8 = self.0;
                return raw >> 0 & 1 != 0;
            }
            #[must_use]
            #[inline(always)]
            pub(crate) const fn with_on(
                self,
                on: bool,
            ) -> Self {
                let raw: u8 = self.0 & 0xfe | (on as u8) << 0;
                debug_assert!(
                    self::FrameItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(raw);
            }
        }
        impl core::fmt::Debug for Frame {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_struct("Frame")
                    .field("on", &Self::on(*self))
                    .finish();
            }
        }
    };
}
#[allow(unused_imports)]
use frame::Frame;
#[allow(unused_imports)]
use frame::FrameValues;

/// Any typekin type from its raw value, through the facet crate alone.
fn parse<T: Nominal<Raw = u16>>(text: &str) -> Option<T> {
    let raw = text.parse().ok()?;
    return T::try_construct(raw).ok();
}

/// `IntoU64` is available when the type's conversion descriptor
/// selects `u64` and the ordinary `Into<u64>` conversion exists.
fn widen<T: IntoU64>(value: T) -> u64 {
    return value.into_u64();
}

/// One more, where the type allows it.
fn retry_once_more<T: Limit<Raw = u8>>(it: T) -> Option<T> {
    return it.try_map(|raw| raw + 1).ok();
}

/// The flags of any bitflag value, by name.
fn names<V: FlagSetNonConst>(value: V) -> Vec<&'static str> {
    return value.iter_names().map(|(name, _)| name).collect();
}

fn main() {
    let http: Port = parse("80").unwrap();
    let rejected = parse::<Port>("0");
    // `Construct` exists only where every raw value is valid.
    let count = Count::construct(3);
    let retries: Retries = "9".parse().unwrap();
    let ticket = Ticket::FIRST;

    assert_eq!(http.raw(), 80);
    assert!(rejected.is_none());
    assert_eq!(Port::FAILURE_VALUE, "Port: value not in 1..=1023");
    assert_eq!(retry_once_more(retries).map(Retries::raw), Some(10));
    assert!(retry_once_more(retries.map(|raw| raw + 1)).is_none());
    assert_eq!(count.count_ones(), 2);
    assert_eq!(widen(count), u64::from(count));
    assert_eq!(count.checked_add(2u32).map(Count::raw), Some(5));
    assert_eq!(count.try_into_u8(), Ok(3));
    assert_eq!(ticket.next().raw(), 2);
    assert_eq!(ticket.next().next().checked_next(), None);

    let share = Share::try_make(0.25).unwrap();
    assert_eq!(share.sqrt().raw(), 0.5);

    let tag = Tag::try_from_str("facet").unwrap().try_push('!').unwrap();
    assert_eq!((tag.as_str(), tag.len()), ("facet!", 6));
    assert!(tag.try_push_str(" too long").is_err());

    let perms = Perm::Read | Perm::Exec;
    assert_eq!(perms.to_string(), "Read | Exec");
    assert_eq!(names(perms.complemented()), ["Write"]);

    let frame = Frame::try_construct(1).unwrap();
    assert!(frame.on());
    assert!(Frame::try_construct(2).is_err());

    println!("port {}, count {}", http.raw(), count.raw());
}
