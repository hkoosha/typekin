#[doc(hidden)]
mod __meters {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub struct Meters(f64);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Meters>() == size_of::<f64>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Meters>() == align_of::<f64>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_meters(self) -> f64;
        }
        trait __Make: __Seal {
            fn make(self) -> Meters;

            fn try_make(self) -> Result<Meters, f64>;
        }
        trait __Math: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Meters {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return Self::raw(self);
            }
        }
        impl __Make for Meters {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Seal for f32 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for f32 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Seal for f64 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for f64 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Math for f64 {}
        impl __Rel for f64 {}
        impl __Seal for i16 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for i16 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Seal for i32 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for i32 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Seal for i8 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for i8 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Seal for isize {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Make for isize {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for u16 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for u32 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for u8 {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Seal for usize {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Make for usize {
            #[inline(always)]
            fn make(self) -> Meters {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64> {
                let __raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Meters,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Meters,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Meters,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Meters,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Meters,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl Meters {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Meters
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Meters, f64>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: f64) -> Meters {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f64 {
                return self.0;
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
            ) -> Result<Self, f64>
            where
                __F: FnOnce(f64) -> f64,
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
                __F: FnOnce(f64) -> f64,
            {
                let __value = __function(Self::raw(self));
                return Self(__value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                return if __t as f64 == __r && __r < 18446744073709551616.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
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
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                return if __t as f64 == __r && __r < 9223372036854775808.0 {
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
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let __r = Self::raw(self);
                let __t = __r as u64;
                return if __t as f64 == __r && __r < 18446744073709551616.0 {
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
                return if __t as f64 == __r
                    && __r < 340282366920938463463374607431768211456.0
                {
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
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let __r = Self::raw(self);
                let __t = __r as i64;
                return if __t as f64 == __r && __r < 9223372036854775808.0 {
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
                return if __t as f64 == __r
                    && __r < 170141183460469231731687303715884105728.0
                {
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
                return if __t as f64 == __r || __r.is_nan() {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(__it: f64) -> Result<Self, f64> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: f64) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: f64) -> Result<Self, f64> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _result_or_panic(__value: f64) -> Self {
                return Self(__value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: f64) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Meters {}
        impl AsRef<f64> for Meters {
            #[inline(always)]
            fn as_ref(&self) -> &f64 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Meters {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <f64 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(__value));
            }
        }
        impl Into<f64> for Meters {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<usize> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        impl TryInto<isize> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<u32> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return Self::try_into_u32(self);
            }
        }
        impl TryInto<u64> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return Self::try_into_u64(self);
            }
        }
        impl TryInto<u128> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u128, Self::Error> {
                return Self::try_into_u128(self);
            }
        }
        impl TryInto<i8> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<i64> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i64, Self::Error> {
                return Self::try_into_i64(self);
            }
        }
        impl TryInto<i128> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i128, Self::Error> {
                return Self::try_into_i128(self);
            }
        }
        impl TryInto<f32> for Meters {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for Meters {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("Meters").field(&self.0).finish();
            }
        }
        impl __AddRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn add(
                __lhs: Meters,
                __rhs: Meters,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = Meters::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn add(
                self,
                __rhs: Meters,
            ) -> Self::Output {
                return <Meters as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Meters> for Meters {
            #[inline(always)]
            fn add_assign(
                &mut self,
                __rhs: Meters,
            ) {
                *self = <Meters as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn add(
                __lhs: Meters,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = __Seal::conv_meters(__rhs);
                let __value = __lhs + __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn add(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<f64> for Meters {
            #[inline(always)]
            fn add_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                __lhs: Meters,
                __rhs: Meters,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = Meters::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                self,
                __rhs: Meters,
            ) -> Self::Output {
                return <Meters as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Meters> for Meters {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                __rhs: Meters,
            ) {
                *self = <Meters as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                __lhs: Meters,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = __Seal::conv_meters(__rhs);
                let __value = __lhs - __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<f64> for Meters {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                __lhs: Meters,
                __rhs: Meters,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = Meters::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                self,
                __rhs: Meters,
            ) -> Self::Output {
                return <Meters as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Meters> for Meters {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                __rhs: Meters,
            ) {
                *self = <Meters as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                __lhs: Meters,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = __Seal::conv_meters(__rhs);
                let __value = __lhs * __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<f64> for Meters {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn div(
                __lhs: Meters,
                __rhs: Meters,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = Meters::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn div(
                self,
                __rhs: Meters,
            ) -> Self::Output {
                return <Meters as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Meters> for Meters {
            #[inline(always)]
            fn div_assign(
                &mut self,
                __rhs: Meters,
            ) {
                *self = <Meters as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn div(
                __lhs: Meters,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = __Seal::conv_meters(__rhs);
                let __value = __lhs / __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn div(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<f64> for Meters {
            #[inline(always)]
            fn div_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                __lhs: Meters,
                __rhs: Meters,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = Meters::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                self,
                __rhs: Meters,
            ) -> Self::Output {
                return <Meters as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Meters> for Meters {
            #[inline(always)]
            fn rem_assign(
                &mut self,
                __rhs: Meters,
            ) {
                *self = <Meters as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                __lhs: Meters,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Meters::raw(__lhs);
                let __rhs = __Seal::conv_meters(__rhs);
                let __value = __lhs % __rhs;
                let __value = Meters::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<f64> for Meters {
            #[inline(always)]
            fn rem_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl core::ops::Neg for Meters {
            type Output = Self;
            #[inline(always)]
            fn neg(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = -__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl PartialEq<f64> for Meters
        where
            f64: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &f64,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <f64 as __Seal>::conv_meters(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<f64> for Meters
        where
            f64: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <f64 as __Seal>::conv_meters(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self) < <f64 as __Seal>::conv_meters(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    <= <f64 as __Seal>::conv_meters(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self) > <f64 as __Seal>::conv_meters(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    >= <f64 as __Seal>::conv_meters(*__rhs);
            }
        }
        impl PartialOrd for Meters {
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
        impl core::fmt::LowerExp for Meters {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperExp for Meters {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&__raw, __f);
            }
        }
        impl core::iter::Sum for Meters {
            #[inline(always)]
            fn sum<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded + __it),
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl<'__typekin_item> core::iter::Sum<&'__typekin_item Meters> for Meters {
            #[inline(always)]
            fn sum<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(*__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded + __it),
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl core::iter::Product for Meters {
            #[inline(always)]
            fn product<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded * __it),
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl<'__typekin_item> core::iter::Product<&'__typekin_item Meters> for Meters {
            #[inline(always)]
            fn product<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(*__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded * __it),
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __meters::Meters;

impl Meters {
    /// `0.0` for either zero, unlike `f64::signum`.
    pub fn signum(self) -> Self {
        let raw = self.raw();
        return match raw == 0.0 {
            true => Self::make(0.0),
            false => Self::make(raw.signum()),
        };
    }
}

fn main() {
    let width = Meters::make(2.5);
    let height = Meters::make(4.0);

    let area = width * height;
    assert_eq!(area.raw(), 10.0);
    assert_eq!((-width).raw(), -2.5);

    // NaN-able: no `Eq`, `Ord`, or `Hash`.
    let nan = Meters::make(f64::NAN);
    assert_eq!(nan.partial_cmp(&width), None);

    // Checked conversions reject rounding, NaN, and out-of-range values.
    assert_eq!(height.try_into_u8(), Ok(4));
    assert_eq!(width.try_into_u8(), Err(()));
    assert_eq!(nan.try_into_i64(), Err(()));

    assert_eq!(Meters::make(0.0).signum().raw(), 0.0);
    assert_eq!(width.signum().raw(), 1.0);

    let total: Meters = [
        width,
        height,
    ]
    .iter()
    .sum();
    println!("{total:?} {area:e}");
}
