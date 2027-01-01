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
        const_trait_impl
    )
)]

#[doc(hidden)]
mod __seq_point {
    #[repr(transparent)]
    #[doc = " `point - point` is generated and gives an offset; `point ± offset` keeps"]
    #[doc = " the point, an output of its own, so it is written by hand below."]
    pub(super) struct SeqPoint<D: Direction>(
        u32,
        core::marker::PhantomData<(
            fn(core::marker::PhantomData<D>) -> core::marker::PhantomData<D>,
            core::marker::PhantomData<D>,
        )>,
    );

    #[allow(dead_code)]
    trait MarkerTreeRoot {}
    #[allow(dead_code)]
    #[allow(private_bounds)]
    pub(super) trait Direction:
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
    pub(super) struct In;

    impl MarkerTreeRoot for In {}
    impl Direction for In {}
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
    pub(super) struct Out;

    impl MarkerTreeRoot for Out {}
    impl Direction for Out {}
    #[doc(hidden)]
    pub struct SeqPointItems<D: Direction>(
        core::marker::PhantomData<fn() -> (core::marker::PhantomData<D>,)>,
    );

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
    impl<D: Direction> Copy for SeqPoint<D> {}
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
    impl<D: Direction> Clone for SeqPoint<D> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = SeqPointItems::<D>::LAYOUT_ASSERT;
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
        impl<D: Direction> SeqPointItems<D> {
            const LAYOUT_ASSERT: () = {
                typekin::facet::assert_layout::<SeqPoint<D>, u32>();
            };
        }
        pub struct Token;

        impl<D: Direction> typekin::facet::Grant<(Token, Self)> for SeqPoint<D> {
            type Rights = typekin::facet::Rights<true, true, true, false, true>;
        }
        impl<D: Direction> typekin::facet::Grant<(Token, u16)> for SeqPoint<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: Direction> typekin::facet::Grant<(Token, u32)> for SeqPoint<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: Direction> typekin::facet::Grant<(Token, u8)> for SeqPoint<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> typekin::facet::Grant<(Token, usize)> for SeqPoint<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplySub<W, Token>
        {
        }
        impl<D: Direction> MathRhs<SeqPoint<D>> for SeqPoint<D> {}
        impl<D: Direction, T> typekin::facet::MathSlots<T, Token> for SeqPoint<D>
        where
            T: typekin::facet::Math<SeqPoint<D>, Token>,
        {
            type Add = typekin::facet::Disabled;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Disabled;
            type Div = typekin::facet::Disabled;
            type Rem = typekin::facet::Disabled;
        }
        impl<D: Direction> SeqPoint<D> {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> SeqPoint<D>
            where
                T: typekin::facet::Make<SeqPoint<D>, Token>,
            {
                return <T as typekin::facet::Make<SeqPoint<D>, Token>>::make(
                    it,
                );
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<SeqPoint<D>, u32>
            where
                T: typekin::facet::TryMake<SeqPoint<D>, Token, Rejection = u32>,
            {
                return<T as typekin::facet::TryMake<SeqPoint<D> , Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> SeqPoint<D> {
                return SeqPointItems::<D>::or_panic(it);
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
            #[must_use]
            #[inline(always)]
            pub const fn precedes(
                self,
                that: Self,
            ) -> bool {
                let lhs = Self::raw(self) as u32;
                let rhs = Self::raw(that) as u32;
                let difference = rhs.wrapping_sub(lhs);
                let half = (1 as u32) << u32::BITS - 1;
                return difference != 0 && difference < half;
            }
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(SeqPointItems::<D>::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u32) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("SeqPoint: value rejected")
                    }
                };
            }
        }
        impl<D: Direction> SeqPointItems<D> {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> SeqPoint<D> {
                return {
                    let () = SeqPointItems::<D>::LAYOUT_ASSERT;
                    SeqPoint::<D>(it, core::marker::PhantomData)
                };
            }
        }
        impl<D: Direction> typekin::proof::IntKin for SeqPoint<D> {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_extremes(
                        {
                            let () = SeqPointItems::<D>::LAYOUT_ASSERT;
                            Self(u32::MIN, core::marker::PhantomData)
                        },
                        {
                            let () = SeqPointItems::<D>::LAYOUT_ASSERT;
                            Self(u32::MAX, core::marker::PhantomData)
                        },
                    )
                    .with_domain_dsl("_");
        }
        impl<D: Direction> AsRef<u32> for SeqPoint<D> {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl<D: Direction> core::str::FromStr for SeqPoint<D> {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: Direction> From<SeqPoint<D>> for usize {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl<D: Direction> From<SeqPoint<D>> for isize {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for u32 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for u64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for u128 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for i64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for i128 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for f64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> TryFrom<SeqPoint<D>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> TryFrom<SeqPoint<D>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl<D: Direction> core::fmt::Debug for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("SeqPoint").field(&self.0).finish();
            }
        }
        impl<D: Direction> core::hash::Hash for SeqPoint<D> {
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
        impl<D: Direction> Eq for SeqPoint<D> {}
        impl<D: Direction, T: MathRhs<Self>> core::ops::Sub<T> for SeqPoint<D> {
            type Output = super::SeqOffset<D>;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<D: Direction> core::fmt::Binary for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::Octal for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::LowerHex for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::UpperHex for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::LowerExp for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::UpperExp for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl<D: Direction> PartialEq<SeqPoint<D>> for SeqPoint<D>
        where
            SeqPoint<D>: typekin::facet::Seal<SeqPoint<D>, Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &SeqPoint<D>,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <SeqPoint<D> as typekin::facet::Seal<
                    SeqPoint<D>,
                    Token,
                >>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl<D: Direction> typekin::facet::Typekin for SeqPoint<D> {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str = "SeqPoint: value rejected";
            const FAILURE_RESULT: &'static str =
                "SeqPoint: operation result rejected";
            const FAILURE_MAP: &'static str = "SeqPoint: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "SeqPoint: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "SeqPoint: division by zero";
            const FAILURE_SYNTAX: &'static str = "SeqPoint: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(SeqPointItems::<D>::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl<D: Direction> typekin::facet::Construct for SeqPoint<D> {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return SeqPointItems::<D>::or_panic(it);
            }
        }
        impl<D: Direction> typekin::facet::TypekinCore for SeqPoint<D> {
            type Operations = typekin::facet::CoreOps<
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
        pub struct Producer;

