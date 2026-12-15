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
mod seq_point {
    #[repr(transparent)]
    #[doc = " `point - point` is generated and gives an offset; `point + offset` has"]
    #[doc = " another output, so it is written by hand below."]
    pub(super) struct SeqPoint<D: Direction>(u32, core::marker::PhantomData<D>);

    #[allow(unused_imports)]
    use super::*;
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
    impl<D: Direction> Copy for SeqPoint<D> {}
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
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl<D: Direction> Clone for SeqPoint<D> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(self.0, core::marker::PhantomData)
            };
        }
    }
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
    const _: () = {
        impl<D: Direction> SeqPoint<D> {
            const TYPEKIN_LAYOUT_ASSERT: () = {
                if !(size_of::<SeqPoint<D>>() == size_of::<u32>()) {
                    core::panic!("invalid integral storage size");
                };
                if !(align_of::<SeqPoint<D>>() == align_of::<u32>()) {
                    core::panic!("invalid integral storage alignment");
                };
            };
        }
        trait Seal<D: Direction> {
            fn conv_seq_point(self) -> u32;
        }
        trait Make<D: Direction>: Seal<D> {
            #[inline(always)]
            fn make(self) -> SeqPoint<D>
            where
                Self: Sized,
            {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32>
            where
                Self: Sized,
            {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(raw);
            }
        }
        trait Math<D: Direction>: Seal<D> {}
        trait Rel<D: Direction>: Seal<D> {}
        impl<D: Direction> Seal<D> for SeqPoint<D> {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl<D: Direction> Make<D> for SeqPoint<D> {}
        impl<D: Direction> Math<D> for SeqPoint<D> {}
        impl<D: Direction> Rel<D> for SeqPoint<D> {}
        impl<D: Direction> Seal<D> for u16 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> Make<D> for u16 {}
        impl<D: Direction> Seal<D> for u32 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> Make<D> for u32 {}
        impl<D: Direction> Seal<D> for u8 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> Make<D> for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Seal<D> for usize {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Make<D> for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs<D: Direction> {
            type Output;
            fn sub(
                lhs: SeqPoint<D>,
                rhs: Self,
            ) -> Self::Output;
        }
        impl<D: Direction> SeqPoint<D> {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> SeqPoint<D>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<SeqPoint<D>, u32>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> SeqPoint<D> {
                return Self::_or_panic(it);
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
                return Ok({
                    let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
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
                return {
                    let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                };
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
            pub const MIN: Self = {
                let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(u32::MIN, core::marker::PhantomData)
            };
            pub const MAX: Self = {
                let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(u32::MAX, core::marker::PhantomData)
            };
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return {
                    let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(it, core::marker::PhantomData)
                };
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4294967295u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some({
                    let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
            }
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
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok({
                    let () = <SeqPoint<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: Direction> From<SeqPoint<D>> for usize {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl<D: Direction> From<SeqPoint<D>> for isize {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_isize(value);
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for u32 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_u32(value);
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for u64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_u64(value);
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for u128 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_u128(value);
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for i64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_i64(value);
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for i128 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_i128(value);
            }
        }
        impl<D: Direction> From<SeqPoint<D>> for f64 {
            #[inline(always)]
            fn from(value: SeqPoint<D>) -> Self {
                return <SeqPoint<D>>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> TryFrom<SeqPoint<D>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> TryFrom<SeqPoint<D>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_isize(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_u8(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_u16(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_i8(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_i16(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_i32(value);
            }
        }
        impl<D: Direction> TryFrom<SeqPoint<D>> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqPoint<D>) -> Result<Self, Self::Error> {
                return <SeqPoint<D>>::try_into_f32(value);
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
        impl<D: Direction, T> SubRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                lhs: SeqPoint<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <SeqPoint<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_seq_point(rhs);
                let value = lhs.wrapping_sub(rhs);
                return <SeqPoint<D>>::into_offset(value);
            }
        }
        impl<D: Direction> core::ops::Sub<SeqPoint<D>> for SeqPoint<D> {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                self,
                rhs: SeqPoint<D>,
            ) -> Self::Output {
                return <SeqPoint<D> as SubRhs<D>>::sub(self, rhs);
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
        impl<D: Direction> PartialEq<SeqPoint<D>> for SeqPoint<D>
        where
            SeqPoint<D>: Seal<D> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &SeqPoint<D>,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <SeqPoint<D> as Seal<D>>::conv_seq_point(*rhs);
                return lhs == rhs;
            }
        }
        impl<D: Direction> typekin::proof::Published for SeqPoint<D> {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl<D: Direction> typekin::proof::Vouched for SeqPoint<D> {}
    };
}
#[allow(unused_imports)]
use seq_point::SeqPoint;

#[doc(hidden)]
mod seq_offset {
    #[repr(transparent)]
    pub(super) struct SeqOffset<D: Direction>(
        i32,
        core::marker::PhantomData<D>,
    );

    #[allow(unused_imports)]
    use super::*;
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
    impl<D: Direction> Copy for SeqOffset<D> {}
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
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl<D: Direction> Clone for SeqOffset<D> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(self.0, core::marker::PhantomData)
            };
        }
    }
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
    const _: () = {
        impl<D: Direction> SeqOffset<D> {
            const TYPEKIN_LAYOUT_ASSERT: () = {
                if !(size_of::<SeqOffset<D>>() == size_of::<i32>()) {
                    core::panic!("invalid integral storage size");
                };
                if !(align_of::<SeqOffset<D>>() == align_of::<i32>()) {
                    core::panic!("invalid integral storage alignment");
                };
            };
        }
        trait Seal<D: Direction> {
            fn conv_seq_offset(self) -> i32;
        }
        trait Make<D: Direction>: Seal<D> {
            #[inline(always)]
            fn make(self) -> SeqOffset<D>
            where
                Self: Sized,
            {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32>
            where
                Self: Sized,
            {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        trait Math<D: Direction>: Seal<D> {}
        trait Rel<D: Direction>: Seal<D> {}
        impl<D: Direction> Seal<D> for SeqOffset<D> {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return Self::raw(self);
            }
        }
        impl<D: Direction> Make<D> for SeqOffset<D> {}
        impl<D: Direction> Math<D> for SeqOffset<D> {}
        impl<D: Direction> Rel<D> for SeqOffset<D> {}
        impl<D: Direction> Seal<D> for i16 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for i16 {}
        impl<D: Direction> Seal<D> for i32 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for i32 {}
        impl<D: Direction> Seal<D> for i8 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for i8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Seal<D> for isize {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Make<D> for isize {}
        impl<D: Direction> Seal<D> for u16 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for u16 {}
        impl<D: Direction> Seal<D> for u8 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for u8 {}
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> Seal<D> for usize {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> Make<D> for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs<D: Direction> {
            type Output;
            fn add(
                lhs: SeqOffset<D>,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs<D: Direction> {
            type Output;
            fn sub(
                lhs: SeqOffset<D>,
                rhs: Self,
            ) -> Self::Output;
        }
        impl<D: Direction> SeqOffset<D> {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> SeqOffset<D>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<SeqOffset<D>, i32>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: i32) -> SeqOffset<D> {
                return Self::_or_panic(it);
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
            #[inline(always)]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, i32>
            where
                F: FnOnce(i32) -> i32,
            {
                let value = function(Self::raw(self));
                return Ok({
                    let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
            }
            #[must_use]
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(i32) -> i32,
            {
                let value = function(Self::raw(self));
                return {
                    let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                };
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
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as i32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as i32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as i32;
                return if s == r && true { Ok(t) } else { Err(()) };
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
            pub const MIN: Self = {
                let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(i32::MIN, core::marker::PhantomData)
            };
            pub const MAX: Self = {
                let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                Self(i32::MAX, core::marker::PhantomData)
            };
            #[inline(always)]
            pub const fn try_make(it: i32) -> Result<Self, i32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: i32) -> Self {
                return {
                    let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(it, core::marker::PhantomData)
                };
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: i32) -> Result<Self, i32> {
                return Ok(Self::_or_panic(it));
            }
            pub const WITHIN_RAW: (bool, u32) = (true, i32::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((
                1u128,
                &[(0u128, true, 2147483648u128, false, 2147483647u128)],
            ));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: i32) -> Option<Self> {
                return Some({
                    let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
            }
        }
        impl<D: Direction> AsRef<i32> for SeqOffset<D> {
            #[inline(always)]
            fn as_ref(&self) -> &i32 {
                return &self.0;
            }
        }
        impl<D: Direction> core::str::FromStr for SeqOffset<D> {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <i32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok({
                    let () = <SeqOffset<D>>::TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: Direction> From<SeqOffset<D>> for isize {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return <SeqOffset<D>>::into_isize(value);
            }
        }
        impl<D: Direction> From<SeqOffset<D>> for i32 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return <SeqOffset<D>>::into_i32(value);
            }
        }
        impl<D: Direction> From<SeqOffset<D>> for i64 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return <SeqOffset<D>>::into_i64(value);
            }
        }
        impl<D: Direction> From<SeqOffset<D>> for i128 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return <SeqOffset<D>>::into_i128(value);
            }
        }
        impl<D: Direction> From<SeqOffset<D>> for f64 {
            #[inline(always)]
            fn from(value: SeqOffset<D>) -> Self {
                return <SeqOffset<D>>::into_f64(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> TryFrom<SeqOffset<D>> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_isize(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_u8(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_u16(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_u32(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_u64(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_u128(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_i8(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_i16(value);
            }
        }
        impl<D: Direction> TryFrom<SeqOffset<D>> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: SeqOffset<D>) -> Result<Self, Self::Error> {
                return <SeqOffset<D>>::try_into_f32(value);
            }
        }
        impl<D: Direction> core::fmt::Debug for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("SeqOffset").field(&self.0).finish();
            }
        }
        impl<D: Direction> core::hash::Hash for SeqOffset<D> {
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
        impl<D: Direction> Eq for SeqOffset<D> {}
        impl<D: Direction, T> AddRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn add(
                lhs: SeqOffset<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <SeqOffset<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_seq_offset(rhs);
                let value = lhs.wrapping_add(rhs);
                let value = <SeqOffset<D>>::_or_panic(value);
                return value;
            }
        }
        impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqOffset<D> {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn add(
                self,
                rhs: SeqOffset<D>,
            ) -> Self::Output {
                return <SeqOffset<D> as AddRhs<D>>::add(self, rhs);
            }
        }
        impl<D: Direction> core::ops::AddAssign<SeqOffset<D>> for SeqOffset<D> {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: SeqOffset<D>,
            ) {
                *self = *self + rhs;
            }
        }
        impl<D: Direction, T> SubRhs<D> for T
        where
            T: Math<D> + Seal<D>,
        {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                lhs: SeqOffset<D>,
                rhs: T,
            ) -> Self::Output {
                let lhs = <SeqOffset<D>>::raw(lhs);
                let rhs = <T as Seal<D>>::conv_seq_offset(rhs);
                let value = lhs.wrapping_sub(rhs);
                let value = <SeqOffset<D>>::_or_panic(value);
                return value;
            }
        }
        impl<D: Direction> core::ops::Sub<SeqOffset<D>> for SeqOffset<D> {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                self,
                rhs: SeqOffset<D>,
            ) -> Self::Output {
                return <SeqOffset<D> as SubRhs<D>>::sub(self, rhs);
            }
        }
        impl<D: Direction> core::ops::SubAssign<SeqOffset<D>> for SeqOffset<D> {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: SeqOffset<D>,
            ) {
                *self = *self - rhs;
            }
        }
        impl<D: Direction> core::ops::Neg for SeqOffset<D> {
            type Output = Self;
            #[inline(always)]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs.wrapping_neg();
                return Self::_or_panic(value);
            }
        }
        impl<D: Direction> core::fmt::Binary for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::Octal for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::LowerHex for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl<D: Direction> core::fmt::UpperHex for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<D: Direction> PartialEq<SeqOffset<D>> for SeqOffset<D>
        where
            SeqOffset<D>: Seal<D> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &SeqOffset<D>,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <SeqOffset<D> as Seal<D>>::conv_seq_offset(*rhs);
                return lhs == rhs;
            }
        }
        impl<D: Direction> typekin::proof::Published for SeqOffset<D> {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl<D: Direction> typekin::proof::Vouched for SeqOffset<D> {}
    };
}
#[allow(unused_imports)]
use seq_offset::SeqOffset;

#[doc(hidden)]
mod wrapping_counter {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct WrappingCounter(u32);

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
    const _: () = {
        if !(size_of::<WrappingCounter>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<WrappingCounter>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_wrapping_counter(self) -> u32;
        }
        trait Make: Seal {
            #[inline(always)]
            fn make(self) -> WrappingCounter
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for WrappingCounter {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl Make for WrappingCounter {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u16 {}
        impl Seal for u32 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl Bit for u32 {}
        impl Make for u32 {}
        impl Math for u32 {}
        impl Rel for u32 {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Seal for usize {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Make for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait RemRhs {
            type Output;
            fn rem(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: WrappingCounter,
                rhs: Self,
            ) -> Self::Output;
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
            #[track_caller]
            pub fn isqrt(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub fn is_power_of_two(self) -> bool {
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
            pub fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            pub fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            pub fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            pub fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            pub fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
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
            pub fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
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
                return (Self::_result_or_panic(value), carry);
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
                return (Self::_result_or_panic(value), borrow);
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
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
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
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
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
        }
        impl WrappingCounter {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> WrappingCounter
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<WrappingCounter, u32>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> WrappingCounter {
                return Self::_or_panic(it);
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
            pub const MIN: Self = Self(u32::MIN);
            pub const MAX: Self = Self(u32::MAX);
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4294967295u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _result_or_panic(value: u32) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return Some(Self(value));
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
        impl From<WrappingCounter> for usize {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<WrappingCounter> for isize {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_isize(value);
            }
        }
        impl From<WrappingCounter> for u32 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_u32(value);
            }
        }
        impl From<WrappingCounter> for u64 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_u64(value);
            }
        }
        impl From<WrappingCounter> for u128 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_u128(value);
            }
        }
        impl From<WrappingCounter> for i64 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_i64(value);
            }
        }
        impl From<WrappingCounter> for i128 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_i128(value);
            }
        }
        impl From<WrappingCounter> for f64 {
            #[inline(always)]
            fn from(value: WrappingCounter) -> Self {
                return <WrappingCounter>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<WrappingCounter> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<WrappingCounter> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_isize(value);
            }
        }
        impl TryFrom<WrappingCounter> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_u8(value);
            }
        }
        impl TryFrom<WrappingCounter> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_u16(value);
            }
        }
        impl TryFrom<WrappingCounter> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_i8(value);
            }
        }
        impl TryFrom<WrappingCounter> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_i16(value);
            }
        }
        impl TryFrom<WrappingCounter> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_i32(value);
            }
        }
        impl TryFrom<WrappingCounter> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: WrappingCounter) -> Result<Self, Self::Error> {
                return <WrappingCounter>::try_into_f32(value);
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
        impl Eq for WrappingCounter {}
        impl Ord for WrappingCounter {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs.wrapping_add(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::Add<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs.wrapping_add(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::Add<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs.wrapping_sub(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::Sub<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs.wrapping_sub(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::Sub<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs.wrapping_mul(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::Mul<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs.wrapping_mul(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::Mul<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs.wrapping_div(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_div(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Option<Self::Value> {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_div(rhs))
                } {
                    Some(value) => WrappingCounter::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs.wrapping_div(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_div(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_div(rhs))
                } {
                    Some(value) => WrappingCounter::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u32> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs.wrapping_rem(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_rem(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Option<Self::Value> {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_rem(rhs))
                } {
                    Some(value) => WrappingCounter::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs.wrapping_rem(rhs);
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_rem(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_rem(rhs))
                } {
                    Some(value) => WrappingCounter::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u32> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs & rhs;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::BitAnd<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs & rhs;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::BitAnd<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs | rhs;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::BitOr<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs | rhs;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::BitOr<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                lhs: WrappingCounter,
                rhs: WrappingCounter,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = WrappingCounter::raw(rhs);
                let value = lhs ^ rhs;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::BitXor<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                lhs: WrappingCounter,
                rhs: T,
            ) -> Self::Output {
                let lhs = WrappingCounter::raw(lhs);
                let rhs = Seal::conv_wrapping_counter(rhs);
                let value = lhs ^ rhs;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        impl core::ops::BitXor<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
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
                let lhs = Self::raw(self);
                let value = lhs.wrapping_shl(rhs);
                return Self::_or_panic(value);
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
                let lhs = Self::raw(self);
                let value = lhs.wrapping_shr(rhs);
                return Self::_or_panic(value);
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
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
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
        impl PartialEq<u32> for WrappingCounter
        where
            u32: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_wrapping_counter(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for WrappingCounter
        where
            u32: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_wrapping_counter(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as Seal>::conv_wrapping_counter(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as Seal>::conv_wrapping_counter(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as Seal>::conv_wrapping_counter(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as Seal>::conv_wrapping_counter(*rhs);
            }
        }
        impl PartialOrd for WrappingCounter {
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
        impl typekin::proof::Published for WrappingCounter {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for WrappingCounter {}
    };
}
#[allow(unused_imports)]
use wrapping_counter::WrappingCounter;

#[doc(hidden)]
mod non_zero_serial {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n\ndomain = `1..`, storage = `NonZeroU32`"]
    pub(super) struct NonZeroSerial(core::num::NonZeroU32);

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
    const _: () = {
        if !(size_of::<NonZeroSerial>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<NonZeroSerial>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_non_zero_serial(self) -> u32;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> NonZeroSerial
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_non_zero_serial(self);
                return NonZeroSerial::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<NonZeroSerial, u32>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_non_zero_serial(self);
                return NonZeroSerial::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for NonZeroSerial {
            #[inline(always)]
            fn conv_non_zero_serial(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl Make for NonZeroSerial {}
        impl Seal for u32 {
            #[inline(always)]
            fn conv_non_zero_serial(self) -> u32 {
                return self as u32;
            }
        }
        impl Bit for u32 {}
        impl Math for u32 {}
        impl Rel for u32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait RemRhs {
            type Output;
            fn rem(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: NonZeroSerial,
                rhs: Self,
            ) -> Option<Self::Value>;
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
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub fn is_power_of_two(self) -> bool {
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
            pub fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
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
            #[track_caller]
            pub fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (Self::_result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (Self::_result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(lhs.wrapping_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(lhs.wrapping_shr(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl NonZeroSerial {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> NonZeroSerial
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<NonZeroSerial, u32>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 4294967295);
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
            #[track_caller]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u32>
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if value >= 1 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if value >= 1 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("NonZeroSerial: map result not in 1..")
                };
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
            pub const DOMAIN: &'static str = "1..";
            pub const MIN: Self = Self({
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("NonZeroSerial: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(value) }
            });
            pub const MAX: Self = Self({
                let value = u32::MAX;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("NonZeroSerial: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(value) }
            });
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn make_clamped(raw: u32) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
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
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value >= 1;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_make(it: u32) -> Result<Self, u32> {
                return if it >= 1 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u32) -> Self {
                return if it >= 1 {
                    Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("NonZeroSerial: value not in 1..")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u32) -> Result<Self, u32> {
                return if it >= 1 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u32) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                });
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 4294967295u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn within_read(value: u32) -> Option<Self> {
                return if value >= 1 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _result_or_panic(value: u32) -> Self {
                return if value >= 1 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("NonZeroSerial: operation result not in 1..")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _make(value: u32) -> Option<Self> {
                return if value >= 1 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u32) -> Option<Self> {
                return Some(Self::_proven(value));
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
        impl AsRef<u32> for NonZeroSerial {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return {
                    let non_zero: &core::num::NonZeroU32 = &self.0;
                    let raw = unsafe {
                        &*core::ptr::from_ref(non_zero).cast::<u32>()
                    };
                    debug_assert!(
                        *raw == non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    raw
                };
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
                return if value >= 1 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<NonZeroSerial> for usize {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_usize(value);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<NonZeroSerial> for isize {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_isize(value);
            }
        }
        impl From<NonZeroSerial> for u32 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_u32(value);
            }
        }
        impl From<NonZeroSerial> for u64 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_u64(value);
            }
        }
        impl From<NonZeroSerial> for u128 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_u128(value);
            }
        }
        impl From<NonZeroSerial> for i64 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_i64(value);
            }
        }
        impl From<NonZeroSerial> for i128 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_i128(value);
            }
        }
        impl From<NonZeroSerial> for f64 {
            #[inline(always)]
            fn from(value: NonZeroSerial) -> Self {
                return <NonZeroSerial>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<NonZeroSerial> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<NonZeroSerial> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_isize(value);
            }
        }
        impl TryFrom<NonZeroSerial> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_u8(value);
            }
        }
        impl TryFrom<NonZeroSerial> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_u16(value);
            }
        }
        impl TryFrom<NonZeroSerial> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_i8(value);
            }
        }
        impl TryFrom<NonZeroSerial> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_i16(value);
            }
        }
        impl TryFrom<NonZeroSerial> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_i32(value);
            }
        }
        impl TryFrom<NonZeroSerial> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: NonZeroSerial) -> Result<Self, Self::Error> {
                return <NonZeroSerial>::try_into_f32(value);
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
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 4294967295);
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
        impl core::hash::Hash for NonZeroSerial {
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
                        let held = (1 <= raw) & (raw <= 4294967295);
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
        impl Eq for NonZeroSerial {}
        impl Ord for NonZeroSerial {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs.wrapping_add(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match Some(lhs.wrapping_add(rhs)) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs.wrapping_add(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match Some(lhs.wrapping_add(rhs)) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs.wrapping_sub(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match Some(lhs.wrapping_sub(rhs)) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs.wrapping_sub(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match Some(lhs.wrapping_sub(rhs)) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs.wrapping_mul(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match Some(lhs.wrapping_mul(rhs)) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs.wrapping_mul(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match Some(lhs.wrapping_mul(rhs)) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs.wrapping_div(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_div(rhs))
                } {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs.wrapping_div(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_div(rhs))
                } {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs.wrapping_rem(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_rem(rhs))
                } {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs.wrapping_rem(rhs);
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match if rhs == 0 {
                    None
                }
                else {
                    Some(lhs.wrapping_rem(rhs))
                } {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs & rhs;
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs & rhs;
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs | rhs;
                let value = NonZeroSerial::_proven(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => NonZeroSerial::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<NonZeroSerial> for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs | rhs;
                let value = NonZeroSerial::_proven(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => NonZeroSerial::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u32> for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                let value = lhs ^ rhs;
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: NonZeroSerial,
                rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = NonZeroSerial::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Self::Output {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                let value = lhs ^ rhs;
                let value = NonZeroSerial::_or_panic(value);
                return value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: NonZeroSerial,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = NonZeroSerial::raw(lhs);
                let rhs = Seal::conv_non_zero_serial(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => NonZeroSerial::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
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
                let lhs = Self::raw(self);
                let value = lhs.wrapping_shl(rhs);
                return Self::_or_panic(value);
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
                let lhs = Self::raw(self);
                let value = lhs.wrapping_shr(rhs);
                return Self::_or_panic(value);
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
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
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
        impl PartialEq<u32> for NonZeroSerial
        where
            u32: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_non_zero_serial(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for NonZeroSerial
        where
            u32: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_non_zero_serial(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as Seal>::conv_non_zero_serial(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as Seal>::conv_non_zero_serial(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as Seal>::conv_non_zero_serial(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as Seal>::conv_non_zero_serial(*rhs);
            }
        }
        impl PartialOrd for NonZeroSerial {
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
        impl typekin::proof::Published for NonZeroSerial {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for NonZeroSerial {}
    };
}
#[allow(unused_imports)]
use non_zero_serial::NonZeroSerial;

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
