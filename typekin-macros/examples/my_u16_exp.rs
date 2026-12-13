#[doc(hidden)]
mod __my_u16 {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub struct MyU16(u16);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<MyU16>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyU16>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_my_u16(self) -> u16;
        }
        trait __Make: __Seal {
            #[inline(always)]
            fn make(self) -> MyU16
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_my_u16(self);
                return MyU16::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU16, u16>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_my_u16(self);
                return MyU16::_try_make(raw);
            }
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for MyU16 {
            #[inline(always)]
            fn conv_my_u16(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl __Make for MyU16 {}
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_my_u16(self) -> u16 {
                return self as u16;
            }
        }
        impl __Bit for u16 {}
        impl __Make for u16 {}
        impl __Math for u16 {}
        impl __Rel for u16 {}
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_my_u16(self) -> u16 {
                return self as u16;
            }
        }
        impl __Make for u8 {}
        #[cfg(target_pointer_width = "16")]
        impl __Seal for usize {
            #[inline(always)]
            fn conv_my_u16(self) -> u16 {
                return self as u16;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl __Make for usize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> MyU16 {
                let wide = self;
                let raw = wide as u16;
                if !(wide as u128 <= u16::MAX as u128) {
                    core::panic!("MyU16: value rejected")
                }
                return MyU16::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU16, u16> {
                let wide = self;
                let raw = wide as u16;
                if !(wide as u128 <= u16::MAX as u128) {
                    return Err(raw);
                }
                return MyU16::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: MyU16,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: MyU16,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: MyU16,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: MyU16,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: MyU16,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                lhs: MyU16,
                rhs: Self,
            ) -> Self::Output;
        }
        impl MyU16 {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u16::BITS;
        }
        impl MyU16 {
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
            pub const fn to_be_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u16>()] {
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
                return Self::_result_or_panic(u16::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_ne_bytes(__bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_be_bytes(__bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le_bytes(__bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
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
            pub fn cast_signed(self) -> i16 {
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
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl MyU16 {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> MyU16
            where
                __T: __Make,
            {
                return <__T as __Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<MyU16, u16>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u16) -> MyU16 {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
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
            pub const fn into_u16(self) -> u16 {
                let it = Self::raw(self);
                return it as u16;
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
            ) -> Result<Self, u16>
            where
                __F: FnOnce(u16) -> u16,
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
                __F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                return Self(value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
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
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u16;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(u16::MIN);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(u16::MAX);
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
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _result_or_panic(value: u16) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl MyU16 {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u16) as u16;
            }
        }
        impl AsRef<u16> for MyU16 {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU16 {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let value =
                    match <u16 as core::str::FromStr>::from_str(__source) {
                        Ok(value) => value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(value));
            }
        }
        impl From<MyU16> for usize {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<MyU16> for isize {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_isize(value);
            }
        }
        impl From<MyU16> for u16 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_u16(value);
            }
        }
        impl From<MyU16> for u32 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_u32(value);
            }
        }
        impl From<MyU16> for u64 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_u64(value);
            }
        }
        impl From<MyU16> for u128 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_u128(value);
            }
        }
        impl From<MyU16> for i32 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_i32(value);
            }
        }
        impl From<MyU16> for i64 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_i64(value);
            }
        }
        impl From<MyU16> for i128 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_i128(value);
            }
        }
        impl From<MyU16> for f32 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_f32(value);
            }
        }
        impl From<MyU16> for f64 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return <MyU16>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<MyU16> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return <MyU16>::try_into_isize(value);
            }
        }
        impl TryFrom<MyU16> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return <MyU16>::try_into_u8(value);
            }
        }
        impl TryFrom<MyU16> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return <MyU16>::try_into_i8(value);
            }
        }
        impl TryFrom<MyU16> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return <MyU16>::try_into_i16(value);
            }
        }
        impl core::fmt::Debug for MyU16 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyU16").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU16 {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl Eq for MyU16 {}
        impl Ord for MyU16 {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl __AddRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs + rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_add(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<MyU16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __AddRhs>::add(*self, rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs + rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_add(
                lhs: MyU16,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __AddRhs>::add(*self, rhs);
            }
        }
        impl __SubRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs - rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<MyU16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __SubRhs>::sub(*self, rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs - rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU16,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __SubRhs>::sub(*self, rhs);
            }
        }
        impl __MulRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs * rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<MyU16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __MulRhs>::mul(*self, rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs * rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU16,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __MulRhs>::mul(*self, rhs);
            }
        }
        impl __DivRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs / rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_div(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<MyU16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __DivRhs>::div(*self, rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs / rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_div(
                lhs: MyU16,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __DivRhs>::div(*self, rhs);
            }
        }
        impl __RemRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs % rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<MyU16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __RemRhs>::rem(*self, rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs % rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
            type Value = MyU16;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU16,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU16::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u16> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __RemRhs>::rem(*self, rhs);
            }
        }
        impl __BitAndRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitand(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs & rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<MyU16> for MyU16 {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            fn bitand(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs & rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u16> for MyU16 {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl __BitOrRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitor(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs | rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<MyU16> for MyU16 {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            fn bitor(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs | rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u16> for MyU16 {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl __BitXorRhs for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitxor(
                lhs: MyU16,
                rhs: MyU16,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = MyU16::raw(rhs);
                let value = lhs ^ rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<MyU16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyU16,
            ) -> Self::Output {
                return <MyU16 as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<MyU16> for MyU16 {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyU16,
            ) {
                *self = <MyU16 as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyU16;
            #[inline(always)]
            fn bitxor(
                lhs: MyU16,
                rhs: __T,
            ) -> Self::Output {
                let lhs = MyU16::raw(lhs);
                let rhs = __Seal::conv_my_u16(rhs);
                let value = lhs ^ rhs;
                let value = MyU16::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u16> for MyU16 {
            type Output = MyU16;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u16> for MyU16 {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = <u16 as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<u32> for MyU16 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShlAssign<u32> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<u32> for MyU16 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShrAssign<u32> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Not for MyU16 {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for MyU16 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU16 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU16 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU16 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for MyU16
        where
            u16: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u16 as __Seal>::conv_my_u16(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for MyU16
        where
            u16: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u16 as __Seal>::conv_my_u16(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as __Seal>::conv_my_u16(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as __Seal>::conv_my_u16(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as __Seal>::conv_my_u16(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as __Seal>::conv_my_u16(*rhs);
            }
        }
        impl PartialOrd for MyU16 {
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
pub use __my_u16::MyU16;
#[doc(hidden)]
#[allow(dead_code)]
#[allow(non_snake_case)]
mod __typekin_marker_tree_for_MyU16 {
    trait MarkerTreeRoot {}
    #[allow(private_bounds)]
    pub trait Unit:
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
    pub struct Byte;

    impl MarkerTreeRoot for Byte {}
    impl Unit for Byte {}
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
    pub struct Word;

    impl MarkerTreeRoot for Word {}
    impl Unit for Word {}
}
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyU16::Byte;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyU16::Unit;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyU16::Word;

fn main() {
    let lhs = 0b1101u16;
    let rhs = 0b0110u16;

    let lhs = MyU16::of(lhs);

    println!("{:?}", lhs + rhs);
    println!("{:?}", lhs | rhs);
    println!("{:?}", lhs.byte0());
}
