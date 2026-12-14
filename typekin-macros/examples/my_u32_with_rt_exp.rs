#[doc(hidden)]
mod __my_u32_with_rt {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub struct MyU32WithRt(u32);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        if !(size_of::<MyU32WithRt>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyU32WithRt>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl typekin::rt::Seal<MyU32WithRt, __Token> for MyU32WithRt {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl typekin::rt::Seal<MyU32WithRt, __Token> for MyFriend {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return MyFriend::my_conv(self);
            }
        }
        impl typekin::rt::TryMake<MyU32WithRt, __Token> for MyFriend {}
        impl typekin::rt::Make<MyU32WithRt, __Token> for MyFriend {}
        impl typekin::rt::TryMake<MyU32WithRt, __Token> for MyU32WithRt {}
        impl typekin::rt::Make<MyU32WithRt, __Token> for MyU32WithRt {}
        impl typekin::rt::Seal<MyU32WithRt, __Token> for u16 {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        impl typekin::rt::TryMake<MyU32WithRt, __Token> for u16 {}
        impl typekin::rt::Make<MyU32WithRt, __Token> for u16 {}
        impl typekin::rt::Seal<MyU32WithRt, __Token> for u32 {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        impl typekin::rt::Bit<MyU32WithRt, __Token> for u32 {}
        impl typekin::rt::TryMake<MyU32WithRt, __Token> for u32 {}
        impl typekin::rt::Make<MyU32WithRt, __Token> for u32 {}
        impl typekin::rt::Math<MyU32WithRt, __Token> for u32 {}
        impl typekin::rt::Rel<MyU32WithRt, __Token> for u32 {}
        impl typekin::rt::Seal<MyU32WithRt, __Token> for u8 {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        impl typekin::rt::TryMake<MyU32WithRt, __Token> for u8 {}
        impl typekin::rt::Make<MyU32WithRt, __Token> for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::Seal<MyU32WithRt, __Token> for usize {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::TryMake<MyU32WithRt, __Token> for usize {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::Make<MyU32WithRt, __Token> for usize {}
        trait __MathRhs<__W> {}
        impl __MathRhs<MyU32WithRt> for MyU32WithRt {}
        impl typekin::rt::MathSlots<MyU32WithRt, __Token> for MyU32WithRt {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        impl __MathRhs<MyU32WithRt> for u32 {}
        impl<__T> typekin::rt::MathSlots<__T, __Token> for MyU32WithRt
        where
            __T: typekin::rt::Math<MyU32WithRt, __Token>,
        {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        trait __BitRhs<__W> {}
        impl __BitRhs<MyU32WithRt> for MyU32WithRt {}
        impl typekin::rt::BitSlots<MyU32WithRt, __Token> for MyU32WithRt {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl __BitRhs<MyU32WithRt> for u32 {}
        impl<__T> typekin::rt::BitSlots<__T, __Token> for MyU32WithRt
        where
            __T: typekin::rt::Bit<MyU32WithRt, __Token>,
        {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl MyU32WithRt {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> MyU32WithRt
            where
                __T: typekin::rt::Make<MyU32WithRt, __Token>,
            {
                return <__T as typekin::rt::Make<MyU32WithRt, __Token>>::make(
                    __it,
                );
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<MyU32WithRt, u32>
            where
                __T: typekin::rt::TryMake<MyU32WithRt, __Token>,
            {
                return<__T as typekin::rt::TryMake<MyU32WithRt, __Token> > ::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u32) -> MyU32WithRt {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0;
            }
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(u32::MIN);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(u32::MAX);
            #[inline(always)]
            pub const fn try_make(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: u32) -> Self {
                return Self(__it);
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
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(__value: u32) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl MyU32WithRt {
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
        impl AsRef<u32> for MyU32WithRt {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU32WithRt {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(__source) {
                    Some(__it @ _) => Ok(__it),
                    None => Err(()),
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<MyU32WithRt> for usize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as usize;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl typekin::rt::IntoUsize for MyU32WithRt {}
        #[cfg(target_pointer_width = "64")]
        impl From<MyU32WithRt> for isize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as isize;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl typekin::rt::IntoIsize for MyU32WithRt {}
        impl From<MyU32WithRt> for u32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as u32;
            }
        }
        impl typekin::rt::IntoU32 for MyU32WithRt {}
        impl From<MyU32WithRt> for u64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as u64;
            }
        }
        impl typekin::rt::IntoU64 for MyU32WithRt {}
        impl From<MyU32WithRt> for u128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as u128;
            }
        }
        impl typekin::rt::IntoU128 for MyU32WithRt {}
        impl From<MyU32WithRt> for i64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as i64;
            }
        }
        impl typekin::rt::IntoI64 for MyU32WithRt {}
        impl From<MyU32WithRt> for i128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as i128;
            }
        }
        impl typekin::rt::IntoI128 for MyU32WithRt {}
        impl From<MyU32WithRt> for f64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(__value: MyU32WithRt) -> Self {
                let __it = <MyU32WithRt>::raw(__value);
                return __it as f64;
            }
        }
        impl typekin::rt::IntoF64 for MyU32WithRt {}
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<MyU32WithRt> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return<MyU32WithRt as typekin::rt::TryIntoPrim> ::try_into_usize(__value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<MyU32WithRt> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return<MyU32WithRt as typekin::rt::TryIntoPrim> ::try_into_isize(__value);
            }
        }
        impl TryFrom<MyU32WithRt> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return <MyU32WithRt as typekin::rt::TryIntoPrim>::try_into_u8(
                    __value,
                );
            }
        }
        impl TryFrom<MyU32WithRt> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return <MyU32WithRt as typekin::rt::TryIntoPrim>::try_into_u16(
                    __value,
                );
            }
        }
        impl TryFrom<MyU32WithRt> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return <MyU32WithRt as typekin::rt::TryIntoPrim>::try_into_i8(
                    __value,
                );
            }
        }
        impl TryFrom<MyU32WithRt> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return <MyU32WithRt as typekin::rt::TryIntoPrim>::try_into_i16(
                    __value,
                );
            }
        }
        impl TryFrom<MyU32WithRt> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return <MyU32WithRt as typekin::rt::TryIntoPrim>::try_into_i32(
                    __value,
                );
            }
        }
        impl TryFrom<MyU32WithRt> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyU32WithRt) -> Result<Self, Self::Error> {
                return <MyU32WithRt as typekin::rt::TryIntoPrim>::try_into_f32(
                    __value,
                );
            }
        }
        impl core::fmt::Debug for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("MyU32WithRt").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU32WithRt {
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
        impl Eq for MyU32WithRt {}
        impl Ord for MyU32WithRt {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Add<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::AddRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::AddRhs<__T, __Token>>::add(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::AddAssign<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::AddRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::AddRhs<__T, __Token>>::add(
                    *self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Sub<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::SubRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::SubRhs<__T, __Token>>::sub(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::SubAssign<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::SubRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::SubRhs<__T, __Token>>::sub(
                    *self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Mul<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::MulRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::MulRhs<__T, __Token>>::mul(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::MulAssign<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::MulRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::MulRhs<__T, __Token>>::mul(
                    *self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Div<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::DivRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::DivRhs<__T, __Token>>::div(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::DivAssign<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::DivRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::DivRhs<__T, __Token>>::div(
                    *self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Rem<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::RemRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::RemRhs<__T, __Token>>::rem(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::RemAssign<__T> for MyU32WithRt
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::RemRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::RemRhs<__T, __Token>>::rem(
                    *self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitAnd<__T> for MyU32WithRt
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitAndRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitAndRhs<__T, __Token>>::bitand(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitAndAssign<__T> for MyU32WithRt
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitAndRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitAndRhs<__T, __Token>>::bitand(
                    *self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitOr<__T> for MyU32WithRt
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitOrRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitOrRhs<__T, __Token>>::bitor(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitOrAssign<__T> for MyU32WithRt
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitOrRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitOrRhs<__T, __Token>>::bitor(
                    *self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitXor<__T> for MyU32WithRt
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitXorRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitXorRhs<__T, __Token>>::bitxor(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitXorAssign<__T> for MyU32WithRt
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitXorRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitXorRhs<__T, __Token>>::bitxor(
                    *self,
                    __rhs,
                );
            }
        }
        impl core::ops::Shl<u32> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shl(self, __rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self =
                    <Self as typekin::rt::Shift<__Token>>::shl(*self, __rhs);
            }
        }
        impl core::ops::Shr<u32> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shr(self, __rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self =
                    <Self as typekin::rt::Shift<__Token>>::shr(*self, __rhs);
            }
        }
        impl core::ops::Not for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return <Self as typekin::rt::Unary<__Token>>::not(self);
            }
        }
        impl core::fmt::Binary for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u32> for MyU32WithRt
        where
            u32: typekin::rt::Seal<MyU32WithRt, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u32,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs =  < u32 as typekin::rt::Seal<MyU32WithRt, __Token> > ::conversion(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u32> for MyU32WithRt
        where
            u32: typekin::rt::Seal<MyU32WithRt, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs =  < u32 as typekin::rt::Seal<MyU32WithRt, __Token> > ::conversion(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)< < u32 as typekin::rt::Seal<MyU32WithRt, __Token> > ::conversion(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)<= < u32 as typekin::rt::Seal<MyU32WithRt, __Token> > ::conversion(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)> < u32 as typekin::rt::Seal<MyU32WithRt, __Token> > ::conversion(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)>= < u32 as typekin::rt::Seal<MyU32WithRt, __Token> > ::conversion(*__rhs);
            }
        }
        impl PartialOrd for MyU32WithRt {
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
        impl typekin::rt::Typekin for MyU32WithRt {
            type Raw = u32;
            type Error = u32;
            const FAILURE_VALUE: &'static str = "MyU32WithRt: value rejected";
            const FAILURE_RESULT: &'static str =
                "MyU32WithRt: operation result rejected";
            const FAILURE_MAP: &'static str =
                "MyU32WithRt: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "MyU32WithRt: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyU32WithRt: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyU32WithRt: text not a u32";
            #[inline(always)]
            fn try_construct(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl typekin::rt::Construct for MyU32WithRt {
            #[inline(always)]
            fn construct(__it: u32) -> Self {
                return Self::_or_panic(__it);
            }
        }
        impl typekin::rt::TryMap for MyU32WithRt {}
        impl typekin::rt::Map for MyU32WithRt {}
        impl typekin::rt::CoreBits for MyU32WithRt {}
        impl typekin::rt::UnsignedCoreBits for MyU32WithRt {}
        impl typekin::rt::CoreBytes for MyU32WithRt {}
        impl typekin::rt::CoreMath for MyU32WithRt {}
        impl typekin::rt::UnsignedCoreMath for MyU32WithRt {}
        impl typekin::rt::UnsignedCoreMathNonConst for MyU32WithRt {}
        impl typekin::rt::TryIntoPrim for MyU32WithRt {}
        impl typekin::rt::Aspects for MyU32WithRt {
            type Arith = typekin::rt::Primitive;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::Unary<__Token> for MyU32WithRt {}
        impl typekin::rt::Shift<__Token> for MyU32WithRt {}
        impl typekin::rt::CheckedAdd<__Token> for MyU32WithRt {}
        impl typekin::rt::CheckedSub<__Token> for MyU32WithRt {}
        impl typekin::rt::CheckedMul<__Token> for MyU32WithRt {}
        impl typekin::rt::CheckedDiv<__Token> for MyU32WithRt {}
        impl typekin::rt::CheckedRem<__Token> for MyU32WithRt {}
        impl typekin::rt::CheckedShl<__Token> for MyU32WithRt {}
        impl typekin::rt::CheckedShr<__Token> for MyU32WithRt {}
    };
}
#[allow(unused_imports)]
pub use __my_u32_with_rt::MyU32WithRt;

#[derive(Copy, Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

// Bit-part reads remain inherent and stable-const, even without the prelude.
const HIGH_BYTE: u8 = MyU32WithRt::make(0x1234_5678).byte3();

fn main() {
    assert_eq!(HIGH_BYTE, 0x12);
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32WithRt::of(lhs);
    let rhs = MyU32WithRt::of(rhs);

    let range = (1..4)
        .map(MyU32WithRt::make)
        .map(MyU32WithRt::raw)
        .collect::<Vec<_>>();
    assert_eq!(
        range,
        [
            1,
            2,
            3
        ]
    );

    println!("{:?}", lhs + rhs);
}