        impl<D: Direction> typekin::facet::Produce<SeqPoint<D>> for Producer {
            type Out = super::SeqOffset<D>;
            #[inline(always)]
            fn produce(raw: u32) -> Result<super::SeqOffset<D>, u32> {
                return Ok(<SeqPoint<D>>::into_offset(raw));
            }
        }
        impl<D: Direction> typekin::facet::Aspects for SeqPoint<D> {
            type Arith = typekin::facet::Wrapping;
            type Level = typekin::facet::Panics;
            type Produce = Producer;
        }
    };
}
#[allow(unused_imports)]
use __seq_point::Direction;
#[allow(unused_imports)]
use __seq_point::In;
#[allow(unused_imports)]
use __seq_point::Out;
#[allow(unused_imports)]
use __seq_point::SeqPoint;

#[doc(hidden)]
mod __seq_offset {
    #[repr(transparent)]
    pub(super) struct SeqOffset<D: super::Direction>(
        i32,
        core::marker::PhantomData<(
            fn(core::marker::PhantomData<D>) -> core::marker::PhantomData<D>,
            core::marker::PhantomData<D>,
        )>,
    );

    #[doc(hidden)]
    pub struct SeqOffsetItems<D: super::Direction>(
        core::marker::PhantomData<fn() -> (core::marker::PhantomData<D>,)>,
    );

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
    impl<D: super::Direction> Copy for SeqOffset<D> {}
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
    impl<D: super::Direction> Clone for SeqOffset<D> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = SeqOffsetItems::<D>::LAYOUT_ASSERT;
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
        impl<D: super::Direction> SeqOffsetItems<D> {
            const LAYOUT_ASSERT: () = {
                typekin::facet::assert_layout::<SeqOffset<D>, i32>();
            };
        }
        pub struct Token;

