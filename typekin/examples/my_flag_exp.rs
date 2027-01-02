// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        derive_const
    )
)]

use typekin::prelude::*;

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
    #[allow(dead_code)]
    trait MarkerTreeRoot {}
    #[allow(dead_code)]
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
    #[allow(dead_code)]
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
    #[allow(dead_code)]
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
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
        ::core::marker::Copy,
    )]
    #[repr(transparent)]
    pub struct MyFlags(u128);

    #[doc(hidden)]
    pub struct MyFlagsItems;

    #[doc(hidden)]
    pub struct MyFlagItems;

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
        use typekin::facet::FlagEnum as _;
        const KNOWN: u128 = 0 as u128
            | MyFlag::Z as u128
            | MyFlag::A as u128
            | MyFlag::B as u128
            | MyFlag::C as u128;
        typekin::facet::assert_layout::<MyFlags, u128>();
        pub struct Token;

        impl typekin::facet::Seal<MyFlags, Token> for MyFlag {
            #[inline(always)]
            fn conversion(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl typekin::facet::Bit<MyFlags, Token> for MyFlag {}
        impl typekin::facet::TryMake<MyFlags, Token> for MyFlag {
            type Rejection = u128;
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                return <MyFlags as typekin::facet::Typekin>::try_construct(
                    <Self as typekin::facet::Seal<MyFlags, Token>>::conversion(
                        self,
                    ),
                );
            }
        }
        impl typekin::facet::Make<MyFlags, Token> for MyFlag {}
        impl typekin::facet::Grant<(Token, Self)> for MyFlags {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u128)> for MyFlags {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        impl typekin::facet::Grant<(Token, u16)> for MyFlags {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for MyFlags {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u64)> for MyFlags {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for MyFlags {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, usize)> for MyFlags {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<MyFlags> for MyFlags {}
        impl typekin::facet::BitSlots<MyFlags, Token> for MyFlags {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<MyFlags> for MyFlag {}
        impl BitRhs<MyFlags> for u128 {}
        impl<T> typekin::facet::BitSlots<T, Token> for MyFlags
        where
            T: typekin::facet::Bit<MyFlags, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl MyFlags {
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
                return MyFlagsItems::result_or_panic(Self::raw(self).isqrt());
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
                return MyFlagsItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return MyFlagsItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return MyFlagsItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return MyFlagsItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return MyFlagsItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return MyFlagsItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return MyFlagsItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return MyFlagsItems::result_or_panic(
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
                return MyFlagsItems::result_or_panic(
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
                return match if n >= u128::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => MyFlagsItems::make(value),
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
                return MyFlagsItems::result_or_panic(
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
                return match if n >= u128::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => MyFlagsItems::make(value),
                    None => None,
                };
            }
        }
        impl MyFlags {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> MyFlags
            where
                T: typekin::facet::Make<MyFlags, Token>,
            {
                return <T as typekin::facet::Make<MyFlags, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<MyFlags, u128>
            where
                T: typekin::facet::TryMake<MyFlags, Token, Rejection = u128>,
            {
                return<T as typekin::facet::TryMake<MyFlags, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u128) -> MyFlags {
                return MyFlagsItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u128 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as u128 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as u128 == r && t >= 0 {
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
                return if t as u128 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as u128 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as u128 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as u128 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u128 == r && t >= 0 {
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
                return if t as u128 == r && t >= 0 {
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
                return if t as u128 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as u128 == r && t >= 0 {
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
                return if t as u128 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: u128) -> Result<Self, u128> {
                return Ok(MyFlagsItems::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u128) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("MyFlags: value rejected")
                    }
                };
            }
        }
        impl MyFlagsItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u128) -> MyFlags {
                return MyFlags(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: u128) -> MyFlags {
                return MyFlags(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u128) -> Option<MyFlags> {
                return Some(MyFlags(value));
            }
        }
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
        impl typekin::proof::IntKin for MyFlags {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u128::BITS)
                    .with_extremes(Self(u128::MIN), Self(u128::MAX))
                    .with_domain_dsl("_");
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
                return value.raw() as Self;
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for MyFlags {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for MyFlags {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for MyFlags {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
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
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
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
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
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
            u128: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u128,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u128 as typekin::facet::Seal<MyFlags, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u128> for MyFlags
        where
            u128: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u128,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for MyFlags {
            type Raw = u128;
            type Error = u128;
            type Conversions = typekin::facet::conversions::U128;
            const FAILURE_VALUE: &'static str = "MyFlags: value rejected";
            const FAILURE_RESULT: &'static str =
                "MyFlags: operation result rejected";
            const FAILURE_MAP: &'static str = "MyFlags: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "MyFlags: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyFlags: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "MyFlags: text not MyFlag names and hex bits";
            #[inline(always)]
            fn try_construct(it: u128) -> Result<Self, u128> {
                return Ok(MyFlagsItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u128 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for MyFlags {
            #[inline(always)]
            fn construct(it: u128) -> Self {
                return MyFlagsItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for MyFlags {
            type Operations = typekin::facet::UnsignedBitOps;
        }
        impl typekin::facet::Aspects for MyFlags {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for MyFlags {
            type Operations = typekin::facet::ShiftOps;
        }
        impl MyFlags {
            #[allow(non_upper_case_globals)]
            pub const Z: Self = MyFlagsItems::or_panic(MyFlag::Z as u128);
            #[allow(non_upper_case_globals)]
            pub const A: Self = MyFlagsItems::or_panic(MyFlag::A as u128);
            #[allow(non_upper_case_globals)]
            pub const B: Self = MyFlagsItems::or_panic(MyFlag::B as u128);
            #[allow(non_upper_case_globals)]
            pub const C: Self = MyFlagsItems::or_panic(MyFlag::C as u128);
            #[must_use]
            #[inline(always)]
            pub const fn bits(self) -> u128 {
                return MyFlags::raw(self);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u128) -> Self {
                return MyFlagsItems::or_panic(bits);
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
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                that: Self,
            ) -> MyFlags {
                return self.into_value().inserted(that.into_value());
            }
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
        impl<T> core::ops::BitAnd<T> for MyFlag
        where
            T: typekin::facet::Bit<MyFlags, FlagToken>
                + typekin::facet::Seal<MyFlags, FlagToken>,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs =
                    <T as typekin::facet::Seal<MyFlags, FlagToken>>::conversion(
                        rhs,
                    );
                return MyFlags::from_bits_retain(self.raw() & rhs);
            }
        }
        impl<T> core::ops::BitOr<T> for MyFlag
        where
            T: typekin::facet::Bit<MyFlags, FlagToken>
                + typekin::facet::Seal<MyFlags, FlagToken>,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs =
                    <T as typekin::facet::Seal<MyFlags, FlagToken>>::conversion(
                        rhs,
                    );
                return MyFlags::from_bits_retain(self.raw() | rhs);
            }
        }
        impl<T> core::ops::BitXor<T> for MyFlag
        where
            T: typekin::facet::Bit<MyFlags, FlagToken>
                + typekin::facet::Seal<MyFlags, FlagToken>,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs =
                    <T as typekin::facet::Seal<MyFlags, FlagToken>>::conversion(
                        rhs,
                    );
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
        impl typekin::facet::FlagEnum for MyFlag {
            type Value = MyFlags;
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
                    "Z" => Some(MyFlag::Z),
                    "A" => Some(MyFlag::A),
                    "B" => Some(MyFlag::B),
                    "C" => Some(MyFlag::C),
                    _ => None,
                };
            }
            #[inline(always)]
            fn raw(self) -> u128 {
                return Self::raw(self);
            }
            const FAILURE_FLAG_NAME: &'static str = "MyFlag: unknown flag name";
            const FAILURE_FLAG_VALUE: &'static str =
                "MyFlag: unknown flag value";
        }
        impl typekin::facet::FlagEnumNonConst for MyFlag {}
        impl typekin::facet::FlagSet for MyFlags {
            type Flag = MyFlag;
            const ALL: u128 = KNOWN;
        }
        impl typekin::facet::FlagSetNonConst for MyFlags {}
        pub struct FlagToken;

        impl typekin::facet::Seal<MyFlags, FlagToken> for MyFlag {
            #[inline(always)]
            fn conversion(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl typekin::facet::Bit<MyFlags, FlagToken> for MyFlag {}
        impl typekin::facet::Seal<MyFlags, FlagToken> for MyFlags {
            #[inline(always)]
            fn conversion(self) -> u128 {
                return MyFlags::raw(self);
            }
        }
        impl typekin::facet::Bit<MyFlags, FlagToken> for MyFlags {}
        impl core::fmt::Display for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return typekin::facet::flags::format::<MyFlag>(
                    self.bits(),
                    formatter,
                );
            }
        }
        impl core::str::FromStr for MyFlag {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(source).ok_or(());
            }
        }
        impl core::str::FromStr for MyFlags {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let bits = match typekin::facet::flags::parse::<MyFlag>(source)
                {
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
pub use __my_flag::Disabled;
#[allow(unused_imports)]
pub use __my_flag::Enabled;
#[allow(unused_imports)]
pub use __my_flag::FlagState;
#[allow(unused_imports)]
pub use __my_flag::MyFlag;
#[allow(unused_imports)]
pub use __my_flag::MyFlags;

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
    println!("{:?}", (lhs & rhs) == (rhs & lhs));
    println!("{}", rhs & lhs);
    println!("{}", lhs & rhs);
    println!("{}", lhs);

    for x in MyFlag::iter() {
        println!("{}", x.name());
    }

    let v: MyFlags = MyFlag::C & MyFlag::B;
    println!("auto-conv: {:?}", v);
}
