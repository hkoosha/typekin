// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#![feature(const_cmp)]
#![feature(const_trait_impl)]
#![feature(const_ops)]
#![feature(const_convert)]
#![feature(const_clone)]
#![feature(const_destruct)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]
#![feature(step_trait)]

#[doc(hidden)]
mod __my_u32 {
    #[repr(transparent)]
    #[derive(::core::marker::Copy)]
    #[derive_const(::core::clone::Clone)]
    #[derive_const(::core::cmp::PartialEq)]
    #[derive_const(::core::cmp::Eq)]
    #[derive_const(::core::cmp::PartialOrd)]
    #[derive_const(::core::cmp::Ord)]
    pub struct MyU32(u32);

    #[doc(hidden)]
    pub struct MyU32Items;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<MyU32, u32>();
        pub struct Token;

        const impl typekin::facet::Seal<MyU32, Token> for super::MyFriend {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return super::MyFriend::my_conv(self);
            }
        }
        const impl typekin::facet::TryMake<MyU32, Token> for super::MyFriend {
            type Rejection = u32;
            #[inline(always)]
            fn try_make(self) -> Result<MyU32, u32> {
                return <MyU32 as typekin::facet::Typekin>::try_construct(
                    <Self as typekin::facet::Seal<MyU32, Token>>::conversion(
                        self,
                    ),
                );
            }
        }
        const impl typekin::facet::Make<MyU32, Token> for super::MyFriend {}
        impl typekin::facet::Grant<(Token, Self)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for MyU32 {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        impl typekin::facet::Grant<(Token, u8)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::facet::Grant<(Token, usize)> for MyU32 {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        const trait MathRhs<W: typekin::facet::Aspects>:
            [const] typekin::facet::ApplyAdd<W, Token>
            + [const] typekin::facet::ApplySub<W, Token>
            + [const] typekin::facet::ApplyMul<W, Token>
            + [const] typekin::facet::ApplyDiv<W, Token>
            + [const] typekin::facet::ApplyRem<W, Token>
        {
        }
        const impl MathRhs<MyU32> for MyU32 {}
        const impl typekin::facet::MathSlots<MyU32, Token> for MyU32 {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        const impl MathRhs<MyU32> for u32 {}
        const impl<T> typekin::facet::MathSlots<T, Token> for MyU32
        where
            T: typekin::facet::Math<MyU32, Token>
                + [const] typekin::facet::Seal<MyU32, Token>
                + [const] core::marker::Destruct,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        const trait BitRhs<W: typekin::facet::Aspects>:
            [const] typekin::facet::ApplyBitAnd<W, Token>
            + [const] typekin::facet::ApplyBitOr<W, Token>
            + [const] typekin::facet::ApplyBitXor<W, Token>
        {
        }
        const impl BitRhs<MyU32> for MyU32 {}
        const impl typekin::facet::BitSlots<MyU32, Token> for MyU32 {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        const impl BitRhs<MyU32> for u32 {}
        const impl<T> typekin::facet::BitSlots<T, Token> for MyU32
        where
            T: typekin::facet::Bit<MyU32, Token>
                + [const] typekin::facet::Seal<MyU32, Token>
                + [const] core::marker::Destruct,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl MyU32 {
            #[must_use]
            #[inline(always)]
            pub const fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (MyU32Items::result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            pub const fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (MyU32Items::result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            pub const fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    MyU32Items::result_or_panic(low),
                    MyU32Items::result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn carrying_mul_add(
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
                    MyU32Items::result_or_panic(low),
                    MyU32Items::result_or_panic(high),
                );
            }
        }
        impl MyU32 {
            #[must_use]
            #[inline(always)]
            pub const fn of<T>(it: T) -> MyU32
            where
                T: [const] typekin::facet::Make<MyU32, Token>
                    + [const] core::marker::Destruct,
            {
                return <T as typekin::facet::Make<MyU32, Token>>::make(it);
            }
            #[inline(always)]
            pub const fn try_of<T>(it: T) -> Result<MyU32, u32>
            where
                T: [const] typekin::facet::TryMake<
                        MyU32,
                        Token,
                        Rejection = u32,
                    > + [const] core::marker::Destruct,
            {
                return <T as typekin::facet::TryMake<MyU32, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> MyU32 {
                return MyU32Items::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0;
            }
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(MyU32Items::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u32) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("MyU32: value rejected")
                    }
                };
            }
        }
        impl MyU32Items {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u32) -> MyU32 {
                return MyU32(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: u32) -> MyU32 {
                return MyU32(value);
            }
        }
        impl MyU32 {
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
        impl typekin::proof::IntKin for MyU32 {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_extremes(Self(u32::MIN), Self(u32::MAX))
                    .with_domain_dsl("_");
        }
        impl AsRef<u32> for MyU32 {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU32 {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        const impl From<MyU32> for usize {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        const impl From<MyU32> for isize {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        const impl From<MyU32> for u32 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        const impl From<MyU32> for u64 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        const impl From<MyU32> for u128 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        const impl From<MyU32> for i64 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        const impl From<MyU32> for i128 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        const impl From<MyU32> for f64 {
            #[inline(always)]
            fn from(value: MyU32) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        const impl TryFrom<MyU32> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl TryFrom<MyU32> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        const impl TryFrom<MyU32> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        const impl TryFrom<MyU32> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        const impl TryFrom<MyU32> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        const impl TryFrom<MyU32> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        const impl TryFrom<MyU32> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        const impl TryFrom<MyU32> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyU32) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        const impl core::iter::Step for MyU32 {
            #[inline(always)]
            fn steps_between(
                start: &Self,
                end: &Self,
            ) -> (usize, Option<usize>) {
                return <u32 as core::iter::Step>::steps_between(
                    &start.0,
                    &end.0,
                );
            }
            #[inline(always)]
            fn forward_checked(
                start: Self,
                count: usize,
            ) -> Option<Self> {
                return match <u32 as core::iter::Step>::forward_checked(
                    start.0,
                    count,
                ) {
                    Some(value) => Some(MyU32Items::or_panic(value)),
                    None => None,
                };
            }
            #[inline(always)]
            fn forward_overflowing(
                start: Self,
                count: usize,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    <u32 as core::iter::Step>::forward_overflowing(
                        start.0,
                        count,
                    );
                return (MyU32Items::or_panic(value), overflowed);
            }
            #[inline(always)]
            #[track_caller]
            fn forward(
                start: Self,
                count: usize,
            ) -> Self {
                let value = <u32 as core::iter::Step>::forward(start.0, count);
                return MyU32Items::or_panic(value);
            }
            #[inline(always)]
            fn backward_checked(
                start: Self,
                count: usize,
            ) -> Option<Self> {
                return match <u32 as core::iter::Step>::backward_checked(
                    start.0,
                    count,
                ) {
                    Some(value) => Some(MyU32Items::or_panic(value)),
                    None => None,
                };
            }
            #[inline(always)]
            fn backward_overflowing(
                start: Self,
                count: usize,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    <u32 as core::iter::Step>::backward_overflowing(
                        start.0,
                        count,
                    );
                return (MyU32Items::or_panic(value), overflowed);
            }
            #[inline(always)]
            #[track_caller]
            fn backward(
                start: Self,
                count: usize,
            ) -> Self {
                let value = <u32 as core::iter::Step>::backward(start.0, count);
                return MyU32Items::or_panic(value);
            }
        }
        impl core::fmt::Debug for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyU32").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU32 {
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
        const impl<T: [const] MathRhs<Self>> core::ops::Add<T> for MyU32 {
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
        const impl<T: [const] MathRhs<Self>> core::ops::AddAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        const impl<T: [const] MathRhs<Self>> core::ops::Sub<T> for MyU32 {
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
        const impl<T: [const] MathRhs<Self>> core::ops::SubAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        const impl<T: [const] MathRhs<Self>> core::ops::Mul<T> for MyU32 {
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
        const impl<T: [const] MathRhs<Self>> core::ops::MulAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        const impl<T: [const] MathRhs<Self>> core::ops::Div<T> for MyU32 {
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
        const impl<T: [const] MathRhs<Self>> core::ops::DivAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        const impl<T: [const] MathRhs<Self>> core::ops::Rem<T> for MyU32 {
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
        const impl<T: [const] MathRhs<Self>> core::ops::RemAssign<T> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        const impl<T: [const] BitRhs<Self>> core::ops::BitAnd<T> for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        const impl<T: [const] BitRhs<Self>> core::ops::BitAndAssign<T> for MyU32 {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        const impl<T: [const] BitRhs<Self>> core::ops::BitOr<T> for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        const impl<T: [const] BitRhs<Self>> core::ops::BitOrAssign<T> for MyU32 {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        const impl<T: [const] BitRhs<Self>> core::ops::BitXor<T> for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        const impl<T: [const] BitRhs<Self>> core::ops::BitXorAssign<T> for MyU32 {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        const impl core::ops::Shl<u32> for MyU32 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        const impl core::ops::ShlAssign<u32> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        const impl core::ops::Shr<u32> for MyU32 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        const impl core::ops::ShrAssign<u32> for MyU32 {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        const impl core::ops::Not for MyU32 {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerExp for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for MyU32 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        const impl PartialEq<u32> for MyU32
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::facet::Seal<MyU32, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        const impl PartialOrd<u32> for MyU32
        where
            u32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        const impl typekin::facet::Typekin for MyU32 {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str = "MyU32: value rejected";
            const FAILURE_RESULT: &'static str =
                "MyU32: operation result rejected";
            const FAILURE_MAP: &'static str = "MyU32: map result rejected";
            const FAILURE_OVERFLOW: &'static str = "MyU32: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyU32: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyU32: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(MyU32Items::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        const impl typekin::facet::Construct for MyU32 {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return MyU32Items::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for MyU32 {
            type Operations = typekin::facet::DefaultUnsignedCore;
        }
        const impl typekin::facet::Aspects for MyU32 {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for MyU32 {
            type Operations = typekin::facet::DefaultIntegerOps;
        }
    };
}
#[allow(unused_imports)]
pub use __my_u32::MyU32;

#[derive(Copy)]
#[derive_const(Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

fn main() {
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32::of(lhs);
    let rhs = MyU32::of(rhs);

    let range = (MyU32::make(1)..MyU32::make(4))
        .map(MyU32::raw)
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
