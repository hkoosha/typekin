#[doc(hidden)]
mod __position {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = " A position: differences are plain `f32`, and positions cannot be added."]
    pub struct Position(f32);

    #[allow(unused_imports)]
    use super::*;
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
            fn make(self) -> Position;

            fn try_make(self) -> Result<Position, f32>;
        }
        trait __Math: __Seal {}
        impl __Seal for Position {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return Self::raw(self);
            }
        }
        impl __Make for Position {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        impl __Seal for f32 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for f32 {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        impl __Seal for i16 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for i16 {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        impl __Seal for i8 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for i8 {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl __Seal for isize {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl __Make for isize {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for u16 {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        impl __Make for u8 {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl __Seal for usize {
            #[inline(always)]
            fn conv_position(self) -> f32 {
                return self as f32;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl __Make for usize {
            #[inline(always)]
            fn make(self) -> Position {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Position, f32> {
                let __raw = <Self as __Seal>::conv_position(self);
                return Position::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Position,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl Position {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Position
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Position, f32>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: f32) -> Position {
                return Self::_or_panic(__it);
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
                let __it = Self::raw(self);
                return __it as f32;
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
            ) -> Result<Self, f32>
            where
                __F: FnOnce(f32) -> f32,
            {
                let __value = __function(Self::raw(self));
                return Ok(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(f32) -> f32,
            {
                let __value = __function(Self::raw(self));
                return Self(__value);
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
                let __r = Self::raw(self);
                let __t = __r as usize;
                return if __t as f32 == __r { Ok(__t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                return if __t as f32 == __r && __r < 4294967296.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                return if __t as f32 == __r && __r < 18446744073709551616.0 {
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
                return if __t as f32 == __r { Ok(__t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                return if __t as f32 == __r && __r < 2147483648.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                return if __t as f32 == __r && __r < 9223372036854775808.0 {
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
                return if __t as f32 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                return if __t as f32 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                return if __t as f32 == __r && __r < 4294967296.0 {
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
                return if __t as f32 == __r && __r < 18446744073709551616.0 {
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
                return if __t as f32 == __r && __r < f32::INFINITY {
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
                return if __t as f32 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                return if __t as f32 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                return if __t as f32 == __r && __r < 2147483648.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let __r = Self::raw(self);
                let __t = __r as i64;
                return if __t as f32 == __r && __r < 9223372036854775808.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let __r = Self::raw(self);
                let __t = __r as i128;
                return if __t as f32 == __r
                    && __r < 170141183460469231731687303715884105728.0
                {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(__it: f32) -> Result<Self, f32> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: f32) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: f32) -> Result<Self, f32> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: f32) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Position {}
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
                let __value =
                    match <f32 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(__value));
            }
        }
        impl Into<f32> for Position {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Position {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<usize> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        impl TryInto<isize> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<u32> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return Self::try_into_u32(self);
            }
        }
        impl TryInto<u64> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return Self::try_into_u64(self);
            }
        }
        impl TryInto<u128> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u128, Self::Error> {
                return Self::try_into_u128(self);
            }
        }
        impl TryInto<i8> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<i64> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i64, Self::Error> {
                return Self::try_into_i64(self);
            }
        }
        impl TryInto<i128> for Position {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i128, Self::Error> {
                return Self::try_into_i128(self);
            }
        }
        impl core::fmt::Debug for Position {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("Position").field(&self.0).finish();
            }
        }
        impl __SubRhs for Position {
            type Output = f32;
            #[inline(always)]
            fn sub(
                __lhs: Position,
                __rhs: Position,
            ) -> Self::Output {
                let __lhs = Position::raw(__lhs);
                let __rhs = Position::raw(__rhs);
                let __value = __lhs - __rhs;
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Position> for Position {
            type Output = f32;
            #[inline(always)]
            fn sub(
                self,
                __rhs: Position,
            ) -> Self::Output {
                return <Position as __SubRhs>::sub(self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = f32;
            #[inline(always)]
            fn sub(
                __lhs: Position,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Position::raw(__lhs);
                let __rhs = __Seal::conv_position(__rhs);
                let __value = __lhs - __rhs;
                return __value;
            }
        }
        impl PartialOrd for Position {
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
        impl core::fmt::LowerExp for Position {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperExp for Position {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&__raw, __f);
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