        impl<D: super::Direction> typekin::facet::Grant<(Token, Self)>
            for SeqOffset<D>
        {
            type Rights = typekin::facet::Rights<true, true, true, false, true>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, i16)> for SeqOffset<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, i32)> for SeqOffset<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, i8)> for SeqOffset<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: super::Direction> typekin::facet::Grant<(Token, isize)>
            for SeqOffset<D>
        {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, u16)> for SeqOffset<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, u8)> for SeqOffset<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: super::Direction> typekin::facet::Grant<(Token, usize)>
            for SeqOffset<D>
        {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
        {
        }
        impl<D: super::Direction> MathRhs<SeqOffset<D>> for SeqOffset<D> {}
        impl<D: super::Direction, T> typekin::facet::MathSlots<T, Token>
            for SeqOffset<D>
        where
            T: typekin::facet::Math<SeqOffset<D>, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Disabled;
            type Div = typekin::facet::Disabled;
            type Rem = typekin::facet::Disabled;
        }
        impl<D: super::Direction> SeqOffset<D> {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> SeqOffset<D>
            where
                T: typekin::facet::Make<SeqOffset<D>, Token>,
            {
                return <T as typekin::facet::Make<SeqOffset<D>, Token>>::make(
                    it,
                );
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<SeqOffset<D>, i32>
            where
                T: typekin::facet::TryMake<
                        SeqOffset<D>,
                        Token,
                        Rejection = i32,
                    >,
            {
                return<T as typekin::facet::TryMake<SeqOffset<D> , Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: i32) -> SeqOffset<D> {
                return SeqOffsetItems::<D>::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i32 {
                return self.0;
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
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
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
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as i32 == r { Ok(t) } else { Err(()) };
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
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as i32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as i32 == r && t < 2147483648.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: i32) -> Result<Self, i32> {
                return Ok(SeqOffsetItems::<D>::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: i32) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("SeqOffset: value rejected")
                    }
                };
            }
        }
        impl<D: super::Direction> SeqOffsetItems<D> {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: i32) -> SeqOffset<D> {
                return {
                    let () = SeqOffsetItems::<D>::LAYOUT_ASSERT;
                    SeqOffset::<D>(it, core::marker::PhantomData)
                };
            }
        }
        impl<D: super::Direction> typekin::proof::IntKin for SeqOffset<D> {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_signed(i32::BITS)
                    .with_extremes(
                        {
                            let () = SeqOffsetItems::<D>::LAYOUT_ASSERT;
                            Self(i32::MIN, core::marker::PhantomData)
                        },
                        {
                            let () = SeqOffsetItems::<D>::LAYOUT_ASSERT;
                            Self(i32::MAX, core::marker::PhantomData)
                        },
                    )
                    .with_domain_dsl("_");
        }
        impl<D: super::Direction> AsRef<i32> for SeqOffset<D> {
            #[inline(always)]
            fn as_ref(&self) -> &i32 {
                return &self.0;
            }
        }
        impl<D: super::Direction> core::str::FromStr for SeqOffset<D> {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: super::Direction> From<SeqOffset<D>> for isize {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqOffset<D>> for i32 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqOffset<D>> for i64 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqOffset<D>> for i128 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqOffset<D>> for f64 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqOffset<D>> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl<D: super::Direction> core::fmt::Debug for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("SeqOffset").field(&self.0).finish();
            }
        }
        impl<D: super::Direction> core::hash::Hash for SeqOffset<D> {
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
        impl<D: super::Direction> Eq for SeqOffset<D> {}
        impl<D: super::Direction, T: MathRhs<Self>> core::ops::Add<T> for SeqOffset<D> {
            type Output = Self;
            #[inline(always)]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<D: super::Direction, T: MathRhs<Self>> core::ops::AddAssign<T>
            for SeqOffset<D>
        {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<D: super::Direction, T: MathRhs<Self>> core::ops::Sub<T> for SeqOffset<D> {
            type Output = Self;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<D: super::Direction, T: MathRhs<Self>> core::ops::SubAssign<T>
            for SeqOffset<D>
        {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<D: super::Direction> core::ops::Neg for SeqOffset<D> {
            type Output = Self;
            #[inline(always)]
            fn neg(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::neg(self);
            }
        }
        impl<D: super::Direction> core::fmt::Binary for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::Octal for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::LowerHex for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::UpperHex for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::LowerExp for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::UpperExp for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> PartialEq<SeqOffset<D>> for SeqOffset<D>
        where
            SeqOffset<D>: typekin::facet::Seal<SeqOffset<D>, Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &SeqOffset<D>,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <SeqOffset<D> as typekin::facet::Seal<
                    SeqOffset<D>,
                    Token,
                >>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl<D: super::Direction> typekin::facet::Typekin for SeqOffset<D> {
            type Raw = i32;
            type Error = i32;
            type Conversions = typekin::facet::conversions::I32;
            const FAILURE_VALUE: &'static str = "SeqOffset: value rejected";
            const FAILURE_RESULT: &'static str =
                "SeqOffset: operation result rejected";
            const FAILURE_MAP: &'static str = "SeqOffset: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "SeqOffset: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "SeqOffset: division by zero";
            const FAILURE_SYNTAX: &'static str = "SeqOffset: text not an i32";
            #[inline(always)]
            fn try_construct(it: i32) -> Result<Self, i32> {
                return Ok(SeqOffsetItems::<D>::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> i32 {
                return self.0;
            }
        }
        impl<D: super::Direction> typekin::facet::Construct for SeqOffset<D> {
            #[inline(always)]
            fn construct(it: i32) -> Self {
                return SeqOffsetItems::<D>::or_panic(it);
            }
        }
        impl<D: super::Direction> typekin::facet::TypekinCore for SeqOffset<D> {
            type Operations = typekin::facet::CoreOps<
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
        impl<D: super::Direction> typekin::facet::Aspects for SeqOffset<D> {
            type Arith = typekin::facet::Wrapping;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl<D: super::Direction> typekin::facet::TypekinMath<Token> for SeqOffset<D> {
            type Operations = typekin::facet::MathOps<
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
            >;
        }
    };
}
#[allow(unused_imports)]
use __seq_offset::SeqOffset;

impl<D: Direction> SeqPoint<D> {
    /// The raw wrapped difference of two points, as an offset.
    #[inline(always)]
    const fn into_offset(difference: u32) -> SeqOffset<D> {
        return match SeqOffset::try_make(difference as i32) {
            Ok(value) => value,
            Err(_) => panic!("unvalidated sequence offset rejected"),
        };
    }
}

impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqPoint<D> {
    type Output = Self;

    #[inline(always)]
    fn add(
        self,
        offset: SeqOffset<D>,
    ) -> Self {
        return Self::make(self.raw().wrapping_add(offset.raw() as u32));
    }
}

impl<D: Direction> core::ops::Sub<SeqOffset<D>> for SeqPoint<D> {
    type Output = Self;

    #[inline(always)]
    fn sub(
        self,
        offset: SeqOffset<D>,
    ) -> Self {
        return Self::make(self.raw().wrapping_sub(offset.raw() as u32));
    }
}

struct ConnState {
    snd_nxt: SeqPoint<Out>,
    rcv_nxt: SeqPoint<In>,
    snd_una: SeqPoint<Out>,
}

impl ConnState {
    fn sent_but_not_acked(&self) -> SeqOffset<Out> {
        return self.snd_nxt - self.snd_una;
    }
}

fn sequence_arithmetic<D: Direction>() {
    let min = SeqPoint::<D>::make(u32::MIN);
    let max = SeqPoint::<D>::make(u32::MAX);
    let one = SeqOffset::<D>::make(1);
    let two = SeqOffset::<D>::make(2);
    let three = SeqOffset::<D>::make(3);

    assert!(max.precedes(min));
    assert!(!min.precedes(max));
    assert!(!min.precedes(min));
    // Half a sequence space has no defined serial ordering.
    let antipode = SeqPoint::<D>::make(1 << 31);
    assert!(!min.precedes(antipode));
    assert!(!antipode.precedes(min));

    assert_eq!(max + one, min);
    assert_eq!(one + two, three);
    assert_eq!(min - one, max);
    assert_eq!(two - three, SeqOffset::<D>::make(-1));
    assert_eq!(max - min, SeqOffset::<D>::make(-1));

    assert_eq!(size_of::<SeqPoint<D>>(), 4);
    assert_eq!(align_of::<SeqPoint<D>>(), align_of::<u32>());
    assert_eq!(size_of::<SeqOffset<D>>(), 4);
}

fn main() {
    sequence_arithmetic::<In>();
    sequence_arithmetic::<Out>();

    let mut conn = ConnState {
        snd_nxt: SeqPoint::make(7),
        rcv_nxt: SeqPoint::make(3),
        snd_una: SeqPoint::make(1),
    };
    let sent_but_not_acked: SeqOffset<Out> = conn.sent_but_not_acked();
    assert_eq!(sent_but_not_acked.raw(), 6);

    // Incoming progress cannot participate in the outgoing subtraction above.
    let received = SeqOffset::<In>::make(4);
    conn.rcv_nxt = conn.rcv_nxt + received;
    assert_eq!(conn.rcv_nxt.raw(), 7);
    assert_eq!(conn.sent_but_not_acked(), sent_but_not_acked);

    let acknowledged = SeqOffset::<Out>::make(2);
    conn.snd_una = conn.snd_una + acknowledged;
    assert_eq!(conn.sent_but_not_acked().raw(), 4);

    // Rejected by the types: point + point, offset + point, offset - point,
    // point<Out> + offset<In>, and conn.rcv_nxt - conn.snd_una.
    println!("TCP sequence spaces: 6 bytes in flight, 4 after acknowledgement");
}
