// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
trait MakerSeal {}
#[allow(private_bounds)]
trait Direction:
    MakerSeal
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
    type Rev: Direction<Rev = Self>;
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
struct In;

impl MakerSeal for In {}
impl Direction for In {
    type Rev = Out;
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
struct Out;

impl MakerSeal for Out {}
impl Direction for Out {
    type Rev = In;
}

#[doc(hidden)]
mod __seq_point {
    #[repr(transparent)]
    #[doc = " `point - point` is generated and gives an offset; `point + offset` has"]
    #[doc = " another output, so it is written by hand below."]
    pub(super) struct SeqPoint<D: super::Direction>(
        u32,
        core::marker::PhantomData<(
            fn(core::marker::PhantomData<D>) -> core::marker::PhantomData<D>,
            core::marker::PhantomData<D>,
        )>,
    );

    #[doc(hidden)]
    pub struct SeqPointItems<D: super::Direction>(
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
    impl<D: super::Direction> Copy for SeqPoint<D> {}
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
    impl<D: super::Direction> Clone for SeqPoint<D> {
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
        impl<D: super::Direction> SeqPointItems<D> {
            const LAYOUT_ASSERT: () = {
                typekin::facet::assert_layout::<SeqPoint<D>, u32>();
            };
        }
        pub struct Token;

        impl<D: super::Direction> typekin::facet::Grant<(Token, Self)> for SeqPoint<D> {
            type Rights = typekin::facet::Rights<true, true, true, false, true>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, u16)> for SeqPoint<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, u32)> for SeqPoint<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl<D: super::Direction> typekin::facet::Grant<(Token, u8)> for SeqPoint<D> {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: super::Direction> typekin::facet::Grant<(Token, usize)>
            for SeqPoint<D>
        {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplySub<W, Token>
        {
        }
        impl<D: super::Direction> MathRhs<SeqPoint<D>> for SeqPoint<D> {}
        impl<D: super::Direction, T> typekin::facet::MathSlots<T, Token> for SeqPoint<D>
        where
            T: typekin::facet::Math<SeqPoint<D>, Token>,
        {
            type Add = typekin::facet::Disabled;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Disabled;
            type Div = typekin::facet::Disabled;
            type Rem = typekin::facet::Disabled;
        }
        impl<D: super::Direction> SeqPoint<D> {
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
            pub fn precedes(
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
        impl<D: super::Direction> SeqPointItems<D> {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> SeqPoint<D> {
                return {
                    let () = SeqPointItems::<D>::LAYOUT_ASSERT;
                    SeqPoint::<D>(it, core::marker::PhantomData)
                };
            }
        }
        impl<D: super::Direction> typekin::proof::IntKin for SeqPoint<D> {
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
        impl<D: super::Direction> AsRef<u32> for SeqPoint<D> {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl<D: super::Direction> core::str::FromStr for SeqPoint<D> {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: super::Direction> From<SeqPoint<D>> for usize {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl<D: super::Direction> From<SeqPoint<D>> for isize {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqPoint<D>> for u32 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqPoint<D>> for u64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqPoint<D>> for u128 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqPoint<D>> for i64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqPoint<D>> for i128 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        impl<D: super::Direction> From<SeqPoint<D>> for f64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl<D: super::Direction> TryFrom<SeqPoint<D>> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl<D: super::Direction> core::fmt::Debug for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("SeqPoint").field(&self.0).finish();
            }
        }
        impl<D: super::Direction> core::hash::Hash for SeqPoint<D> {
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
        impl<D: super::Direction> Eq for SeqPoint<D> {}
        impl<D: super::Direction, T: MathRhs<Self>> core::ops::Sub<T> for SeqPoint<D> {
            type Output = super::SeqOffset<D>;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<D: super::Direction> core::fmt::Binary for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::Octal for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::LowerHex for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::UpperHex for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::LowerExp for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> core::fmt::UpperExp for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl<D: super::Direction> PartialEq<SeqPoint<D>> for SeqPoint<D>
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
        impl<D: super::Direction> typekin::facet::Typekin for SeqPoint<D> {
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
        impl<D: super::Direction> typekin::facet::Construct for SeqPoint<D> {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return SeqPointItems::<D>::or_panic(it);
            }
        }
        impl<D: super::Direction> typekin::facet::TypekinCore for SeqPoint<D> {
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

        impl<D: super::Direction> typekin::facet::Produce<SeqPoint<D>> for Producer {
            type Out = super::SeqOffset<D>;
            #[inline(always)]
            fn produce(raw: u32) -> Result<super::SeqOffset<D>, u32> {
                return Ok(<SeqPoint<D>>::into_offset(raw));
            }
        }
        impl<D: super::Direction> typekin::facet::Aspects for SeqPoint<D> {
            type Arith = typekin::facet::Wrapping;
            type Level = typekin::facet::Panics;
            type Produce = Producer;
        }
    };
}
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

#[doc(hidden)]
mod __wrapping_counter {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub(super) struct WrappingCounter(u32);

    #[doc(hidden)]
    pub struct WrappingCounterItems;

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
        typekin::facet::assert_layout::<WrappingCounter, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for WrappingCounter {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for WrappingCounter {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for WrappingCounter {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        impl typekin::facet::Grant<(Token, u8)> for WrappingCounter {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::facet::Grant<(Token, usize)> for WrappingCounter {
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
        impl MathRhs<WrappingCounter> for WrappingCounter {}
        impl typekin::facet::MathSlots<WrappingCounter, Token> for WrappingCounter {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<WrappingCounter> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for WrappingCounter
        where
            T: typekin::facet::Math<WrappingCounter, Token>,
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
        impl BitRhs<WrappingCounter> for WrappingCounter {}
        impl typekin::facet::BitSlots<WrappingCounter, Token> for WrappingCounter {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<WrappingCounter> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for WrappingCounter
        where
            T: typekin::facet::Bit<WrappingCounter, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl WrappingCounter {
            pub const BITS: u32 = u32::BITS;
        }
        impl WrappingCounter {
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
        }
        impl WrappingCounter {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> WrappingCounter
            where
                T: typekin::facet::Make<WrappingCounter, Token>,
            {
                return<T as typekin::facet::Make<WrappingCounter, Token> > ::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<WrappingCounter, u32>
            where
                T: typekin::facet::TryMake<
                        WrappingCounter,
                        Token,
                        Rejection = u32,
                    >,
            {
                return <T as typekin::facet::TryMake<
                    WrappingCounter,
                    Token,
                >>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> WrappingCounter {
                return WrappingCounterItems::or_panic(it);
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
                return Ok(WrappingCounterItems::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u32) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("WrappingCounter: value rejected")
                    }
                };
            }
        }
        impl WrappingCounterItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> WrappingCounter {
                return WrappingCounter(it);
            }
        }
        impl WrappingCounter {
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
        impl typekin::proof::IntKin for WrappingCounter {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_extremes(Self(u32::MIN), Self(u32::MAX))
                    .with_domain_dsl("_");
        }
        impl AsRef<u32> for WrappingCounter {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for WrappingCounter {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<WrappingCounter> for usize {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<WrappingCounter> for isize {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<WrappingCounter> for u32 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<WrappingCounter> for u64 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<WrappingCounter> for u128 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<WrappingCounter> for i64 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<WrappingCounter> for i128 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<WrappingCounter> for f64 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<WrappingCounter> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<WrappingCounter> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<WrappingCounter> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<WrappingCounter> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<WrappingCounter> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<WrappingCounter> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<WrappingCounter> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<WrappingCounter> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("WrappingCounter")
                    .field(&self.0)
                    .finish();
            }
        }
        impl core::hash::Hash for WrappingCounter {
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
        impl<T: MathRhs<Self>> core::ops::Add<T> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for WrappingCounter {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for WrappingCounter {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for WrappingCounter {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for WrappingCounter {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for WrappingCounter {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for WrappingCounter {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for WrappingCounter {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for WrappingCounter {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerExp for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for WrappingCounter
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as typekin::facet::Seal<
                    WrappingCounter,
                    Token,
                >>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for WrappingCounter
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
        impl typekin::facet::Typekin for WrappingCounter {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str =
                "WrappingCounter: value rejected";
            const FAILURE_RESULT: &'static str =
                "WrappingCounter: operation result rejected";
            const FAILURE_MAP: &'static str =
                "WrappingCounter: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "WrappingCounter: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "WrappingCounter: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "WrappingCounter: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(WrappingCounterItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for WrappingCounter {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return WrappingCounterItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for WrappingCounter {
            type Operations = typekin::facet::CoreOps<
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
        impl typekin::facet::Aspects for WrappingCounter {
            type Arith = typekin::facet::Wrapping;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for WrappingCounter {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                false,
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
            >;
        }
    };
}
#[allow(unused_imports)]
use __wrapping_counter::WrappingCounter;

#[doc(hidden)]
mod __non_zero_serial {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..`, storage = `NonZeroU32`"]
    pub(super) struct NonZeroSerial(core::num::NonZeroU32);

    #[doc(hidden)]
    pub struct NonZeroSerialItems;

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
        typekin::facet::assert_layout::<NonZeroSerial, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for NonZeroSerial {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for NonZeroSerial {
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
        impl MathRhs<NonZeroSerial> for NonZeroSerial {}
        impl typekin::facet::MathSlots<NonZeroSerial, Token> for NonZeroSerial {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<NonZeroSerial> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for NonZeroSerial
        where
            T: typekin::facet::Math<NonZeroSerial, Token>,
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
        impl BitRhs<NonZeroSerial> for NonZeroSerial {}
        impl typekin::facet::BitSlots<NonZeroSerial, Token> for NonZeroSerial {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::Override;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<NonZeroSerial> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for NonZeroSerial
        where
            T: typekin::facet::Bit<NonZeroSerial, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::Override;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl NonZeroSerial {
            pub const BITS: u32 = u32::BITS;
        }
        impl NonZeroSerial {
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
        }
        impl NonZeroSerial {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> NonZeroSerial
            where
                T: typekin::facet::Make<NonZeroSerial, Token>,
            {
                return <T as typekin::facet::Make<NonZeroSerial, Token>>::make(
                    it,
                );
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<NonZeroSerial, u32>
            where
                T: typekin::facet::TryMake<
                        NonZeroSerial,
                        Token,
                        Rejection = u32,
                    >,
            {
                return<T as typekin::facet::TryMake<NonZeroSerial, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0.get();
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
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn make_clamped(raw: u32) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(
                    self::NonZeroSerialItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_f64_clamped(value: f64) -> Option<Self> {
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
                debug_assert!(
                    self::NonZeroSerialItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                }));
            }
            #[inline(always)]
            pub fn try_make(it: u32) -> Result<Self, u32> {
                if it >= 1 {
                    if let Some(value) = core::num::NonZeroU32::new(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl NonZeroSerialItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value >= 1;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u32) -> NonZeroSerial {
                if it >= 1 {
                    if let Some(value) = core::num::NonZeroU32::new(it) {
                        return NonZeroSerial(value);
                    }
                }
                core::panic!("NonZeroSerial: value not in 1..")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u32) -> NonZeroSerial {
                debug_assert!(
                    self::NonZeroSerialItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return NonZeroSerial(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(
                value: u32
            ) -> Option<NonZeroSerial> {
                return Some(NonZeroSerialItems::proven(value));
            }
        }
        impl NonZeroSerial {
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
        impl typekin::proof::IntKin for NonZeroSerial {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 4294967295),
                    ]))
                    .with_extremes(
                        Self(match core::num::NonZeroU32::new(1) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "NonZeroSerial: zero cannot be stored"
                                )
                            }
                        }),
                        Self(match core::num::NonZeroU32::new(u32::MAX) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "NonZeroSerial: zero cannot be stored"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("1..");
        }
        impl AsRef<u32> for NonZeroSerial {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return <&u32 as From<&core::num::NonZeroU32>>::from(&self.0);
            }
        }
        impl core::str::FromStr for NonZeroSerial {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value >= 1 {
                    if let Some(value) = core::num::NonZeroU32::new(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<NonZeroSerial> for usize {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<NonZeroSerial> for isize {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<NonZeroSerial> for u32 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<NonZeroSerial> for u64 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<NonZeroSerial> for u128 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<NonZeroSerial> for i64 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<NonZeroSerial> for i128 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<NonZeroSerial> for f64 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<NonZeroSerial> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<NonZeroSerial> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<NonZeroSerial> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<NonZeroSerial> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<NonZeroSerial> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<NonZeroSerial> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<NonZeroSerial> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<NonZeroSerial> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("NonZeroSerial")
                    .field(&self.0.get())
                    .finish();
            }
        }
        impl core::hash::Hash for NonZeroSerial {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0.get(), state);
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for NonZeroSerial {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for NonZeroSerial {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for NonZeroSerial {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for NonZeroSerial {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for NonZeroSerial {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for NonZeroSerial {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl typekin::facet::BitOrRhs<NonZeroSerial, Token> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(self);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs | rhs;
                let value = NonZeroSerialItems::proven(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                self,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(self);
                let rhs = NonZeroSerial::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => NonZeroSerialItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitOrRhs<u32, Token> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(self);
                let rhs =  < u32 as typekin::facet::Seal<NonZeroSerial, Token> > ::conversion(rhs);
                let value = lhs | rhs;
                let value = NonZeroSerialItems::proven(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(self);
                let rhs =  < u32 as typekin::facet::Seal<NonZeroSerial, Token> > ::conversion(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => NonZeroSerialItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for NonZeroSerial {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for NonZeroSerial {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for NonZeroSerial {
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
        impl core::ops::ShlAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for NonZeroSerial {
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
        impl core::ops::ShrAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for NonZeroSerial {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerExp for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for NonZeroSerial
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =  < u32 as typekin::facet::Seal<NonZeroSerial, Token> > ::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for NonZeroSerial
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
        impl typekin::facet::Typekin for NonZeroSerial {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str =
                "NonZeroSerial: value not in 1..";
            const FAILURE_RESULT: &'static str =
                "NonZeroSerial: operation result not in 1..";
            const FAILURE_MAP: &'static str =
                "NonZeroSerial: map result not in 1..";
            const FAILURE_OVERFLOW: &'static str =
                "NonZeroSerial: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "NonZeroSerial: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "NonZeroSerial: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                if it >= 1 {
                    if let Some(value) = core::num::NonZeroU32::new(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0.get();
            }
        }
        impl typekin::facet::CoreBits for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return NonZeroSerialItems::proven(Self::raw(self).isqrt());
            }
        }
        impl typekin::facet::CoreMath for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return NonZeroSerialItems::proven(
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
                    Some(value) => NonZeroSerialItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreSaturating for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn saturating_add(
                self,
                rhs: Self,
            ) -> Self {
                return NonZeroSerialItems::proven(
                    Self::raw(self).saturating_add(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_saturating_add(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_add(Self::raw(rhs)),
                ) {
                    Some(value) => NonZeroSerialItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn saturating_mul(
                self,
                rhs: Self,
            ) -> Self {
                return NonZeroSerialItems::proven(
                    Self::raw(self).saturating_mul(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_saturating_mul(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_mul(Self::raw(rhs)),
                ) {
                    Some(value) => NonZeroSerialItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreStrict for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn strict_add(
                self,
                rhs: Self,
            ) -> Self {
                return NonZeroSerialItems::proven(
                    Self::raw(self).strict_add(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn strict_neg(self) -> Self {
                return NonZeroSerialItems::proven(
                    Self::raw(self).strict_neg(),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn strict_mul(
                self,
                rhs: Self,
            ) -> Self {
                return NonZeroSerialItems::proven(
                    Self::raw(self).strict_mul(Self::raw(rhs)),
                );
            }
        }
        impl typekin::facet::TypekinCore for NonZeroSerial {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                true,
                false,
                true,
                false,
                true,
                false,
                true,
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
        impl typekin::facet::Aspects for NonZeroSerial {
            type Arith = typekin::facet::Wrapping;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for NonZeroSerial {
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
use __non_zero_serial::NonZeroSerial;

impl<D: Direction> SeqPoint<D> {
    /// The raw wrapped difference of two points, as an offset.
    fn into_offset(difference: u32) -> SeqOffset<D> {
        return SeqOffset::make(difference as i32);
    }
}

impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqPoint<D> {
    type Output = Self;

    fn add(
        self,
        offset: SeqOffset<D>,
    ) -> Self {
        return Self::make(self.raw().wrapping_add(offset.raw() as u32));
    }
}

impl<D: Direction> core::ops::AddAssign<SeqOffset<D>> for SeqPoint<D> {
    fn add_assign(
        &mut self,
        offset: SeqOffset<D>,
    ) {
        *self = *self + offset;
    }
}

/// The acknowledgment of `seq` travels the other way.
fn acknowledge<D: Direction>(seq: SeqPoint<D>) -> SeqPoint<D::Rev> {
    return SeqPoint::make(seq.raw());
}

fn directional_sequence<D: Direction>() {
    let maximum = SeqPoint::<D>::make(u32::MAX);
    let zero = SeqPoint::<D>::make(0);
    let offset = zero - maximum;

    assert_eq!(offset.raw(), 1);
    assert!(maximum.precedes(zero));
    assert!(!zero.precedes(SeqPoint::make(1 << 31)));

    let mut wrapped = maximum;
    wrapped += SeqOffset::<D>::make(1);
    assert_eq!(wrapped.raw(), 0);

    let offset = SeqOffset::<D>::make(i32::MAX) + SeqOffset::<D>::make(1);
    assert_eq!(offset.raw(), i32::MIN);

    let echoed: SeqPoint<D> = acknowledge(acknowledge(wrapped));
    assert_eq!(echoed, wrapped);
}

fn main() {
    directional_sequence::<In>();
    directional_sequence::<Out>();

    let maximum = WrappingCounter::make(u32::MAX);
    let wrapped = maximum + WrappingCounter::make(1);
    assert_eq!(wrapped.raw(), 0);
    assert!(WrappingCounter::make(1) < WrappingCounter::make(2));

    let serial = NonZeroSerial::try_make(7).unwrap();
    assert_eq!(serial.raw(), 7);
    assert_eq!(NonZeroSerial::try_make(0), Err(0));
}
