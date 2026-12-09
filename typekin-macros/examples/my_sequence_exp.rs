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
        trait Seal<D: Direction> {
            fn conv_seq_point(self) -> u32;
        }
        trait Make<D: Direction>: Seal<D> {
            fn make(self) -> SeqPoint<D>;

            fn try_make(self) -> Result<SeqPoint<D>, u32>;
        }
        trait Rel<D: Direction>: Seal<D> {}
        impl<D: Direction> Seal<D> for SeqPoint<D> {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl<D: Direction> Make<D> for SeqPoint<D> {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Rel<D> for SeqPoint<D> {}
        impl<D: Direction> Seal<D> for u16 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> Make<D> for u16 {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Seal<D> for u32 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> Make<D> for u32 {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Seal<D> for u8 {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        impl<D: Direction> Make<D> for u8 {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Seal<D> for usize {
            #[inline(always)]
            fn conv_seq_point(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Make<D> for usize {
            #[inline(always)]
            fn make(self) -> SeqPoint<D> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqPoint<D>, u32> {
                let raw = <Self as Seal<D>>::conv_seq_point(self);
                return <SeqPoint<D>>::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs<D: Direction> {
            type Output;
            fn add(
                lhs: SeqPoint<D>,
                rhs: Self,
            ) -> Self::Output;
        }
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
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> SeqPoint<D>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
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
                let it = Self::raw(self);
                return it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let it = Self::raw(self);
                return it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let it = Self::raw(self);
                return it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let it = Self::raw(self);
                return it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let it = Self::raw(self);
                return it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let it = Self::raw(self);
                return it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let it = Self::raw(self);
                return it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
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
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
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
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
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
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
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
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return {
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(it, core::marker::PhantomData)
                };
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some({
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return Some({
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok({
                    let () = <SeqPoint<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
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
        impl<D: Direction> AddRhs<D> for SeqOffset<D> {
            type Output = SeqPoint<D>;
            #[inline(always)]
            fn add(
                lhs: SeqPoint<D>,
                rhs: SeqOffset<D>,
            ) -> Self::Output {
                let lhs = <SeqPoint<D>>::raw(lhs);
                let rhs = <SeqPoint<D>>::offset_raw(rhs);
                let value = lhs.wrapping_add(rhs);
                let value = <SeqPoint<D>>::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqPoint<D> {
            type Output = SeqPoint<D>;
            #[inline(always)]
            fn add(
                self,
                rhs: SeqOffset<D>,
            ) -> Self::Output {
                return <SeqOffset<D> as AddRhs<D>>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::AddAssign<SeqOffset<D>> for SeqPoint<D> {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: SeqOffset<D>,
            ) {
                *self = <SeqOffset<D> as AddRhs<D>>::add(*self, rhs);
            }
        }
        impl<D: Direction> SubRhs<D> for SeqPoint<D> {
            type Output = SeqOffset<D>;
            #[inline(always)]
            fn sub(
                lhs: SeqPoint<D>,
                rhs: SeqPoint<D>,
            ) -> Self::Output {
                let lhs = <SeqPoint<D>>::raw(lhs);
                let rhs = <SeqPoint<D>>::raw(rhs);
                let value = lhs.wrapping_sub(rhs);
                return <SeqPoint<D>>::into_offset(value);
            }
        }
        #[allow(private_bounds)]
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
        impl<D: Direction> SubRhs<D> for SeqOffset<D> {
            type Output = SeqPoint<D>;
            #[inline(always)]
            fn sub(
                lhs: SeqPoint<D>,
                rhs: SeqOffset<D>,
            ) -> Self::Output {
                let lhs = <SeqPoint<D>>::raw(lhs);
                let rhs = <SeqPoint<D>>::offset_raw(rhs);
                let value = lhs.wrapping_sub(rhs);
                let value = <SeqPoint<D>>::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::Sub<SeqOffset<D>> for SeqPoint<D> {
            type Output = SeqPoint<D>;
            #[inline(always)]
            fn sub(
                self,
                rhs: SeqOffset<D>,
            ) -> Self::Output {
                return <SeqOffset<D> as SubRhs<D>>::sub(self, rhs);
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
        trait Seal<D: Direction> {
            fn conv_seq_offset(self) -> i32;
        }
        trait Make<D: Direction>: Seal<D> {
            fn make(self) -> SeqOffset<D>;

            fn try_make(self) -> Result<SeqOffset<D>, i32>;
        }
        trait Math<D: Direction>: Seal<D> {}
        trait Bit<D: Direction>: Seal<D> {}
        trait Rel<D: Direction>: Seal<D> {}
        impl<D: Direction> Seal<D> for SeqOffset<D> {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return Self::raw(self);
            }
        }
        impl<D: Direction> Make<D> for SeqOffset<D> {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Math<D> for SeqOffset<D> {}
        impl<D: Direction> Rel<D> for SeqOffset<D> {}
        impl<D: Direction> Seal<D> for i16 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for i16 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Seal<D> for i32 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for i32 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Seal<D> for i8 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for i8 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Seal<D> for isize {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl<D: Direction> Make<D> for isize {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Seal<D> for u16 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for u16 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        impl<D: Direction> Seal<D> for u8 {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        impl<D: Direction> Make<D> for u8 {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> Seal<D> for usize {
            #[inline(always)]
            fn conv_seq_offset(self) -> i32 {
                return self as i32;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl<D: Direction> Make<D> for usize {
            #[inline(always)]
            fn make(self) -> SeqOffset<D> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SeqOffset<D>, i32> {
                let raw = <Self as Seal<D>>::conv_seq_offset(self);
                return <SeqOffset<D>>::_try_make(raw);
            }
        }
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
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> SeqOffset<D>
            where
                T: Make<D>,
            {
                return <T as Make<D>>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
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
                let it = Self::raw(self);
                return it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let it = Self::raw(self);
                return it as i32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let it = Self::raw(self);
                return it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let it = Self::raw(self);
                return it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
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
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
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
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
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
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as i32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as i32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as i32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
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
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: i32) -> Self {
                return {
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(it, core::marker::PhantomData)
                };
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: i32) -> Result<Self, i32> {
                return Ok(Self::_or_panic(it));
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: i32) -> Option<Self> {
                return Some({
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
                });
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: i32) -> Option<Self> {
                return Some({
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <i32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok({
                    let () = <SeqOffset<D>>::__TYPEKIN_LAYOUT_ASSERT;
                    Self(value, core::marker::PhantomData)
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::AddAssign<SeqOffset<D>> for SeqOffset<D> {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: SeqOffset<D>,
            ) {
                *self = <SeqOffset<D> as AddRhs<D>>::add(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl<D: Direction> core::ops::SubAssign<SeqOffset<D>> for SeqOffset<D> {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: SeqOffset<D>,
            ) {
                *self = <SeqOffset<D> as SubRhs<D>>::sub(*self, rhs);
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
        trait Seal {
            fn conv_wrapping_counter(self) -> u32;
        }
        trait Make: Seal {
            fn make(self) -> WrappingCounter;

            fn try_make(self) -> Result<WrappingCounter, u32>;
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
        impl Make for WrappingCounter {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(raw);
            }
        }
        impl Seal for u16 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u16 {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(raw);
            }
        }
        impl Seal for u32 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl Bit for u32 {}
        impl Make for u32 {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(raw);
            }
        }
        impl Math for u32 {}
        impl Rel for u32 {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u8 {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Seal for usize {
            #[inline(always)]
            fn conv_wrapping_counter(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Make for usize {
            #[inline(always)]
            fn make(self) -> WrappingCounter {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<WrappingCounter, u32> {
                let raw = <Self as Seal>::conv_wrapping_counter(self);
                return WrappingCounter::_try_make(raw);
            }
        }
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
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl WrappingCounter {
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
            pub fn saturating_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn saturating_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn saturating_mul(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_saturating_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn saturating_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(rhs)),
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
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_rem(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_wrapping_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn wrapping_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(exp),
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
            #[track_caller]
            pub fn strict_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(rhs)),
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
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shl(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shr(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_add(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_sub(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_neg(self) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_mul(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div_euclid(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem_euclid(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_shl(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shl(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_shr(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shr(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub fn overflowing_pow(
                self,
                exp: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_pow(exp);
                return (Self::_result_or_panic(value), overflowed);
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> WrappingCounter
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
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
                let it = Self::raw(self);
                return it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let it = Self::raw(self);
                return it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let it = Self::raw(self);
                return it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let it = Self::raw(self);
                return it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let it = Self::raw(self);
                return it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let it = Self::raw(self);
                return it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let it = Self::raw(self);
                return it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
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
                return Ok(Self(core::num::Wrapping(value)));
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
                return Self(core::num::Wrapping(value));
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
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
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
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return Self(core::num::Wrapping(it));
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some(Self(core::num::Wrapping(value)));
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _result_or_panic(value: u32) -> Self {
                return Self(core::num::Wrapping(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return Some(Self(core::num::Wrapping(value)));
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(core::num::Wrapping(value)));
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("WrappingCounter")
                    .field(&self.0.0)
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
                return core::hash::Hash::hash(&self.0.0, state);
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
                let value =
                    (core::num::Wrapping(lhs) + core::num::Wrapping(rhs)).0;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::AddAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as AddRhs>::add(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) + core::num::Wrapping(rhs)).0;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as AddRhs>::add(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) - core::num::Wrapping(rhs)).0;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::SubAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as SubRhs>::sub(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) - core::num::Wrapping(rhs)).0;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as SubRhs>::sub(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) * core::num::Wrapping(rhs)).0;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::MulAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as MulRhs>::mul(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) * core::num::Wrapping(rhs)).0;
                let value = WrappingCounter::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as MulRhs>::mul(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => WrappingCounter::_make(value),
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
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as DivRhs>::div(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => WrappingCounter::_make(value),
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
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as DivRhs>::div(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => WrappingCounter::_make(value),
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
                rhs: WrappingCounter,
            ) -> Self::Output {
                return <WrappingCounter as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as RemRhs>::rem(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => WrappingCounter::_make(value),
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
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for WrappingCounter {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as RemRhs>::rem(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as BitAndRhs>::bitand(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitAndRhs>::bitand(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as BitOrRhs>::bitor(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitOrRhs>::bitor(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<WrappingCounter> for WrappingCounter {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: WrappingCounter,
            ) {
                *self = <WrappingCounter as BitXorRhs>::bitxor(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for WrappingCounter {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<usize> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = (core::num::Wrapping(lhs) << rhs).0;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShlAssign<usize> for WrappingCounter {
            #[inline(always)]
            fn shl_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = (core::num::Wrapping(lhs) << rhs).0;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<usize> for WrappingCounter {
            type Output = Self;
            #[inline(always)]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = (core::num::Wrapping(lhs) >> rhs).0;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShrAssign<usize> for WrappingCounter {
            #[inline(always)]
            fn shr_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = (core::num::Wrapping(lhs) >> rhs).0;
                *self = Self::_or_panic(value);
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
        impl PartialEq<WrappingCounter> for u32 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &WrappingCounter,
            ) -> bool {
                return *self == WrappingCounter::raw(*rhs);
            }
        }
        impl PartialOrd<WrappingCounter> for u32 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &WrappingCounter,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = WrappingCounter::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &WrappingCounter,
            ) -> bool {
                return *self < WrappingCounter::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &WrappingCounter,
            ) -> bool {
                return *self <= WrappingCounter::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &WrappingCounter,
            ) -> bool {
                return *self > WrappingCounter::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &WrappingCounter,
            ) -> bool {
                return *self >= WrappingCounter::raw(*rhs);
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
        trait Seal {
            fn conv_non_zero_serial(self) -> u32;
        }
        trait Make: Seal {
            fn make(self) -> NonZeroSerial;

            fn try_make(self) -> Result<NonZeroSerial, u32>;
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
        impl Make for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> NonZeroSerial {
                let raw = <Self as Seal>::conv_non_zero_serial(self);
                return NonZeroSerial::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<NonZeroSerial, u32> {
                let raw = <Self as Seal>::conv_non_zero_serial(self);
                return NonZeroSerial::_try_make(raw);
            }
        }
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
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl NonZeroSerial {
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_add(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_add(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_add(Self::raw(rhs)),
                ) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_sub(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_sub(Self::raw(rhs)),
                ) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_mul(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_mul(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_mul(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_mul(Self::raw(rhs)),
                ) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn saturating_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_saturating_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).saturating_pow(exp)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_add(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_add(Self::raw(rhs)))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_sub(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_sub(Self::raw(rhs)))
                {
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_mul(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_mul(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_mul(Self::raw(rhs)))
                {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_rem(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn wrapping_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_wrapping_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_pow(exp)) {
                    Some(value) => Self::_make(value),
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(rhs)),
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
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shl(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shr(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn strict_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_pow(exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_add(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_sub(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_neg(self) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_mul(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_div_euclid(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_rem_euclid(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_shl(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shl(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_shr(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shr(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn overflowing_pow(
                self,
                exp: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_pow(exp);
                return (Self::_result_or_panic(value), overflowed);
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
            #[allow(private_bounds)]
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
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some((core::num::Wrapping(lhs) << rhs).0) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some((core::num::Wrapping(lhs) >> rhs).0) {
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
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> NonZeroSerial
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<NonZeroSerial, u32>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
                let it = Self::raw(self);
                return it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let it = Self::raw(self);
                return it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let it = Self::raw(self);
                return it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let it = Self::raw(self);
                return it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let it = Self::raw(self);
                return it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let it = Self::raw(self);
                return it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let it = Self::raw(self);
                return it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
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
                    Ok(Self(core::num::Wrapping({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })))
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
                    Self(core::num::Wrapping({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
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
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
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
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(core::num::Wrapping({
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("NonZeroSerial: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(value) }
            }));
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(core::num::Wrapping({
                let value = u32::MAX;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("NonZeroSerial: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(value) }
            }));
            #[doc = " `raw` clamped into the domain `1..`: `raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn make_clamped(raw: u32) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!((raw >= (1)), "typekin clamp violated",);
                return Self(core::num::Wrapping({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                }));
            }
            #[doc = " `value` rounded half away from zero, then clamped into the domain `1..`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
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
                debug_assert!((raw >= (1)), "typekin clamp violated",);
                return Some(Self(core::num::Wrapping({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                })));
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_make(it: u32) -> Result<Self, u32> {
                return if it >= 1 {
                    Ok(Self(core::num::Wrapping({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })))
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
                    Self(core::num::Wrapping({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    core::panic!("NonZeroSerial: value not in 1..")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u32) -> Result<Self, u32> {
                return if it >= 1 {
                    Ok(Self(core::num::Wrapping({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })))
                }
                else {
                    Err(it)
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u32) -> Self {
                debug_assert!((raw >= (1)), "typekin closure proof violated",);
                return Self(core::num::Wrapping({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("NonZeroSerial: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn within_read(value: u32) -> Option<Self> {
                return if value >= 1 {
                    Some(Self(core::num::Wrapping({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })))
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
                    Self(core::num::Wrapping({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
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
                    Some(Self(core::num::Wrapping({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })))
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
                    let non_zero: &core::num::NonZeroU32 = &self.0.0;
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
                    Ok(Self(core::num::Wrapping({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("NonZeroSerial: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("NonZeroSerial")
                    .field(&self.0.0.get())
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
                return core::hash::Hash::hash(&self.0.0.get(), state);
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
                let value =
                    (core::num::Wrapping(lhs) + core::num::Wrapping(rhs)).0;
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
                return match Some(
                    (core::num::Wrapping(lhs) + core::num::Wrapping(rhs)).0,
                ) {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as AddRhs>::add(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) + core::num::Wrapping(rhs)).0;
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
                return match Some(
                    (core::num::Wrapping(lhs) + core::num::Wrapping(rhs)).0,
                ) {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: u32,
            ) -> Self::Output {
                return <u32 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as AddRhs>::add(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) - core::num::Wrapping(rhs)).0;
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
                return match Some(
                    (core::num::Wrapping(lhs) - core::num::Wrapping(rhs)).0,
                ) {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as SubRhs>::sub(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) - core::num::Wrapping(rhs)).0;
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
                return match Some(
                    (core::num::Wrapping(lhs) - core::num::Wrapping(rhs)).0,
                ) {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: u32,
            ) -> Self::Output {
                return <u32 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as SubRhs>::sub(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) * core::num::Wrapping(rhs)).0;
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
                return match Some(
                    (core::num::Wrapping(lhs) * core::num::Wrapping(rhs)).0,
                ) {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as MulRhs>::mul(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) * core::num::Wrapping(rhs)).0;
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
                return match Some(
                    (core::num::Wrapping(lhs) * core::num::Wrapping(rhs)).0,
                ) {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: u32,
            ) -> Self::Output {
                return <u32 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as MulRhs>::mul(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as DivRhs>::div(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) / core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as DivRhs>::div(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: NonZeroSerial,
            ) -> Self::Output {
                return <NonZeroSerial as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as RemRhs>::rem(*self, rhs);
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
                let value =
                    (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0;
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
                    Some(
                        (core::num::Wrapping(lhs) % core::num::Wrapping(rhs)).0,
                    )
                } {
                    Some(value) => NonZeroSerial::_make(value),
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
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as RemRhs>::rem(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as BitAndRhs>::bitand(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl BitOrRhs for NonZeroSerial {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<NonZeroSerial> for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = NonZeroSerial;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for NonZeroSerial {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitOrRhs>::bitor(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<NonZeroSerial> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: NonZeroSerial,
            ) {
                *self = <NonZeroSerial as BitXorRhs>::bitxor(*self, rhs);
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
        #[allow(private_bounds)]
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
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<usize> for NonZeroSerial {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = (core::num::Wrapping(lhs) << rhs).0;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShlAssign<usize> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = (core::num::Wrapping(lhs) << rhs).0;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<usize> for NonZeroSerial {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = (core::num::Wrapping(lhs) >> rhs).0;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShrAssign<usize> for NonZeroSerial {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = (core::num::Wrapping(lhs) >> rhs).0;
                *self = Self::_or_panic(value);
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
        impl PartialEq<NonZeroSerial> for u32 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &NonZeroSerial,
            ) -> bool {
                return *self == NonZeroSerial::raw(*rhs);
            }
        }
        impl PartialOrd<NonZeroSerial> for u32 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &NonZeroSerial,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = NonZeroSerial::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &NonZeroSerial,
            ) -> bool {
                return *self < NonZeroSerial::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &NonZeroSerial,
            ) -> bool {
                return *self <= NonZeroSerial::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &NonZeroSerial,
            ) -> bool {
                return *self > NonZeroSerial::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &NonZeroSerial,
            ) -> bool {
                return *self >= NonZeroSerial::raw(*rhs);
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

    fn offset_raw(offset: SeqOffset<D>) -> u32 {
        return offset.raw() as u32;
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
