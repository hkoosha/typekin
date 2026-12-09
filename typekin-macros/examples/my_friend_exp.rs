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
        const trait Seal {
            fn conv_page_header(self) -> u32;
        }
        const trait Make: [const] Seal {
            fn make(self) -> PageHeader;

            fn try_make(self) -> Result<PageHeader, u32>;
        }
        const trait Math: [const] Seal {}
        const trait Bit: [const] Seal {}
        const trait Rel: [const] Seal {}
        const impl Seal for PageHeader {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return Self::raw(self);
            }
        }
        const impl Seal for PageData {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return PageData::to_header(self);
            }
        }
        const impl Bit for PageData {}
        const impl Make for PageData {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        const impl Math for PageData {}
        const impl Rel for PageData {}
        const impl Make for PageHeader {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        const impl Seal for PageId {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return id_to_header(self);
            }
        }
        const impl Bit for PageId {}
        const impl Make for PageId {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        const impl Math for PageId {}
        const impl Rel for PageId {}
        const impl Seal for PageState {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return state_to_header(self);
            }
        }
        const impl Bit for PageState {}
        const impl Make for PageState {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        const impl Math for PageState {}
        const impl Rel for PageState {}
        const impl Seal for u16 {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        const impl Make for u16 {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        const impl Seal for u32 {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        const impl Bit for u32 {}
        const impl Make for u32 {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        const impl Math for u32 {}
        const impl Rel for u32 {}
        const impl Seal for u8 {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        const impl Make for u8 {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl Seal for usize {
            #[inline(always)]
            fn conv_page_header(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl Make for usize {
            #[inline(always)]
            fn make(self) -> PageHeader {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageHeader, u32> {
                let raw = <Self as Seal>::conv_page_header(self);
                return PageHeader::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait AddRhs {
            type Output;
            fn add(
                lhs: PageHeader,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: PageHeader,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait SubRhs {
            type Output;
            fn sub(
                lhs: PageHeader,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: PageHeader,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait MulRhs {
            type Output;
            fn mul(
                lhs: PageHeader,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: PageHeader,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait DivRhs {
            type Output;
            fn div(
                lhs: PageHeader,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: PageHeader,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait RemRhs {
            type Output;
            fn rem(
                lhs: PageHeader,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: PageHeader,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: PageHeader,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: PageHeader,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) const trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: PageHeader,
                rhs: Self,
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
            pub const fn rem_euclid(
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
            pub const fn div_euclid(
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
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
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
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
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
            pub const fn checked_rem_euclid(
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
            pub const fn checked_pow(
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
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_mul(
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
            pub const fn saturating_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_saturating_div(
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
            pub const fn saturating_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(rhs)),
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
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div(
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
            pub const fn wrapping_rem(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem(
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
            pub const fn wrapping_div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div_euclid(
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
            pub const fn wrapping_rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem_euclid(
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
            pub const fn wrapping_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_pow(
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
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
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
            pub const fn strict_sub(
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
            pub const fn strict_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_mul(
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
            pub const fn strict_div(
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
            pub const fn strict_rem(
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
            pub const fn strict_div_euclid(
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
            pub const fn strict_rem_euclid(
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
            pub const fn strict_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shl(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shr(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_add(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_sub(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_mul(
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
            pub const fn overflowing_div(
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
            pub const fn overflowing_rem(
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
            pub const fn overflowing_div_euclid(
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
            pub const fn overflowing_rem_euclid(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shl(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shl(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shr(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shr(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_pow(
                self,
                exp: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_pow(exp);
                return (Self::_result_or_panic(value), overflowed);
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
                right: Self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_ceil(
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
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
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
            pub const fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: [const] AddRhs + [const] core::marker::Destruct,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: [const] SubRhs + [const] core::marker::Destruct,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: [const] MulRhs + [const] core::marker::Destruct,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: [const] DivRhs + [const] core::marker::Destruct,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: [const] RemRhs + [const] core::marker::Destruct,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shl(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shl(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shr(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shr(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl PageHeader {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn of<T>(it: T) -> PageHeader
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn try_of<T>(it: T) -> Result<PageHeader, u32>
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> PageHeader {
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
            pub const fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u32>
            where
                F: [const] FnOnce(u32) -> u32 + [const] core::marker::Destruct,
            {
                let value = function(Self::raw(self));
                return Ok(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub const fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: [const] FnOnce(u32) -> u32 + [const] core::marker::Destruct,
            {
                let value = function(Self::raw(self));
                return Self(value);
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
                return Self(it);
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
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(value: u32) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return Some(Self(value));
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(value));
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("PageHeader").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for PageHeader {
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
        const impl Eq for PageHeader {}
        const impl Ord for PageHeader {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        const impl AddRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs + rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_add(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => PageHeader::_make(value),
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
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as AddRhs>::add(*self, rhs);
            }
        }
        const impl<T> AddRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs + rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_add(
                lhs: PageHeader,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => PageHeader::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::AddAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as AddRhs>::add(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as AddRhs>::add(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as AddRhs>::add(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as AddRhs>::add(*self, rhs);
            }
        }
        const impl SubRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs - rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_sub(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => PageHeader::_make(value),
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
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as SubRhs>::sub(*self, rhs);
            }
        }
        const impl<T> SubRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs - rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_sub(
                lhs: PageHeader,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => PageHeader::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::SubAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as SubRhs>::sub(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as SubRhs>::sub(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as SubRhs>::sub(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as SubRhs>::sub(*self, rhs);
            }
        }
        const impl MulRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs * rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_mul(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => PageHeader::_make(value),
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
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as MulRhs>::mul(*self, rhs);
            }
        }
        const impl<T> MulRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs * rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_mul(
                lhs: PageHeader,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => PageHeader::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::MulAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as MulRhs>::mul(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as MulRhs>::mul(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as MulRhs>::mul(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as MulRhs>::mul(*self, rhs);
            }
        }
        const impl DivRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs / rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_div(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => PageHeader::_make(value),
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
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as DivRhs>::div(*self, rhs);
            }
        }
        const impl<T> DivRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs / rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_div(
                lhs: PageHeader,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => PageHeader::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::DivAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as DivRhs>::div(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as DivRhs>::div(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as DivRhs>::div(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as DivRhs>::div(*self, rhs);
            }
        }
        const impl RemRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs % rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_rem(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => PageHeader::_make(value),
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
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<PageHeader> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as RemRhs>::rem(*self, rhs);
            }
        }
        const impl<T> RemRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs % rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
            type Value = PageHeader;
            #[inline(always)]
            fn checked_rem(
                lhs: PageHeader,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => PageHeader::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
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
        const impl core::ops::RemAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as RemRhs>::rem(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as RemRhs>::rem(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as RemRhs>::rem(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as RemRhs>::rem(*self, rhs);
            }
        }
        const impl BitAndRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs & rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageHeader> for PageHeader {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as BitAndRhs>::bitand(*self, rhs);
            }
        }
        const impl<T> BitAndRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs & rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as BitAndRhs>::bitand(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as BitAndRhs>::bitand(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as BitAndRhs>::bitand(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        const impl BitOrRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs | rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageHeader> for PageHeader {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as BitOrRhs>::bitor(*self, rhs);
            }
        }
        const impl<T> BitOrRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs | rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as BitOrRhs>::bitor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as BitOrRhs>::bitor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as BitOrRhs>::bitor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitOrRhs>::bitor(*self, rhs);
            }
        }
        const impl BitXorRhs for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                lhs: PageHeader,
                rhs: PageHeader,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = PageHeader::raw(rhs);
                let value = lhs ^ rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageHeader> for PageHeader {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: PageHeader,
            ) -> Self::Output {
                return <PageHeader as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageHeader> for PageHeader {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: PageHeader,
            ) {
                *self = <PageHeader as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        const impl<T> BitXorRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                lhs: PageHeader,
                rhs: T,
            ) -> Self::Output {
                let lhs = PageHeader::raw(lhs);
                let rhs = Seal::conv_page_header(rhs);
                let value = lhs ^ rhs;
                let value = PageHeader::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: PageData,
            ) -> Self::Output {
                return <PageData as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: PageId,
            ) -> Self::Output {
                return <PageId as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: PageState,
            ) -> Self::Output {
                return <PageState as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = PageHeader;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: PageData,
            ) {
                *self = <PageData as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: PageId,
            ) {
                *self = <PageId as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: PageState,
            ) {
                *self = <PageState as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        const impl core::ops::Shl<usize> for PageHeader {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::ShlAssign<usize> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        const impl core::ops::Shr<usize> for PageHeader {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::ShrAssign<usize> for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
            }
        }
        const impl core::ops::Not for PageHeader {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for PageHeader {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        const impl PartialEq<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PageData,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <PageData as Seal>::conv_page_header(*rhs);
                return lhs == rhs;
            }
        }
        const impl PartialEq<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PageId,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <PageId as Seal>::conv_page_header(*rhs);
                return lhs == rhs;
            }
        }
        const impl PartialEq<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PageState,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <PageState as Seal>::conv_page_header(*rhs);
                return lhs == rhs;
            }
        }
        const impl PartialEq<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_page_header(*rhs);
                return lhs == rhs;
            }
        }
        const impl PartialOrd<PageData> for PageHeader
        where
            PageData: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PageData,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <PageData as Seal>::conv_page_header(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    < <PageData as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    <= <PageData as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    > <PageData as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &PageData,
            ) -> bool {
                return Self::raw(*self)
                    >= <PageData as Seal>::conv_page_header(*rhs);
            }
        }
        const impl PartialOrd<PageId> for PageHeader
        where
            PageId: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PageId,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <PageId as Seal>::conv_page_header(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    < <PageId as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    <= <PageId as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    > <PageId as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &PageId,
            ) -> bool {
                return Self::raw(*self)
                    >= <PageId as Seal>::conv_page_header(*rhs);
            }
        }
        const impl PartialOrd<PageState> for PageHeader
        where
            PageState: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PageState,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <PageState as Seal>::conv_page_header(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    < <PageState as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    <= <PageState as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    > <PageState as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &PageState,
            ) -> bool {
                return Self::raw(*self)
                    >= <PageState as Seal>::conv_page_header(*rhs);
            }
        }
        const impl PartialOrd<u32> for PageHeader
        where
            u32: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_page_header(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as Seal>::conv_page_header(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as Seal>::conv_page_header(*rhs);
            }
        }
        const impl PartialOrd for PageHeader {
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
        const impl PartialEq<PageHeader> for u32 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PageHeader,
            ) -> bool {
                return *self == PageHeader::raw(*rhs);
            }
        }
        const impl PartialOrd<PageHeader> for u32 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PageHeader,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = PageHeader::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &PageHeader,
            ) -> bool {
                return *self < PageHeader::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &PageHeader,
            ) -> bool {
                return *self <= PageHeader::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &PageHeader,
            ) -> bool {
                return *self > PageHeader::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &PageHeader,
            ) -> bool {
                return *self >= PageHeader::raw(*rhs);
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
    return bits << 8;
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
