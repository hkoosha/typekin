#[doc(hidden)]
mod __meters {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub struct Meters(f64);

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
            #[inline(always)]
            fn make(self) -> Meters
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_meters(self);
                return Meters::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Meters, f64>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_meters(self);
                return Meters::_try_make(raw);
            }
        }
        trait __Math: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Meters {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return Self::raw(self);
            }
        }
        impl __Make for Meters {}
        impl __Seal for f32 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for f32 {}
        impl __Seal for f64 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for f64 {}
        impl __Math for f64 {}
        impl __Rel for f64 {}
        impl __Seal for i16 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for i16 {}
        impl __Seal for i32 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for i32 {}
        impl __Seal for i8 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for i8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Seal for isize {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Make for isize {}
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for u16 {}
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for u32 {}
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        impl __Make for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Seal for usize {
            #[inline(always)]
            fn conv_meters(self) -> f64 {
                return self as f64;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl __Make for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                lhs: Meters,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                lhs: Meters,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                lhs: Meters,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                lhs: Meters,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                lhs: Meters,
                rhs: Self,
            ) -> Self::Output;
        }
        impl Meters {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> Meters
            where
                __T: __Make,
            {
                return <__T as __Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Meters, f64>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: f64) -> Meters {
                return Self::_or_panic(it);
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
                let it = Self::raw(self);
                return it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                function: __F,
            ) -> Result<Self, f64>
            where
                __F: FnOnce(f64) -> f64,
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
                __F: FnOnce(f64) -> f64,
            {
                let value = function(Self::raw(self));
                return Self(value);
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
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r && r < 18446744073709551616.0 {
                    Ok(t)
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
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r && r < 9223372036854775808.0 {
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
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as f64 == r && r < 18446744073709551616.0 {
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
                return if t as f64 == r
                    && r < 340282366920938463463374607431768211456.0
                {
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
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as f64 == r && r < 9223372036854775808.0 {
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
                return if t as f64 == r
                    && r < 170141183460469231731687303715884105728.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as f64 == r || r.is_nan() {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(-f64::INFINITY);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(f64::INFINITY);
            #[inline(always)]
            pub const fn try_make(it: f64) -> Result<Self, f64> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: f64) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: f64) -> Result<Self, f64> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _result_or_panic(value: f64) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: f64) -> Option<Self> {
                return Some(Self(value));
            }
        }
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
                let value =
                    match <f64 as core::str::FromStr>::from_str(__source) {
                        Ok(value) => value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(value));
            }
        }
        impl From<Meters> for f64 {
            #[inline(always)]
            fn from(value: Meters) -> Self {
                return <Meters>::into_f64(value);
            }
        }
        impl TryFrom<Meters> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_usize(value);
            }
        }
        impl TryFrom<Meters> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_isize(value);
            }
        }
        impl TryFrom<Meters> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_u8(value);
            }
        }
        impl TryFrom<Meters> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_u16(value);
            }
        }
        impl TryFrom<Meters> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_u32(value);
            }
        }
        impl TryFrom<Meters> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_u64(value);
            }
        }
        impl TryFrom<Meters> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_u128(value);
            }
        }
        impl TryFrom<Meters> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_i8(value);
            }
        }
        impl TryFrom<Meters> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_i16(value);
            }
        }
        impl TryFrom<Meters> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_i32(value);
            }
        }
        impl TryFrom<Meters> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_i64(value);
            }
        }
        impl TryFrom<Meters> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_i128(value);
            }
        }
        impl TryFrom<Meters> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return <Meters>::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for Meters {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Meters").field(&self.0).finish();
            }
        }
        impl __AddRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn add(
                lhs: Meters,
                rhs: Meters,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = Meters::raw(rhs);
                let value = lhs + rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn add(
                self,
                rhs: Meters,
            ) -> Self::Output {
                return <Meters as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Meters> for Meters {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: Meters,
            ) {
                *self = <Meters as __AddRhs>::add(*self, rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn add(
                lhs: Meters,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = __Seal::conv_meters(rhs);
                let value = lhs + rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn add(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<f64> for Meters {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as __AddRhs>::add(*self, rhs);
            }
        }
        impl __SubRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                lhs: Meters,
                rhs: Meters,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = Meters::raw(rhs);
                let value = lhs - rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                self,
                rhs: Meters,
            ) -> Self::Output {
                return <Meters as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Meters> for Meters {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: Meters,
            ) {
                *self = <Meters as __SubRhs>::sub(*self, rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                lhs: Meters,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = __Seal::conv_meters(rhs);
                let value = lhs - rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn sub(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<f64> for Meters {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as __SubRhs>::sub(*self, rhs);
            }
        }
        impl __MulRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                lhs: Meters,
                rhs: Meters,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = Meters::raw(rhs);
                let value = lhs * rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                self,
                rhs: Meters,
            ) -> Self::Output {
                return <Meters as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Meters> for Meters {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: Meters,
            ) {
                *self = <Meters as __MulRhs>::mul(*self, rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                lhs: Meters,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = __Seal::conv_meters(rhs);
                let value = lhs * rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn mul(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<f64> for Meters {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as __MulRhs>::mul(*self, rhs);
            }
        }
        impl __DivRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn div(
                lhs: Meters,
                rhs: Meters,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = Meters::raw(rhs);
                let value = lhs / rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn div(
                self,
                rhs: Meters,
            ) -> Self::Output {
                return <Meters as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Meters> for Meters {
            #[inline(always)]
            fn div_assign(
                &mut self,
                rhs: Meters,
            ) {
                *self = <Meters as __DivRhs>::div(*self, rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn div(
                lhs: Meters,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = __Seal::conv_meters(rhs);
                let value = lhs / rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn div(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<f64> for Meters {
            #[inline(always)]
            fn div_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as __DivRhs>::div(*self, rhs);
            }
        }
        impl __RemRhs for Meters {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                lhs: Meters,
                rhs: Meters,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = Meters::raw(rhs);
                let value = lhs % rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Meters> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                self,
                rhs: Meters,
            ) -> Self::Output {
                return <Meters as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Meters> for Meters {
            #[inline(always)]
            fn rem_assign(
                &mut self,
                rhs: Meters,
            ) {
                *self = <Meters as __RemRhs>::rem(*self, rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                lhs: Meters,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Meters::raw(lhs);
                let rhs = __Seal::conv_meters(rhs);
                let value = lhs % rhs;
                let value = Meters::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<f64> for Meters {
            type Output = Meters;
            #[inline(always)]
            fn rem(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<f64> for Meters {
            #[inline(always)]
            fn rem_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as __RemRhs>::rem(*self, rhs);
            }
        }
        impl core::ops::Neg for Meters {
            type Output = Self;
            #[inline(always)]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return Self::_or_panic(value);
            }
        }
        impl PartialEq<f64> for Meters
        where
            f64: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <f64 as __Seal>::conv_meters(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<f64> for Meters
        where
            f64: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <f64 as __Seal>::conv_meters(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) < <f64 as __Seal>::conv_meters(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) <= <f64 as __Seal>::conv_meters(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) > <f64 as __Seal>::conv_meters(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) >= <f64 as __Seal>::conv_meters(*rhs);
            }
        }
        impl PartialOrd for Meters {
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
        impl core::fmt::LowerExp for Meters {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Meters {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl core::iter::Sum for Meters {
            #[inline(always)]
            fn sum<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Sum<&'__typekin_item Meters> for Meters {
            #[inline(always)]
            fn sum<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(raw);
            }
        }
        impl core::iter::Product for Meters {
            #[inline(always)]
            fn product<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Product<&'__typekin_item Meters> for Meters {
            #[inline(always)]
            fn product<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(raw);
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
