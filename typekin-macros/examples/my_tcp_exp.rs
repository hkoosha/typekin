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
#[allow(dead_code)]
#[allow(non_snake_case)]
mod __typekin_marker_tree_for_SeqPoint {
    #[allow(unused_imports)]
    use super::*;
    trait MarkerTreeRoot {}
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
}
#[allow(unused_imports)]
use __typekin_marker_tree_for_SeqPoint::Direction;
#[allow(unused_imports)]
use __typekin_marker_tree_for_SeqPoint::In;
#[allow(unused_imports)]
use __typekin_marker_tree_for_SeqPoint::Out;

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

impl<D: Direction> SeqPoint<D> {
    /// The raw wrapped difference of two points, as an offset.
    #[inline(always)]
    const fn into_offset(difference: u32) -> SeqOffset<D> {
        return match SeqOffset::try_make(difference as i32) {
            Ok(value) => value,
            Err(_) => panic!("unvalidated sequence offset rejected"),
        };
    }
    #[inline(always)]
    const fn offset_raw(offset: SeqOffset<D>) -> u32 {
        return offset.raw() as u32;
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
