// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#[doc(hidden)]
mod my_u16 {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct MyU16(u16);

    #[allow(dead_code)]
    trait MarkerTreeRoot {}
    #[allow(dead_code)]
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
    #[allow(dead_code)]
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
    #[allow(dead_code)]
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
    #[doc(hidden)]
    pub struct MyU16Items;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::rt::assert_layout::<MyU16, u16>();
        pub struct Token;

        impl typekin::rt::Grant<(Token, Self)> for MyU16 {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        impl typekin::rt::Grant<(Token, u16)> for MyU16 {
            type Rights = typekin::rt::Rights<true, true, true, true, true>;
        }
        impl typekin::rt::Grant<(Token, u8)> for MyU16 {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        #[cfg(target_pointer_width = "16")]
        impl typekin::rt::Grant<(Token, usize)> for MyU16 {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::rt::Aspects>:
            typekin::rt::ApplyAdd<W, Token>
            + typekin::rt::ApplySub<W, Token>
            + typekin::rt::ApplyMul<W, Token>
            + typekin::rt::ApplyDiv<W, Token>
            + typekin::rt::ApplyRem<W, Token>
        {
        }
        impl MathRhs<MyU16> for MyU16 {}
        impl typekin::rt::MathSlots<MyU16, Token> for MyU16 {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        impl MathRhs<MyU16> for u16 {}
        impl<T> typekin::rt::MathSlots<T, Token> for MyU16
        where
            T: typekin::rt::Math<MyU16, Token>,
        {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        trait BitRhs<W: typekin::rt::Aspects>:
            typekin::rt::ApplyBitAnd<W, Token>
            + typekin::rt::ApplyBitOr<W, Token>
            + typekin::rt::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<MyU16> for MyU16 {}
        impl typekin::rt::BitSlots<MyU16, Token> for MyU16 {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl BitRhs<MyU16> for u16 {}
        impl<T> typekin::rt::BitSlots<T, Token> for MyU16
        where
            T: typekin::rt::Bit<MyU16, Token>,
        {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl MyU16 {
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
        }
        impl MyU16 {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> MyU16
            where
                T: typekin::rt::Make<MyU16, Token>,
            {
                return <T as typekin::rt::Make<MyU16, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<MyU16, u16>
            where
                T: typekin::rt::TryMake<MyU16, Token>,
            {
                return <T as typekin::rt::TryMake<MyU16, Token>>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u16) -> MyU16 {
                return MyU16Items::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u16;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return Ok(MyU16Items::or_panic(it));
            }
        }
        impl MyU16Items {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u16) -> MyU16 {
                return MyU16(it);
            }
        }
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
        impl typekin::proof::IntKin for MyU16 {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, u16::BITS)
                    .with_extremes(Self(u16::MIN), Self(u16::MAX), "")
                    .with_declaration(11851996428579631086u64);
                unsafe { domain.vouched() }
            };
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::rt::parse::<Self>(source).ok_or(());
            }
        }
        impl From<MyU16> for usize {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<MyU16> for isize {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for u16 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for u32 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for u64 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for u128 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for i32 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for i64 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for i128 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for f32 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU16> for f64 {
            #[inline(always)]
            fn from(value: MyU16) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<MyU16> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<MyU16> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<MyU16> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<MyU16> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU16) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i16(value);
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for MyU16 {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for MyU16 {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for MyU16 {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for MyU16 {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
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
                return typekin::rt::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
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
                return typekin::rt::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for MyU16 {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for MyU16 {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::rt::Unary::<Token>::not(self);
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
            u16: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u16 as typekin::rt::Seal<MyU16, Token>>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for MyU16
        where
            u16: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                return <Self as typekin::rt::Compare<Token>>::compare_friend(
                    self,
                    rhs,
                );
            }
        }
        impl typekin::rt::Typekin for MyU16 {
            type Raw = u16;
            type Error = u16;
            type Conversions = typekin::rt::conversions::U16;
            const FAILURE_VALUE: &'static str = "MyU16: value rejected";
            const FAILURE_RESULT: &'static str =
                "MyU16: operation result rejected";
            const FAILURE_MAP: &'static str = "MyU16: map result rejected";
            const FAILURE_OVERFLOW: &'static str = "MyU16: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyU16: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyU16: text not a u16";
            #[inline(always)]
            fn try_construct(it: u16) -> Result<Self, u16> {
                return Ok(MyU16Items::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return self.0;
            }
        }
        impl typekin::rt::Construct for MyU16 {
            #[inline(always)]
            fn construct(it: u16) -> Self {
                return MyU16Items::or_panic(it);
            }
        }
        impl typekin::rt::TypekinCore for MyU16 {
            type Operations = typekin::rt::DefaultUnsignedCore;
        }
        impl typekin::rt::Aspects for MyU16 {
            type Arith = typekin::rt::Primitive;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::TypekinMath<Token> for MyU16 {
            type Operations = typekin::rt::DefaultIntegerOps;
        }
    };
}
#[allow(unused_imports)]
pub use my_u16::Byte;
#[allow(unused_imports)]
pub use my_u16::MyU16;
#[allow(unused_imports)]
pub use my_u16::Unit;
#[allow(unused_imports)]
pub use my_u16::Word;

fn main() {
    let lhs = 0b1101u16;
    let rhs = 0b0110u16;

    let lhs = MyU16::of(lhs);

    println!("{:?}", lhs + rhs);
    println!("{:?}", lhs | rhs);
    println!("{:?}", lhs.byte0());
}
