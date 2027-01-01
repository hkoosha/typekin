// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! `without = external` generates the methods and operators here. This also works
//! with `typekin`'s default features disabled, without `typekin-facet`.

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

#[doc(hidden)]
mod __my_u32_without_facet {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct MyU32WithoutFacet(u32);

    #[doc(hidden)]
    pub struct MyU32WithoutFacetItems;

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
        if !(size_of::<MyU32WithoutFacet>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyU32WithoutFacet>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_my_u32_without_facet(self) -> u32;
        }
        trait Make: Seal {
            #[inline(always)]
            fn make(self) -> MyU32WithoutFacet
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_my_u32_without_facet(self);
                return MyU32WithoutFacetItems::or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU32WithoutFacet, u32>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_my_u32_without_facet(self);
                return MyU32WithoutFacetItems::try_make_friend(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for MyU32WithoutFacet {
            #[inline(always)]
            fn conv_my_u32_without_facet(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl Seal for super::MyFriend {
            #[inline(always)]
            fn conv_my_u32_without_facet(self) -> u32 {
                return super::MyFriend::my_conv(self);
            }
        }
        impl Make for super::MyFriend {}
        impl Make for MyU32WithoutFacet {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_my_u32_without_facet(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u16 {}
        impl Seal for u32 {
            #[inline(always)]
            fn conv_my_u32_without_facet(self) -> u32 {
                return self as u32;
            }
        }
        impl Bit for u32 {}
        impl Make for u32 {}
        impl Math for u32 {}
        impl Rel for u32 {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_my_u32_without_facet(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Seal for usize {
            #[inline(always)]
            fn conv_my_u32_without_facet(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Make for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: MyU32WithoutFacet,
                rhs: Self,
            ) -> Self::Output;
        }
        impl MyU32WithoutFacet {
            pub const BITS: u32 = u32::BITS;
        }
        impl MyU32WithoutFacet {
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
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
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).to_be(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).to_le(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(value: Self) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(u32::from_be(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(u32::from_le(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    u32::from_ne_bytes(bytes),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    u32::from_be_bytes(bytes),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
                    u32::from_le_bytes(bytes),
                );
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return MyU32WithoutFacetItems::result_or_panic(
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                return MyU32WithoutFacetItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => MyU32WithoutFacetItems::make(value),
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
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
                return MyU32WithoutFacetItems::result_or_panic(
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (MyU32WithoutFacetItems::result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (
                    MyU32WithoutFacetItems::result_or_panic(value),
                    borrow,
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    MyU32WithoutFacetItems::result_or_panic(low),
                    MyU32WithoutFacetItems::result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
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
                    MyU32WithoutFacetItems::result_or_panic(low),
                    MyU32WithoutFacetItems::result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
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
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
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
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl MyU32WithoutFacet {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> MyU32WithoutFacet
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<MyU32WithoutFacet, u32>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> MyU32WithoutFacet {
                return MyU32WithoutFacetItems::or_panic(it);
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
            #[inline(always)]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u32>
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return Ok(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return Self(value);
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
                return Ok(MyU32WithoutFacetItems::or_panic(it));
            }
        }
        impl MyU32WithoutFacetItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> MyU32WithoutFacet {
                return MyU32WithoutFacet(it);
            }
            #[inline(always)]
            pub(self) fn try_make_friend(
                it: u32
            ) -> Result<MyU32WithoutFacet, u32> {
                return Ok(MyU32WithoutFacetItems::or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(
                value: u32
            ) -> MyU32WithoutFacet {
                return MyU32WithoutFacet(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u32) -> Option<MyU32WithoutFacet> {
                return Some(MyU32WithoutFacet(value));
            }
        }
        impl MyU32WithoutFacet {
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
        impl typekin::proof::IntKin for MyU32WithoutFacet {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_extremes(Self(u32::MIN), Self(u32::MAX))
                    .with_domain_dsl("_")
                    .with_declaration(38324425676587765u64);
        }
        impl AsRef<u32> for MyU32WithoutFacet {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU32WithoutFacet {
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
                return Ok(Self(value));
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<MyU32WithoutFacet> for usize {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<MyU32WithoutFacet> for isize {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_isize(value);
            }
        }
        impl From<MyU32WithoutFacet> for u32 {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_u32(value);
            }
        }
        impl From<MyU32WithoutFacet> for u64 {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_u64(value);
            }
        }
        impl From<MyU32WithoutFacet> for u128 {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_u128(value);
            }
        }
        impl From<MyU32WithoutFacet> for i64 {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_i64(value);
            }
        }
        impl From<MyU32WithoutFacet> for i128 {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_i128(value);
            }
        }
        impl From<MyU32WithoutFacet> for f64 {
            #[inline(always)]
            fn from(value: MyU32WithoutFacet) -> Self {
                return <MyU32WithoutFacet>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<MyU32WithoutFacet> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<MyU32WithoutFacet> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_isize(value);
            }
        }
        impl TryFrom<MyU32WithoutFacet> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_u8(value);
            }
        }
        impl TryFrom<MyU32WithoutFacet> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_u16(value);
            }
        }
        impl TryFrom<MyU32WithoutFacet> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_i8(value);
            }
        }
        impl TryFrom<MyU32WithoutFacet> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_i16(value);
            }
        }
        impl TryFrom<MyU32WithoutFacet> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_i32(value);
            }
        }
        impl TryFrom<MyU32WithoutFacet> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithoutFacet) -> Result<Self, Self::Error> {
                return <MyU32WithoutFacet>::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for MyU32WithoutFacet {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("MyU32WithoutFacet")
                    .field(&self.0)
                    .finish();
            }
        }
        impl core::hash::Hash for MyU32WithoutFacet {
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
        impl AddRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs + rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_add(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs + rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_add(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs - rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs - rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs * rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs * rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs / rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_div(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs / rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_div(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs % rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs % rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
            type Value = MyU32WithoutFacet;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU32WithoutFacetItems::make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitand(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs & rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
        }
        impl core::ops::BitAnd<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitand(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs & rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
        }
        impl core::ops::BitAnd<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitor(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs | rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
        }
        impl core::ops::BitOr<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitor(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs | rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
        }
        impl core::ops::BitOr<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitxor(
                lhs: MyU32WithoutFacet,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = MyU32WithoutFacet::raw(rhs);
                let value = lhs ^ rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
        }
        impl core::ops::BitXor<MyU32WithoutFacet> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyU32WithoutFacet,
            ) -> Self::Output {
                return <MyU32WithoutFacet as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<MyU32WithoutFacet> for MyU32WithoutFacet {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyU32WithoutFacet,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitxor(
                lhs: MyU32WithoutFacet,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutFacet::raw(lhs);
                let rhs = Seal::conv_my_u32_without_facet(rhs);
                let value = lhs ^ rhs;
                let value = MyU32WithoutFacetItems::or_panic(value);
                return value;
            }
        }
        impl core::ops::BitXor<u32> for MyU32WithoutFacet {
            type Output = MyU32WithoutFacet;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for MyU32WithoutFacet {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return MyU32WithoutFacetItems::or_panic(value);
            }
        }
        impl core::ops::ShlAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for MyU32WithoutFacet {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return MyU32WithoutFacetItems::or_panic(value);
            }
        }
        impl core::ops::ShrAssign<u32> for MyU32WithoutFacet {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for MyU32WithoutFacet {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return MyU32WithoutFacetItems::or_panic(value);
            }
        }
        impl core::fmt::Binary for MyU32WithoutFacet {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU32WithoutFacet {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU32WithoutFacet {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU32WithoutFacet {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for MyU32WithoutFacet
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_my_u32_without_facet(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for MyU32WithoutFacet
        where
            u32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_my_u32_without_facet(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as Seal>::conv_my_u32_without_facet(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as Seal>::conv_my_u32_without_facet(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as Seal>::conv_my_u32_without_facet(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as Seal>::conv_my_u32_without_facet(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __my_u32_without_facet::MyU32WithoutFacet;

#[derive(Copy, Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

const ONES: u32 = MyU32WithoutFacet::make(0b1101).count_ones();

fn main() {
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32WithoutFacet::of(lhs);
    let rhs = MyU32WithoutFacet::of(rhs);
    assert_eq!(ONES, 3);
    assert_eq!(MyU32WithoutFacet::of(MyFriend(3)), rhs);
    assert_eq!(lhs.checked_add(rhs).map(MyU32WithoutFacet::raw), Some(19));

    let range = (1..4)
        .map(MyU32WithoutFacet::make)
        .map(MyU32WithoutFacet::raw)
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
