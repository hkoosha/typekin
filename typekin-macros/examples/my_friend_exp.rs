#![feature(const_clone)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(derive_const)]

#[doc(hidden)]
mod __page_header {
    #[repr(transparent)]
    #[derive(::core::marker::Copy)]
    #[derive_const(::core::clone::Clone)]
    #[derive_const(::core::cmp::PartialEq)]
    pub(super) struct PageHeader(u32);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<PageHeader>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<PageHeader>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        {
            const fn copy<__T: Copy>() {}
            copy::<PageData>();
        }
        {
            const fn copy<__T: Copy>() {}
            copy::<PageId>();
        }
        {
            const fn copy<__T: Copy>() {}
            copy::<PageState>();
        }
        const trait __Seal {
            fn conv_page_header(self) -> u32;
        }
        const trait __Make: [const] __Seal {
            fn make(self) -> PageHeader;

            fn try_make(self) -> Result<PageHeader, u32>;
        }
        const trait __Math: [const] __Seal {}
        const trait __Bit: [const] __Seal {}
        const trait __Rel: [const] __Seal {}
        const impl __Seal for PageHeader {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return Self::raw(self);
            }
        }
        const impl __Seal for PageData {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return PageData::to_header(self);
            }
        }
        const impl __Bit for PageData {}
        const impl __Make for PageData {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_try_make(__raw);
            }
        }
        const impl __Math for PageData {}
        const impl __Rel for PageData {}
        const impl __Make for PageHeader {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_try_make(__raw);
            }
        }
        const impl __Seal for PageId {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return id_to_header(self);
            }
        }
        const impl __Bit for PageId {}
        const impl __Make for PageId {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_try_make(__raw);
            }
        }
        const impl __Math for PageId {}
        const impl __Rel for PageId {}
        const impl __Seal for PageState {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return state_to_header(self);
            }
        }
        const impl __Bit for PageState {}
        const impl __Make for PageState {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_try_make(__raw);
            }
        }
        const impl __Math for PageState {}
        const impl __Rel for PageState {}
        const impl __Seal for u16 {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        const impl __Make for u16 {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_try_make(__raw);
            }
        }
        const impl __Seal for u32 {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        const impl __Bit for u32 {}
        const impl __Make for u32 {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_try_make(__raw);
            }
        }
        const impl __Math for u32 {}
        const impl __Rel for u32 {}
        const impl __Seal for u8 {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        const impl __Make for u8 {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __raw = <Self as __Seal>::conv_page_header(self);
                return PageHeader::_try_make(__raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl __Seal for usize {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl __Make for usize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> PageHeader {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    core::panic!("PageHeader: value rejected")
                }
                return PageHeader::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    return Err(__raw);
                }
                return PageHeader::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __AddRhs {
            type Output;
            fn add(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __SubRhs {
            type Output;
            fn sub(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __MulRhs {
            type Output;
            fn mul(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __DivRhs {
            type Output;
            fn div(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __RemRhs {
            type Output;
            fn rem(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: PageHeader,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl PageHeader {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl PageHeader {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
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
            pub const fn rem_euclid(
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
            pub const fn div_euclid(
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
            pub const fn isqrt(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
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
            pub const fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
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
            pub const fn checked_rem_euclid(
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
            pub const fn checked_pow(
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
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_mul(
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
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_saturating_div(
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
            pub const fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_mul(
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
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div(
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
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem(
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
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div_euclid(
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
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem_euclid(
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
            pub const fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_pow(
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
            pub const fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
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
            pub const fn strict_sub(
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
            pub const fn strict_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_mul(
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
            pub const fn strict_div(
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
            pub const fn strict_rem(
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
            pub const fn strict_div_euclid(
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
            pub const fn strict_rem_euclid(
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
            pub const fn strict_shl(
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
            pub const fn strict_shr(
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
            pub const fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_mul(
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
            pub const fn overflowing_div(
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
            pub const fn overflowing_rem(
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
            pub const fn overflowing_div_euclid(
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
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shl(
                self,
                __right: Self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(__right), __n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shl(
                self,
                __right: Self,
                __n: u32,
            ) -> Option<Self> {
                return match if __n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(__right), __n))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                __right: Self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(__right), __n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shr(
                self,
                __right: Self,
                __n: u32,
            ) -> Option<Self> {
                return match if __n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(__right), __n))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_ceil(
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
            pub const fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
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
            pub const fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: [const] __AddRhs + [const] core::marker::Destruct,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: [const] __SubRhs + [const] core::marker::Destruct,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: [const] __MulRhs + [const] core::marker::Destruct,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: [const] __DivRhs + [const] core::marker::Destruct,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: [const] __RemRhs + [const] core::marker::Destruct,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shl(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shr(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl PageHeader {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub const fn of<__T>(__it: __T) -> PageHeader
            where
                __T: [const] __Make + [const] core::marker::Destruct,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn try_of<__T>(__it: __T) -> Result<PageHeader, u32>
            where
                __T: [const] __Make + [const] core::marker::Destruct,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u32) -> PageHeader {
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
            pub const fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u32>
            where
                __F:
                    [const] FnOnce(u32) -> u32 + [const] core::marker::Destruct,
            {
                let __value = __function(Self::raw(self));
                return Ok(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub const fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F:
                    [const] FnOnce(u32) -> u32 + [const] core::marker::Destruct,
            {
                let __value = __function(Self::raw(self));
                return Self(__value);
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
                return Self(__it);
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
                return Some(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(__value: u32) -> Self {
                return Self(__value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u32) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl PageHeader {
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
        impl AsRef<u32> for PageHeader {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for PageHeader {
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
                return Ok(Self(__value));
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        const impl Into<usize> for PageHeader {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        const impl Into<isize> for PageHeader {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        const impl Into<u32> for PageHeader {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        const impl Into<u64> for PageHeader {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        const impl Into<u128> for PageHeader {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        const impl Into<i64> for PageHeader {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        const impl Into<i128> for PageHeader {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        const impl Into<f64> for PageHeader {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        const impl TryInto<usize> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl TryInto<isize> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        const impl TryInto<u8> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        const impl TryInto<u16> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        const impl TryInto<i8> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        const impl TryInto<i16> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        const impl TryInto<i32> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        const impl TryInto<f32> for PageHeader {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("PageHeader").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for PageHeader {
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
        const impl Eq for PageHeader {}
        const impl Ord for PageHeader {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        const impl __AddRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_add(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __AddRhs>::add(*self, __rhs);
            }
        }
        const impl<__T> __AddRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs + __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_add(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::AddAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __AddRhs>::add(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __AddRhs>::add(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __AddRhs>::add(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __AddRhs>::add(*self, __rhs);
            }
        }
        const impl __SubRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_sub(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __SubRhs>::sub(*self, __rhs);
            }
        }
        const impl<__T> __SubRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs - __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_sub(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::SubAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __SubRhs>::sub(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __SubRhs>::sub(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __SubRhs>::sub(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __SubRhs>::sub(*self, __rhs);
            }
        }
        const impl __MulRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_mul(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __MulRhs>::mul(*self, __rhs);
            }
        }
        const impl<__T> __MulRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs * __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_mul(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::MulAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __MulRhs>::mul(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __MulRhs>::mul(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __MulRhs>::mul(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __MulRhs>::mul(*self, __rhs);
            }
        }
        const impl __DivRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_div(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __DivRhs>::div(*self, __rhs);
            }
        }
        const impl<__T> __DivRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs / __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_div(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::DivAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __DivRhs>::div(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __DivRhs>::div(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __DivRhs>::div(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __DivRhs>::div(*self, __rhs);
            }
        }
        const impl __RemRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_rem(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __RemRhs>::rem(*self, __rhs);
            }
        }
        const impl<__T> __RemRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs % __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_rem(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => PageHeader::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::RemAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __RemRhs>::rem(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __RemRhs>::rem(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __RemRhs>::rem(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __RemRhs>::rem(*self, __rhs);
            }
        }
        const impl __BitAndRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageHeader> for PageHeader {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        const impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs & __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        const impl __BitOrRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageHeader> for PageHeader {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        const impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs | __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        const impl __BitXorRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                __lhs: PageHeader,
                __rhs: PageHeader,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = PageHeader::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageHeader> for PageHeader {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: PageHeader,
            ) {
                *self = <PageHeader as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        const impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                __lhs: PageHeader,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageHeader::raw(__lhs);
                let __rhs = __Seal::conv_page_header(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = PageHeader::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: PageData,
            ) -> Self::Output {
                return <PageData as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: PageData,
            ) {
                *self = <PageData as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        const impl core::ops::Shl<usize> for PageHeader {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs << __rhs;
                return Self::_or_panic(__value);
            }
        }
        const impl core::ops::ShlAssign<usize> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs << __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        const impl core::ops::Shr<usize> for PageHeader {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_or_panic(__value);
            }
        }
        const impl core::ops::ShrAssign<usize> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        const impl core::ops::Not for PageHeader {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        const impl PartialEq<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &PageData,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <PageData as __Seal>::conv_page_header(*__rhs);
                return __lhs == __rhs;
            }
        }
        const impl PartialEq<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &PageId,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <PageId as __Seal>::conv_page_header(*__rhs);
                return __lhs == __rhs;
            }
        }
        const impl PartialEq<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &PageState,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <PageState as __Seal>::conv_page_header(*__rhs);
                return __lhs == __rhs;
            }
        }
        const impl PartialEq<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u32,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_page_header(*__rhs);
                return __lhs == __rhs;
            }
        }
        const impl PartialOrd<PageData> for PageHeader
        where
            PageData: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &PageData,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <PageData as __Seal>::conv_page_header(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    < <PageData as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    <= <PageData as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    > <PageData as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    >= <PageData as __Seal>::conv_page_header(*__rhs);
            }
        }
        const impl PartialOrd<PageId> for PageHeader
        where
            PageId: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &PageId,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <PageId as __Seal>::conv_page_header(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    < <PageId as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    <= <PageId as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    > <PageId as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    >= <PageId as __Seal>::conv_page_header(*__rhs);
            }
        }
        const impl PartialOrd<PageState> for PageHeader
        where
            PageState: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &PageState,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <PageState as __Seal>::conv_page_header(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    < <PageState as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    <= <PageState as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    > <PageState as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    >= <PageState as __Seal>::conv_page_header(*__rhs);
            }
        }
        const impl PartialOrd<u32> for PageHeader
        where
            u32: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_page_header(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as __Seal>::conv_page_header(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as __Seal>::conv_page_header(*__rhs);
            }
        }
        const impl PartialOrd for PageHeader {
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
use __page_header::PageHeader;

#[derive(Copy, Clone)]
struct PageId(u8);

#[derive(Copy, Clone)]
struct PageState(u8);

#[derive(Copy, Clone)]
struct PageData(u8);

const fn id_to_header(it: PageId) -> u32 {
    let bits = it.0 as u32;
    return bits << 24;
}

const fn state_to_header(it: PageState) -> u32 {
    let bits = it.0 as u32;
    return bits << 16;
}

impl PageData {
    const fn to_header(self) -> u32 {
        return self.0 as u32;
    }
}

fn main() {
    let id = PageId(0b0000_0101);
    let state = PageState(0b1010_1010);
    let data = PageData(0b1111_1111);

    // While id, state & data all have value of 0b1111, they will not overwrite
    // each other; because their friendship relationship guards how they are
    // cast into a PageHeader before being bit-or-ed into header:
    let mut header = PageHeader::make(0);
    header |= id;
    header |= state;
    header |= data;

    let expected = 0b00000101_10101010_00000000_11111111;
    // FORMAT:     ^ID......^ ^STATE.^ ^UNUSED^ ^DATA..^

    assert_eq!(header.raw(), expected);
}
