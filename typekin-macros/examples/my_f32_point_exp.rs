#[doc(hidden)]
mod __position {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = " A position: differences are plain `f32`, and positions cannot be added."]
    pub struct Position(f32);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Position>() == size_of::<f32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Position>() == align_of::<f32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_position(self) -> f32;
        }
        trait __Make: __Seal {
            #[inline(always)]
            fn make(self) -> Position
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(raw);
            }
        }
        impl __Seal for Position {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return Self::raw(self);
            }
        }
        impl __Make for Position {}
        impl __Seal for f32 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for f32 {}
        impl __Seal for i16 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for i16 {}
        impl __Seal for i8 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for i8 {}
        #[cfg(target_pointer_width = "16")]
        impl __Seal for isize {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl __Make for isize {}
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for u16 {}
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for u8 {}
        #[cfg(target_pointer_width = "16")]
        impl __Seal for usize {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl __Make for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                lhs: Position,
                rhs: Self,
            ) -> Self::Output;
        }
        impl Position {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> Position
            where
                __T: __Make,
            {
                return <__T as __Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Position, f32>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: f32) -> Position {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f32 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f32(self) -> f32 {
                let it = Self::raw(self);
                return it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                function: __F,
            ) -> Result<Self, f32>
            where
                __F: FnOnce(f32) -> f32,
            {
                let value = function(Self::raw(self));
                return Ok(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Self
            where
                __F: FnOnce(f32) -> f32,
            {
                let value = function(Self::raw(self));
                return Self(value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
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
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f32 == r && r < 4294967296.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f32 == r && r < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f32 == r && r < 2147483648.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f32 == r && r < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as f32 == r && r < 4294967296.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as f32 == r && r < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                return if t as f32 == r && r < f32::INFINITY {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as f32 == r && r < 2147483648.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as f32 == r && r < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let r = Self::raw(self);
                let t = r as i128;
                return if t as f32 == r
                    && r < 170141183460469231731687303715884105728.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(-f32::INFINITY);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(f32::INFINITY);
            #[inline(always)]
            pub const fn try_make(it: f32) -> Result<Self, f32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: f32) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: f32) -> Result<Self, f32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: f32) -> Option<Self> {
                return Some(Self(value));
            }
        }
        impl AsRef<f32> for Position {
            #[inline(always)]
            fn as_ref(&self) -> &f32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Position {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let value =
                    match <f32 as core::str::FromStr>::from_str(__source) {
                        Ok(value) => value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(value));
            }
        }
        impl From<Position> for f32 {
            #[inline(always)]
            fn from(value: Position) -> Self {
                return <Position>::into_f32(value);
            }
        }
        impl From<Position> for f64 {
            #[inline(always)]
            fn from(value: Position) -> Self {
                return <Position>::into_f64(value);
            }
        }
        impl TryFrom<Position> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_usize(value);
            }
        }
        impl TryFrom<Position> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_isize(value);
            }
        }
        impl TryFrom<Position> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_u8(value);
            }
        }
        impl TryFrom<Position> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_u16(value);
            }
        }
        impl TryFrom<Position> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_u32(value);
            }
        }
        impl TryFrom<Position> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_u64(value);
            }
        }
        impl TryFrom<Position> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_u128(value);
            }
        }
        impl TryFrom<Position> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_i8(value);
            }
        }
        impl TryFrom<Position> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_i16(value);
            }
        }
        impl TryFrom<Position> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_i32(value);
            }
        }
        impl TryFrom<Position> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_i64(value);
            }
        }
        impl TryFrom<Position> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return <Position>::try_into_i128(value);
            }
        }
        impl core::fmt::Debug for Position {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Position").field(&self.0).finish();
            }
        }
        impl __SubRhs for Position {
            type Output = f32;
            #[inline(always)]
            fn sub(
                lhs: Position,
                rhs: Position,
            ) -> Self::Output {
                let lhs = Position::raw(lhs);
                let rhs = Position::raw(rhs);
                let value = lhs - rhs;
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Position> for Position {
            type Output = f32;
            #[inline(always)]
            fn sub(
                self,
                rhs: Position,
            ) -> Self::Output {
                return <Position as __SubRhs>::sub(self, rhs);
            }
        }
        impl PartialOrd for Position {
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
        impl core::fmt::LowerExp for Position {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Position {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __position::Position;

fn main() {
    let start = Position::make(1.5);
    let end = Position::make(4.0);

    let offset: f32 = end - start;
    assert_eq!(offset, 2.5);
    assert!(start < end);

    println!("{offset}");
}
