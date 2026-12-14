#[doc(hidden)]
mod my_u32_with_rt {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub struct MyU32WithRt(u32);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        typekin::rt::assert_layout::<MyU32WithRt, u32>();
        pub struct Token;

        impl typekin::rt::Seal<MyU32WithRt, Token> for MyFriend {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return MyFriend::my_conv(self);
            }
        }
        impl typekin::rt::TryMake<MyU32WithRt, Token> for MyFriend {}
        impl typekin::rt::Make<MyU32WithRt, Token> for MyFriend {}
        impl typekin::rt::Grant<(Token, Self)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        impl typekin::rt::Grant<(Token, u16)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        impl typekin::rt::Grant<(Token, u32)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, true, true, true>;
        }
        impl typekin::rt::Grant<(Token, u8)> for MyU32WithRt {
            type Rights = typekin::rt::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::Grant<(Token, usize)> for MyU32WithRt {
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
        impl MathRhs<MyU32WithRt> for MyU32WithRt {}
        impl typekin::rt::MathSlots<MyU32WithRt, Token> for MyU32WithRt {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        impl MathRhs<MyU32WithRt> for u32 {}
        impl<T> typekin::rt::MathSlots<T, Token> for MyU32WithRt
        where
            T: typekin::rt::Math<MyU32WithRt, Token>,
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
        impl BitRhs<MyU32WithRt> for MyU32WithRt {}
        impl typekin::rt::BitSlots<MyU32WithRt, Token> for MyU32WithRt {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl BitRhs<MyU32WithRt> for u32 {}
        impl<T> typekin::rt::BitSlots<T, Token> for MyU32WithRt
        where
            T: typekin::rt::Bit<MyU32WithRt, Token>,
        {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl MyU32WithRt {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> MyU32WithRt
            where
                T: typekin::rt::Make<MyU32WithRt, Token>,
            {
                return <T as typekin::rt::Make<MyU32WithRt, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<MyU32WithRt, u32>
            where
                T: typekin::rt::TryMake<MyU32WithRt, Token>,
            {
                return<T as typekin::rt::TryMake<MyU32WithRt, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> MyU32WithRt {
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0;
            }
            pub const MIN: Self = Self(u32::MIN);
            pub const MAX: Self = Self(u32::MAX);
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return Self(it);
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4294967295u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some(Self(value));
            }
        }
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::rt::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<MyU32WithRt> for usize {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<MyU32WithRt> for isize {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for u32 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for u64 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for u128 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for i64 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for i128 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyU32WithRt> for f64 {
            #[inline(always)]
            fn from(value: MyU32WithRt) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<MyU32WithRt> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<MyU32WithRt> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<MyU32WithRt> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<MyU32WithRt> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<MyU32WithRt> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<MyU32WithRt> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<MyU32WithRt> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<MyU32WithRt> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32WithRt) -> Result<Self, Self::Error> {
                return typekin::rt::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyU32WithRt").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU32WithRt {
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
        impl Eq for MyU32WithRt {}
        impl Ord for MyU32WithRt {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for MyU32WithRt {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for MyU32WithRt {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for MyU32WithRt {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for MyU32WithRt {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for MyU32WithRt {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for MyU32WithRt {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for MyU32WithRt {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for MyU32WithRt {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for MyU32WithRt {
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
        impl core::ops::ShlAssign<u32> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for MyU32WithRt {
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
        impl core::ops::ShrAssign<u32> for MyU32WithRt {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for MyU32WithRt {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::rt::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU32WithRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for MyU32WithRt
        where
            u32: typekin::rt::Seal<MyU32WithRt, Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::rt::Seal<MyU32WithRt, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for MyU32WithRt
        where
            u32: typekin::rt::Seal<MyU32WithRt, Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::rt::Seal<MyU32WithRt, Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)< < u32 as typekin::rt::Seal<MyU32WithRt, Token> > ::conversion(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)<= < u32 as typekin::rt::Seal<MyU32WithRt, Token> > ::conversion(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)> < u32 as typekin::rt::Seal<MyU32WithRt, Token> > ::conversion(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)>= < u32 as typekin::rt::Seal<MyU32WithRt, Token> > ::conversion(*rhs);
            }
        }
        impl PartialOrd for MyU32WithRt {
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
        impl typekin::rt::Typekin for MyU32WithRt {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::rt::conversions::U32;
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
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl typekin::rt::Construct for MyU32WithRt {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return Self::_or_panic(it);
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
        impl typekin::rt::Unary<Token> for MyU32WithRt {}
        impl typekin::rt::Shift<Token> for MyU32WithRt {}
        impl typekin::rt::CheckedAdd<Token> for MyU32WithRt {}
        impl typekin::rt::CheckedSub<Token> for MyU32WithRt {}
        impl typekin::rt::CheckedMul<Token> for MyU32WithRt {}
        impl typekin::rt::CheckedDiv<Token> for MyU32WithRt {}
        impl typekin::rt::CheckedRem<Token> for MyU32WithRt {}
        impl typekin::rt::CheckedShl<Token> for MyU32WithRt {}
        impl typekin::rt::CheckedShr<Token> for MyU32WithRt {}
    };
}
#[allow(unused_imports)]
pub use my_u32_with_rt::MyU32WithRt;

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
    // Automatic widening, self and a custom conversion share one protocol.
    assert_eq!(MyU32WithRt::of(13_u8), lhs);
    assert_eq!(MyU32WithRt::of(lhs), lhs);
    assert_eq!(MyU32WithRt::of(MyFriend(3)), rhs);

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
