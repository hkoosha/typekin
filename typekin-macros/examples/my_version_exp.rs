//! A format version: every raw value deserializes, so the reader reports the
//! version it found instead of failing inside the deserializer.

#[doc(hidden)]
mod __format_version {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub struct FormatVersion(u16);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " A [`FormatVersion`] this build does not read: the version found."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct FormatVersionUnsupported(pub u16);

    impl FormatVersionUnsupported {
        #[doc = r" What failed, naming the type and the versions it reads."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "FormatVersion: version not in 1..=2";
        }
    }
    impl core::fmt::Display for FormatVersionUnsupported {
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            formatter.write_str("FormatVersion: version not in 1..=2: ")?;
            return write!(formatter, "{}", self.0);
        }
    }
    impl core::error::Error for FormatVersionUnsupported {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<FormatVersion>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<FormatVersion>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_format_version(self) -> u16;
        }
        trait Make: Seal {
            fn make(self) -> FormatVersion;

            fn try_make(self) -> Result<FormatVersion, u16>;
        }
        impl Seal for FormatVersion {
            #[inline(always)]
            fn conv_format_version(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for FormatVersion {
            #[inline(always)]
            fn make(self) -> FormatVersion {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<FormatVersion, u16> {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_try_make(raw);
            }
        }
        impl Seal for u16 {
            #[inline(always)]
            fn conv_format_version(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u16 {
            #[inline(always)]
            fn make(self) -> FormatVersion {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<FormatVersion, u16> {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_try_make(raw);
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_format_version(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u8 {
            #[inline(always)]
            fn make(self) -> FormatVersion {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<FormatVersion, u16> {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_try_make(raw);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Seal for usize {
            #[inline(always)]
            fn conv_format_version(self) -> u16 {
                return self as u16;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Make for usize {
            #[inline(always)]
            fn make(self) -> FormatVersion {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<FormatVersion, u16> {
                let raw = <Self as Seal>::conv_format_version(self);
                return FormatVersion::_try_make(raw);
            }
        }
        impl FormatVersion {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> FormatVersion
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<FormatVersion, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u16) -> FormatVersion {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
            }
            #[doc = " The version this build writes."]
            pub const CURRENT: Self = Self(2);
            #[doc = r" The versions this build reads, as written."]
            pub const SUPPORTED: &'static str = "1..=2";
            #[doc = " Whether this build reads this version: whether it lies in `1..=2`."]
            #[must_use]
            #[inline(always)]
            pub const fn is_supported(self) -> bool {
                let value = self.0;
                return (value >= 1) & (value <= 2);
            }
            #[doc = " This version where this build reads it (it lies in `1..=2`), else the error carrying it."]
            #[inline(always)]
            pub const fn require_supported(
                self
            ) -> Result<Self, FormatVersionUnsupported> {
                let value = self.0;
                if (value >= 1) & (value <= 2) {
                    return Ok(self);
                }
                return Err(FormatVersionUnsupported(value));
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u16) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u16) -> Result<Self, u16> {
                return Ok(Self::_or_panic(it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 65535u128)]));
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
            pub const fn within_read(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl FormatVersion {}
        impl core::fmt::Debug for FormatVersion {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("FormatVersion").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for FormatVersion {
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
        impl Eq for FormatVersion {}
        impl Ord for FormatVersion {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl core::fmt::Display for FormatVersion {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Display::fmt(&raw, f);
            }
        }
        impl PartialOrd for FormatVersion {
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
    };
}
#[allow(unused_imports)]
pub use __format_version::FormatVersion;
#[allow(unused_imports)]
pub use __format_version::FormatVersionUnsupported;

/// What this build reads: the version first, then the rest by version.
fn read(version: u16) -> Result<FormatVersion, FormatVersionUnsupported> {
    let found = FormatVersion::make(version);
    return found.require_supported();
}

fn main() {
    // Writers stamp the current version; readers compare versions.
    let written = FormatVersion::CURRENT;
    assert_eq!(written.raw(), 2);
    assert!(FormatVersion::make(1) < written);

    assert_eq!(read(1).map(FormatVersion::raw), Ok(1));
    let error = read(7).unwrap_err();
    assert_eq!(error.0, 7);
    println!("{error}; this build reads {}", FormatVersion::SUPPORTED);

    // Rejected by the types: `written + 1`, `written.next()`.
    assert!(!FormatVersion::make(0).is_supported());
    println!("writing version {written}");
}
