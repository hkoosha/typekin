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
    pub(super) struct SeqPoint<D: Direction>(u32, core::marker::PhantomData<D>);

    #[allow(unused_imports)]
    use super::*;
    impl<D: Direction> Copy for SeqPoint<D> {}
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl<D: Direction> Clone for SeqPoint<D> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                Self(self.0, core::marker::PhantomData)
            };
        }
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        impl<D: Direction> SeqPoint<D> {
            const __TYPEKIN_LAYOUT_ASSERT: () = {
                if !(size_of::<SeqPoint<D>>() == size_of::<u32>()) {
                    core::panic!("invalid integral storage size");
                };
                if !(align_of::<SeqPoint<D>>() == align_of::<u32>()) {
                    core::panic!("invalid integral storage alignment");
                };
            };
        }
        trait __Seal<D: Direction> {
            fn conv_seq_point(self) -> u32;
        }
        trait __Make<D: Direction>: __Seal<D> {
            fn make(self) -> SeqPoint<D>;

            fn try_make(self) -> Result<SeqPoint<D>, u32>;
        }
        trait __Math<D: Direction>: __Seal<D> {}
        trait __Rel<D: Direction>: __Seal<D> {}
        impl<D: Direction> __Seal<D> for SeqPoint<D> {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl<D: Direction> __Make<D> for SeqPoint<D> {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Math<D> for SeqPoint<D> {}
        impl<D: Direction> __Rel<D> for SeqPoint<D> {}
        impl<D: Direction> __Seal<D> for u16 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> __Make<D> for u16 {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Seal<D> for u32 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> __Make<D> for u32 {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Seal<D> for u8 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> __Make<D> for u8 {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let __raw = <Self as __Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(__raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> __Seal<D> for usize {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> __Make<D> for usize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> SeqPoint<D> {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    core::panic!("SeqPoint: value rejected")
                }
                return <SeqPoint<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    return Err(__raw);
                }
                return <SeqPoint<D>>::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __SubRhs<D: Direction> {
            type Output;
            fn sub(
                __lhs: SeqPoint<D>,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl<D: Direction> SeqPoint<D> {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> SeqPoint<D>
            where
                __T: __Make<D>,
            {
                return <__T as __Make<D>>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<SeqPoint<D>, u32>
            where
                __T: __Make<D>,
            {
                return <__T as __Make<D>>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u32) -> SeqPoint<D> {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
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
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u32>
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return Ok({
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return {
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as u32 == __r && __t < 4294967296.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn precedes(
                self,
                __that: Self,
            ) -> bool {
                let __lhs = Self::raw(self) as u32;
                let __rhs = Self::raw(__that) as u32;
                let __difference = __rhs.wrapping_sub(__lhs);
                let __half = (1 as u32) << u32::BITS - 1;
                return __difference != 0 && __difference < __half;
            }
            #[inline(always)]
            pub const fn try_make(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: u32) -> Self {
                return {
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__it, core::marker::PhantomData)
                };
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4294967295u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(__value: u32) -> Option<Self> {
                return Some({
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u32) -> Option<Self> {
                return Some({
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl<D: Direction> SeqPoint<D> {}
        impl<D: Direction> AsRef<u32> for SeqPoint<D> {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl<D: Direction> core::str::FromStr for SeqPoint<D> {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u32 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok({
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: Direction> Into<usize> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl<D: Direction> Into<isize> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl<D: Direction> Into<u32> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl<D: Direction> Into<u64> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl<D: Direction> Into<u128> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl<D: Direction> Into<i64> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl<D: Direction> Into<i128> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl<D: Direction> Into<f64> for SeqPoint<D> {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> TryInto<usize> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> TryInto<isize> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl<D: Direction> TryInto<u8> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl<D: Direction> TryInto<u16> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl<D: Direction> TryInto<i8> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl<D: Direction> TryInto<i16> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl<D: Direction> TryInto<i32> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl<D: Direction> TryInto<f32> for SeqPoint<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl<D: Direction> core::fmt::Debug for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("SeqPoint").field(&self.0).finish();
            }
        }
        impl<D: Direction> core::hash::Hash for SeqPoint<D> {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, __state);
            }
        }
        impl<D: Direction> Eq for SeqPoint<D> {}
        impl<D: Direction, __T> __SubRhs<D> for __T
        where
            __T: __Math<D> + __Seal<D>,
        {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                __lhs: SeqPoint<D>,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = <SeqPoint<D>>::raw(__lhs);
                let __rhs = <__T as __Seal<D>>::conv_seq_point(__rhs);
                let __value = __lhs.wrapping_sub(__rhs);
                return <SeqPoint<D>>::into_offset(__value);
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::Sub<SeqPoint<D>> for SeqPoint<D> {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                self,
                __rhs: SeqPoint<D>,
            ) -> Self::Output {
                return <SeqPoint<D> as __SubRhs<D>>::sub(self, __rhs);
            }
        }
        impl<D: Direction> core::fmt::Binary for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> core::fmt::Octal for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> core::fmt::LowerHex for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> core::fmt::UpperHex for SeqPoint<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> PartialEq<SeqPoint<D>> for SeqPoint<D>
        where
            SeqPoint<D>: __Seal<D> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &SeqPoint<D>,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <SeqPoint<D> as __Seal<D>>::conv_seq_point(*__rhs);
                return __lhs == __rhs;
            }
        }
    };
}
#[allow(unused_imports)]
use __seq_point::SeqPoint;

#[doc(hidden)]
mod __seq_offset {
    #[repr(transparent)]
    pub(super) struct SeqOffset<D: Direction>(
        i32,
        core::marker::PhantomData<D>,
    );

    #[allow(unused_imports)]
    use super::*;
    impl<D: Direction> Copy for SeqOffset<D> {}
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl<D: Direction> Clone for SeqOffset<D> {
        #[inline(always)]
        fn clone(&self) -> Self {
            return {
                let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                Self(self.0, core::marker::PhantomData)
            };
        }
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        impl<D: Direction> SeqOffset<D> {
            const __TYPEKIN_LAYOUT_ASSERT: () = {
                if !(size_of::<SeqOffset<D>>() == size_of::<i32>()) {
                    core::panic!("invalid integral storage size");
                };
                if !(align_of::<SeqOffset<D>>() == align_of::<i32>()) {
                    core::panic!("invalid integral storage alignment");
                };
            };
        }
        trait __Seal<D: Direction> {
            fn conv_seq_offset(self) -> i32;
        }
        trait __Make<D: Direction>: __Seal<D> {
            fn make(self) -> SeqOffset<D>;

            fn try_make(self) -> Result<SeqOffset<D>, i32>;
        }
        trait __Math<D: Direction>: __Seal<D> {}
        trait __Rel<D: Direction>: __Seal<D> {}
        impl<D: Direction> __Seal<D> for SeqOffset<D> {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return Self::raw(self);
            }
        }
        impl<D: Direction> __Make<D> for SeqOffset<D> {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Math<D> for SeqOffset<D> {}
        impl<D: Direction> __Rel<D> for SeqOffset<D> {}
        impl<D: Direction> __Seal<D> for i16 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> __Make<D> for i16 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Seal<D> for i32 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> __Make<D> for i32 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Seal<D> for i8 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> __Make<D> for i8 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> __Seal<D> for isize {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> __Make<D> for isize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> SeqOffset<D> {
                let __wide = self;
                let __raw = __wide as i32;
                if !if (__wide as i128) < 0 {
                    (__wide as i128).unsigned_abs()
                        <= (i32::MIN as i128).unsigned_abs()
                }
                else {
                    __wide as u128 <= i32::MAX as u128
                } {
                    core::panic!("SeqOffset: value rejected")
                }
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __wide = self;
                let __raw = __wide as i32;
                if !if (__wide as i128) < 0 {
                    (__wide as i128).unsigned_abs()
                        <= (i32::MIN as i128).unsigned_abs()
                }
                else {
                    __wide as u128 <= i32::MAX as u128
                } {
                    return Err(__raw);
                }
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Seal<D> for u16 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> __Make<D> for u16 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        impl<D: Direction> __Seal<D> for u8 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> __Make<D> for u8 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __raw = <Self as __Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> __Seal<D> for usize {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> __Make<D> for usize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> SeqOffset<D> {
                let __wide = self;
                let __raw = __wide as i32;
                if !(__wide as u128 <= i32::MAX as u128) {
                    core::panic!("SeqOffset: value rejected")
                }
                return <SeqOffset<D>>::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let __wide = self;
                let __raw = __wide as i32;
                if !(__wide as u128 <= i32::MAX as u128) {
                    return Err(__raw);
                }
                return <SeqOffset<D>>::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __AddRhs<D: Direction> {
            type Output;
            fn add(
                __lhs: SeqOffset<D>,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __SubRhs<D: Direction> {
            type Output;
            fn sub(
                __lhs: SeqOffset<D>,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl<D: Direction> SeqOffset<D> {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> SeqOffset<D>
            where
                __T: __Make<D>,
            {
                return <__T as __Make<D>>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<SeqOffset<D>, i32>
            where
                __T: __Make<D>,
            {
                return <__T as __Make<D>>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: i32) -> SeqOffset<D> {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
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
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, i32>
            where
                __F: FnOnce(i32) -> i32,
            {
                let __value = __function(Self::raw(self));
                return Ok({
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(i32) -> i32,
            {
                let __value = __function(Self::raw(self));
                return {
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as i32;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as i32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as i32;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as i32;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                let __s = __t as i32;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let __r = Self::raw(self);
                let __t = __r as u64;
                let __s = __t as i32;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let __r = Self::raw(self);
                let __t = __r as u128;
                let __s = __t as i32;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as i32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as i32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as i32 == __r && __t < 2147483648.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(__it: i32) -> Result<Self, i32> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: i32) -> Self {
                return {
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__it, core::marker::PhantomData)
                };
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: i32) -> Result<Self, i32> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (true, i32::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((
                1u128,
                &[(0u128, true, 2147483648u128, false, 2147483647u128)],
            ));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(__value: i32) -> Option<Self> {
                return Some({
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: i32) -> Option<Self> {
                return Some({
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl<D: Direction> SeqOffset<D> {}
        impl<D: Direction> AsRef<i32> for SeqOffset<D> {
            #[inline(always)]
            fn as_ref(&self) -> &i32 {
                return &self.0;
            }
        }
        impl<D: Direction> core::str::FromStr for SeqOffset<D> {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <i32 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok({
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(__value, core::marker::PhantomData)
                });
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl<D: Direction> Into<isize> for SeqOffset<D> {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl<D: Direction> Into<i32> for SeqOffset<D> {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl<D: Direction> Into<i64> for SeqOffset<D> {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl<D: Direction> Into<i128> for SeqOffset<D> {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl<D: Direction> Into<f64> for SeqOffset<D> {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl<D: Direction> TryInto<usize> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> TryInto<isize> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl<D: Direction> TryInto<u8> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl<D: Direction> TryInto<u16> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl<D: Direction> TryInto<u32> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return Self::try_into_u32(self);
            }
        }
        impl<D: Direction> TryInto<u64> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return Self::try_into_u64(self);
            }
        }
        impl<D: Direction> TryInto<u128> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u128, Self::Error> {
                return Self::try_into_u128(self);
            }
        }
        impl<D: Direction> TryInto<i8> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl<D: Direction> TryInto<i16> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl<D: Direction> TryInto<f32> for SeqOffset<D> {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl<D: Direction> core::fmt::Debug for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("SeqOffset").field(&self.0).finish();
            }
        }
        impl<D: Direction> core::hash::Hash for SeqOffset<D> {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, __state);
            }
        }
        impl<D: Direction> Eq for SeqOffset<D> {}
        impl<D: Direction, __T> __AddRhs<D> for __T
        where
            __T: __Math<D> + __Seal<D>,
        {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn add(
                __lhs: SeqOffset<D>,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = <SeqOffset<D>>::raw(__lhs);
                let __rhs = <__T as __Seal<D>>::conv_seq_offset(__rhs);
                let __value = __lhs.wrapping_add(__rhs);
                let __value = <SeqOffset<D>>::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqOffset<D> {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn add(
                self,
                __rhs: SeqOffset<D>,
            ) -> Self::Output {
                return <SeqOffset<D> as __AddRhs<D>>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::AddAssign<SeqOffset<D>> for SeqOffset<D> {
            #[inline(always)]
            fn add_assign(
                &mut self,
                __rhs: SeqOffset<D>,
            ) {
                *self = <SeqOffset<D> as __AddRhs<D>>::add(*self, __rhs);
            }
        }
        impl<D: Direction, __T> __SubRhs<D> for __T
        where
            __T: __Math<D> + __Seal<D>,
        {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                __lhs: SeqOffset<D>,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = <SeqOffset<D>>::raw(__lhs);
                let __rhs = <__T as __Seal<D>>::conv_seq_offset(__rhs);
                let __value = __lhs.wrapping_sub(__rhs);
                let __value = <SeqOffset<D>>::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::Sub<SeqOffset<D>> for SeqOffset<D> {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                self,
                __rhs: SeqOffset<D>,
            ) -> Self::Output {
                return <SeqOffset<D> as __SubRhs<D>>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::SubAssign<SeqOffset<D>> for SeqOffset<D> {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                __rhs: SeqOffset<D>,
            ) {
                *self = <SeqOffset<D> as __SubRhs<D>>::sub(*self, __rhs);
            }
        }
        impl<D: Direction> core::ops::Neg for SeqOffset<D> {
            type Output = Self;
            #[inline(always)]
            fn neg(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs.wrapping_neg();
                return Self::_or_panic(__value);
            }
        }
        impl<D: Direction> core::fmt::Binary for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> core::fmt::Octal for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> core::fmt::LowerHex for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> core::fmt::UpperHex for SeqOffset<D> {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl<D: Direction> PartialEq<SeqOffset<D>> for SeqOffset<D>
        where
            SeqOffset<D>: __Seal<D> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &SeqOffset<D>,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <SeqOffset<D> as __Seal<D>>::conv_seq_offset(*__rhs);
                return __lhs == __rhs;
            }
        }
    };
}
#[allow(unused_imports)]
use __seq_offset::SeqOffset;

#[doc(hidden)]
mod __wrapping_counter {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct WrappingCounter(core::num::Wrapping<u32>);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<WrappingCounter>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<WrappingCounter>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_wrapping_counter(self) -> u32;
        }
        trait __Make: __Seal {
            fn make(self) -> WrappingCounter;

            fn try_make(self) -> Result<WrappingCounter, u32>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for WrappingCounter {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl __Make for WrappingCounter {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(__raw);
            }
        }
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl __Make for u16 {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(__raw);
            }
        }
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl __Bit for u32 {}
        impl __Make for u32 {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(__raw);
            }
        }
        impl __Math for u32 {}
        impl __Rel for u32 {}
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl __Make for u8 {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let __raw = <Self as __Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(__raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Seal for usize {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Make for usize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> WrappingCounter {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    core::panic!("WrappingCounter: value rejected")
                }
                return WrappingCounter::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    return Err(__raw);
                }
                return WrappingCounter::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __AddRhs {
            type Output;
            fn add(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __SubRhs {
            type Output;
            fn sub(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __MulRhs {
            type Output;
            fn mul(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __DivRhs {
            type Output;
            fn div(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __RemRhs {
            type Output;
            fn rem(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: WrappingCounter,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl WrappingCounter {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl WrappingCounter {
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                __rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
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
            pub fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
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
                __base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(__base));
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
                __base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(__base));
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
            #[must_use]
            #[inline(always)]
            pub fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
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
            pub fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_ne_bytes(__bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_be_bytes(__bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le_bytes(__bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn saturating_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_saturating_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_rem(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_mul(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div_ceil(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_next_multiple_of(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_add(
                self,
                __rhs: Self,
                __carry: bool,
            ) -> (Self, bool) {
                let (__value, __carry) =
                    Self::raw(self).carrying_add(Self::raw(__rhs), __carry);
                return (Self::_result_or_panic(__value), __carry);
            }
            #[must_use]
            #[inline(always)]
            pub fn borrowing_sub(
                self,
                __rhs: Self,
                __borrow: bool,
            ) -> (Self, bool) {
                let (__value, __borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(__rhs), __borrow);
                return (Self::_result_or_panic(__value), __borrow);
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_mul(
                self,
                __rhs: Self,
                __carry: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self)
                    .carrying_mul(Self::raw(__rhs), Self::raw(__carry));
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_mul_add(
                self,
                __rhs: Self,
                __carry: Self,
                __add: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self).carrying_mul_add(
                    Self::raw(__rhs),
                    Self::raw(__carry),
                    Self::raw(__add),
                );
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
        }
        impl WrappingCounter {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> WrappingCounter
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<WrappingCounter, u32>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u32) -> WrappingCounter {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0.0;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u32>
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return Ok(Self(core::num::Wrapping(__value)));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return Self(core::num::Wrapping(__value));
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as u32 == __r && __t < 4294967296.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: u32) -> Self {
                return Self(core::num::Wrapping(__it));
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4294967295u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(__value: u32) -> Option<Self> {
                return Some(Self(core::num::Wrapping(__value)));
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _result_or_panic(__value: u32) -> Self {
                return Self(core::num::Wrapping(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u32) -> Option<Self> {
                return Some(Self(core::num::Wrapping(__value)));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl WrappingCounter {
            #[must_use]
            #[inline(always)]
            pub const fn lo16(self) -> u16 {
                return self.word0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi16(self) -> u16 {
                return self.word1();
            }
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
                return &self.0.0;
            }
        }
        impl core::str::FromStr for WrappingCounter {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u32 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(core::num::Wrapping(__value)));
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<usize> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl Into<isize> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u32> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i64> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f64> for WrappingCounter {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<usize> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryInto<isize> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<i8> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<f32> for WrappingCounter {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("WrappingCounter")
                    .field(&self.0.0)
                    .finish();
            }
        }
        impl core::hash::Hash for WrappingCounter {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0.0, __state);
            }
        }
        impl Eq for WrappingCounter {}
        impl Ord for WrappingCounter {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) + core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn add_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) + core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn add(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn add_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) - core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) - core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn sub(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) * core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) * core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn mul(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) / core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_div(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Option<Self::Value> {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            / core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => WrappingCounter::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) / core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_div(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            / core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => WrappingCounter::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) % core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_rem(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Option<Self::Value> {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            % core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => WrappingCounter::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) % core::num::Wrapping(__rhs)).0;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
            type Value = WrappingCounter;
            #[inline(always)]
            fn checked_rem(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            % core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => WrappingCounter::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value = __lhs & __rhs;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value = __lhs | __rhs;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                __lhs: WrappingCounter,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = WrappingCounter::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<WrappingCounter> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                __lhs: WrappingCounter,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = WrappingCounter::raw(__lhs);
                let __rhs = __Seal::conv_wrapping_counter(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = WrappingCounter::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for WrappingCounter {
            type Output = WrappingCounter;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = (core::num::Wrapping(__lhs) << __rhs).0;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShlAssign<usize> for WrappingCounter {
            #[inline(always)]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = (core::num::Wrapping(__lhs) << __rhs).0;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Shr<usize> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = (core::num::Wrapping(__lhs) >> __rhs).0;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for WrappingCounter {
            #[inline(always)]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = (core::num::Wrapping(__lhs) >> __rhs).0;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Not for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for WrappingCounter {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u32> for WrappingCounter
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u32,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_wrapping_counter(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u32> for WrappingCounter
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_wrapping_counter(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as __Seal>::conv_wrapping_counter(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as __Seal>::conv_wrapping_counter(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as __Seal>::conv_wrapping_counter(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as __Seal>::conv_wrapping_counter(*__rhs);
            }
        }
        impl PartialOrd for WrappingCounter {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*__rhs);
            }
        }
    };
}
#[allow(unused_imports)]
use __wrapping_counter::WrappingCounter;

#[doc(hidden)]
mod __non_zero_serial {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `Wrapping<NonZeroU32>`: the bit pattern 0 is invalid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u32` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive."]
    pub(super) struct NonZeroSerial(core::num::Wrapping<core::num::NonZeroU32>);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<NonZeroSerial>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<NonZeroSerial>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_non_zero_serial(self) -> u32;
        }
        trait __Make: __Seal {
            fn make(self) -> NonZeroSerial;

            fn try_make(self) -> Result<NonZeroSerial, u32>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for NonZeroSerial {
            #[inline(always)]
            fn conv_non_zero_serial(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl __Make for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> NonZeroSerial {
                let __raw = <Self as __Seal>::conv_non_zero_serial(self);
                return NonZeroSerial::_or_panic(__raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<NonZeroSerial, u32> {
                let __raw = <Self as __Seal>::conv_non_zero_serial(self);
                return NonZeroSerial::_try_make(__raw);
            }
        }
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_non_zero_serial(self) -> u32 {
                return self as u32;
            }
        }
        impl __Bit for u32 {}
        impl __Math for u32 {}
        impl __Rel for u32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __AddRhs {
            type Output;
            fn add(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __SubRhs {
            type Output;
            fn sub(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __MulRhs {
            type Output;
            fn mul(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __DivRhs {
            type Output;
            fn div(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __RemRhs {
            type Output;
            fn rem(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: NonZeroSerial,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl NonZeroSerial {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl NonZeroSerial {
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                __rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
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
            pub fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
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
                __base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(__base));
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
                __base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(__base));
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rotate_left(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rotate_right(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(__n)) {
                    Some(__value) => Self::_make(__value),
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
                    Some(__value) => Self::_make(__value),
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
                    Some(__value) => Self::_make(__value),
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
                    Some(__value) => Self::_make(__value),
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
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
                    Some(__value) => Self::_make(__value),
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_ne_bytes(__bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_be_bytes(__bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_le_bytes(__bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_midpoint(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__rhs))) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_unbounded_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).saturating_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_neg(self) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_neg()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_rem(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_neg(self) -> Self {
                return Self::_proven(Self::raw(self).strict_neg());
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_mul(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div_ceil(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_next_multiple_of(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                __rhs: Self,
                __carry: bool,
            ) -> (Self, bool) {
                let (__value, __carry) =
                    Self::raw(self).carrying_add(Self::raw(__rhs), __carry);
                return (Self::_result_or_panic(__value), __carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                __rhs: Self,
                __borrow: bool,
            ) -> (Self, bool) {
                let (__value, __borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(__rhs), __borrow);
                return (Self::_result_or_panic(__value), __borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                __rhs: Self,
                __carry: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self)
                    .carrying_mul(Self::raw(__rhs), Self::raw(__carry));
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                __rhs: Self,
                __carry: Self,
                __add: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self).carrying_mul_add(
                    Self::raw(__rhs),
                    Self::raw(__carry),
                    Self::raw(__add),
                );
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some((core::num::Wrapping(__lhs) << __rhs).0) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some((core::num::Wrapping(__lhs) >> __rhs).0) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some(!__lhs) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl NonZeroSerial {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> NonZeroSerial
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<NonZeroSerial, u32>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0.0.get();
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u32>
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return if __value >= 1 {
                    Ok(Self(core::num::Wrapping({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })))
                }
                else {
                    Err(__value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return if __value >= 1 {
                    Self(core::num::Wrapping({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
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
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as u32 == __r && __t < 4294967296.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(core::num::Wrapping({
                let __value = 1;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("NonZeroSerial: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(__value) }
            }));
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(core::num::Wrapping({
                let __value = u32::MAX;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("NonZeroSerial: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(__value) }
            }));
            #[doc = " `__raw` clamped into the domain `1..`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn make_clamped(__raw: u32) -> Self {
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!((__raw >= (1)), "typekin clamp violated",);
                return Self(core::num::Wrapping({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                }));
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn from_f64_clamped(__value: f64) -> Option<Self> {
                if __value.is_nan() {
                    return None;
                }
                let __rounded = if __value > -4503599627370496.0
                    && __value < 4503599627370496.0
                {
                    let __whole = __value as i64 as f64;
                    let __fraction = __value - __whole;
                    if __fraction >= 0.5 {
                        __whole + 1.0
                    }
                    else if __fraction <= -0.5 {
                        __whole - 1.0
                    }
                    else {
                        __whole
                    }
                }
                else {
                    __value
                };
                let __raw = __rounded as u32;
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!((__raw >= (1)), "typekin clamp violated",);
                return Some(Self(core::num::Wrapping({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                })));
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_make(__it: u32) -> Result<Self, u32> {
                return if __it >= 1 {
                    Ok(Self(core::num::Wrapping({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u32) -> Self {
                return if __it >= 1 {
                    Self(core::num::Wrapping({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    core::panic!("NonZeroSerial: value not in 1..")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(__it: u32) -> Result<Self, u32> {
                return if __it >= 1 {
                    Ok(Self(core::num::Wrapping({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })))
                }
                else {
                    Err(__it)
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u32) -> Self {
                debug_assert!((__raw >= (1)), "typekin closure proof violated",);
                return Self(core::num::Wrapping({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                }));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 4294967295u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn within_read(__value: u32) -> Option<Self> {
                return if __value >= 1 {
                    Some(Self(core::num::Wrapping({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _result_or_panic(__value: u32) -> Self {
                return if __value >= 1 {
                    Self(core::num::Wrapping({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    core::panic!("NonZeroSerial: operation result not in 1..")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _make(__value: u32) -> Option<Self> {
                return if __value >= 1 {
                    Some(Self(core::num::Wrapping({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u32) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl NonZeroSerial {
            #[must_use]
            #[inline(always)]
            pub const fn lo16(self) -> u16 {
                return self.word0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi16(self) -> u16 {
                return self.word1();
            }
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
            #[doc = " Borrows out of `NonZero` storage by a pointer cast (typekin's `unsafe_code = allow`); once typekin's `rust-version` reaches 1.101, which stabilizes `impl From<&NonZero<T>> for &T`, this becomes that safe conversion."]
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return {
                    let __non_zero: &core::num::NonZeroU32 = &self.0.0;
                    let __raw = unsafe {
                        &*core::ptr::from_ref(__non_zero).cast::<u32>()
                    };
                    debug_assert!(
                        *__raw == __non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    __raw
                };
            }
        }
        impl core::str::FromStr for NonZeroSerial {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u32 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if __value >= 1 {
                    Ok(Self(core::num::Wrapping({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })))
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<usize> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl Into<isize> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u32> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i64> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f64> for NonZeroSerial {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<usize> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryInto<isize> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<i8> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<f32> for NonZeroSerial {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("NonZeroSerial")
                    .field(&self.0.0.get())
                    .finish();
            }
        }
        impl core::hash::Hash for NonZeroSerial {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0.0.get(), __state);
            }
        }
        impl Eq for NonZeroSerial {}
        impl Ord for NonZeroSerial {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) + core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match Some(
                    (core::num::Wrapping(__lhs) + core::num::Wrapping(__rhs)).0,
                ) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) + core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match Some(
                    (core::num::Wrapping(__lhs) + core::num::Wrapping(__rhs)).0,
                ) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) - core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match Some(
                    (core::num::Wrapping(__lhs) - core::num::Wrapping(__rhs)).0,
                ) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) - core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match Some(
                    (core::num::Wrapping(__lhs) - core::num::Wrapping(__rhs)).0,
                ) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) * core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match Some(
                    (core::num::Wrapping(__lhs) * core::num::Wrapping(__rhs)).0,
                ) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) * core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match Some(
                    (core::num::Wrapping(__lhs) * core::num::Wrapping(__rhs)).0,
                ) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) / core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            / core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) / core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            / core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) % core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            % core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value =
                    (core::num::Wrapping(__lhs) % core::num::Wrapping(__rhs)).0;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match if __rhs == 0 {
                    None
                }
                else {
                    Some(
                        (core::num::Wrapping(__lhs)
                            % core::num::Wrapping(__rhs))
                        .0,
                    )
                } {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value = __lhs & __rhs;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = NonZeroSerial::_proven(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => NonZeroSerial::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<NonZeroSerial> for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value = __lhs | __rhs;
                let __value = NonZeroSerial::_proven(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => NonZeroSerial::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: NonZeroSerial,
                __rhs: NonZeroSerial,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = NonZeroSerial::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<NonZeroSerial> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = NonZeroSerial::_or_panic(__value);
                return __value;
            }
            type Value = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: NonZeroSerial,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = NonZeroSerial::raw(__lhs);
                let __rhs = __Seal::conv_non_zero_serial(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => NonZeroSerial::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for NonZeroSerial {
            type Output = NonZeroSerial;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for NonZeroSerial {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = (core::num::Wrapping(__lhs) << __rhs).0;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShlAssign<usize> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = (core::num::Wrapping(__lhs) << __rhs).0;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Shr<usize> for NonZeroSerial {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = (core::num::Wrapping(__lhs) >> __rhs).0;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = (core::num::Wrapping(__lhs) >> __rhs).0;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Not for NonZeroSerial {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for NonZeroSerial {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u32> for NonZeroSerial
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u32,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_non_zero_serial(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u32> for NonZeroSerial
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_non_zero_serial(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as __Seal>::conv_non_zero_serial(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as __Seal>::conv_non_zero_serial(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as __Seal>::conv_non_zero_serial(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as __Seal>::conv_non_zero_serial(*__rhs);
            }
        }
        impl PartialOrd for NonZeroSerial {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*__rhs);
            }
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
