// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#[doc(hidden)]
mod meters {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[cfg_attr(
        not(any(target_arch = "aarch64", target_arch = "arm")),
        derive(::core::cmp::PartialOrd)
    )]
    pub struct Meters(f64);

    #[doc(hidden)]
    pub struct MetersItems;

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
        typekin::facet::assert_layout::<Meters, f64>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, f32)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, f64)> for Meters {
            type Rights = typekin::facet::Rights<true, true, true, false, true>;
        }
        impl typekin::facet::Grant<(Token, i16)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i32)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i8)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::facet::Grant<(Token, isize)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::facet::Grant<(Token, usize)> for Meters {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<Meters> for Meters {}
        impl typekin::facet::MathSlots<Meters, Token> for Meters {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Meters> for f64 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Meters
        where
            T: typekin::facet::Math<Meters, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl Meters {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> Meters
            where
                T: typekin::facet::Make<Meters, Token>,
            {
                return <T as typekin::facet::Make<Meters, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Meters, f64>
            where
                T: typekin::facet::TryMake<Meters, Token>,
            {
                return <T as typekin::facet::TryMake<Meters, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: f64) -> Meters {
                return MetersItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f64 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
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
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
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
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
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
            #[inline(always)]
            pub const fn try_make(it: f64) -> Result<Self, f64> {
                return Ok(MetersItems::or_panic(it));
            }
        }
        impl MetersItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: f64) -> Meters {
                return Meters(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn result_or_panic(value: f64) -> Meters {
                return Meters(value);
            }
        }
        impl typekin::proof::FloatKin for Meters {
            const DOMAIN: typekin::proof::FloatDomain<Self> = {
                let domain = typekin::proof::FloatDomain::new(
                    typekin::proof::FloatKind::F64,
                )
                .with_extremes(Self(-f64::INFINITY), Self(f64::INFINITY), "")
                .with_declaration(13240656231621316972u64);
                unsafe { domain.vouched() }
            };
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        impl From<Meters> for f64 {
            #[inline(always)]
            fn from(value: Meters) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Meters> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        impl TryFrom<Meters> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Meters> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Meters> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Meters> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<Meters> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl TryFrom<Meters> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl TryFrom<Meters> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Meters> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<Meters> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<Meters> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i64(value);
            }
        }
        impl TryFrom<Meters> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i128(value);
            }
        }
        impl TryFrom<Meters> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Meters) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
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
        impl<T: MathRhs<Self>> core::ops::Add<T> for Meters {
            type Output = Self;
            #[inline(always)]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Meters {
            #[inline(always)]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Meters {
            type Output = Self;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Meters {
            #[inline(always)]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Meters {
            type Output = Self;
            #[inline(always)]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Meters {
            #[inline(always)]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Meters {
            type Output = Self;
            #[inline(always)]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Meters {
            #[inline(always)]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Meters {
            type Output = Self;
            #[inline(always)]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Meters {
            #[inline(always)]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl core::ops::Neg for Meters {
            type Output = Self;
            #[inline(always)]
            fn neg(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::neg(self);
            }
        }
        impl PartialEq<f64> for Meters
        where
            f64: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::facet::Seal<Meters, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
        impl PartialOrd<f64> for Meters
        where
            f64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::facet::Seal<Meters, Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    < <f64 as typekin::facet::Seal<Meters, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)<= < f64 as typekin::facet::Seal<Meters, Token> > ::conversion(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    > <f64 as typekin::facet::Seal<Meters, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)>= < f64 as typekin::facet::Seal<Meters, Token> > ::conversion(*rhs);
            }
        }
        #[cfg(not(any(target_arch = "aarch64", target_arch = "arm")))]
        impl PartialOrd<f64> for Meters
        where
            f64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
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
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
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
                return MetersItems::result_or_panic(raw);
            }
        }
        impl<'item> core::iter::Sum<&'item Meters> for Meters {
            #[inline(always)]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'item Self>,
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
                return MetersItems::result_or_panic(raw);
            }
        }
        impl core::iter::Product for Meters {
            #[inline(always)]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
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
                return MetersItems::result_or_panic(raw);
            }
        }
        impl<'item> core::iter::Product<&'item Meters> for Meters {
            #[inline(always)]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'item Self>,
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
                return MetersItems::result_or_panic(raw);
            }
        }
        impl typekin::facet::Typekin for Meters {
            type Raw = f64;
            type Error = f64;
            type Conversions = typekin::facet::conversions::F64;
            const FAILURE_VALUE: &'static str = "Meters: value rejected";
            const FAILURE_RESULT: &'static str =
                "Meters: operation result rejected";
            const FAILURE_MAP: &'static str = "Meters: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "Meters: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Meters: division by zero";
            const FAILURE_SYNTAX: &'static str = "Meters: text not an f64";
            #[inline(always)]
            fn try_construct(it: f64) -> Result<Self, f64> {
                return Ok(MetersItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> f64 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for Meters {
            #[inline(always)]
            fn construct(it: f64) -> Self {
                return MetersItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for Meters {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for Meters {
            type Arith = typekin::facet::Float;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Meters {
            type Operations = typekin::facet::MathOps<
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use meters::Meters;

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
