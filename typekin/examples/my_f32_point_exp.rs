// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#[doc(hidden)]
mod __position {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[cfg_attr(
        not(any(target_arch = "aarch64", target_arch = "arm")),
        derive(::core::cmp::PartialOrd)
    )]
    #[doc = " A position: differences are plain `f32`, and positions cannot be added."]
    pub struct Position(f32);

    #[doc(hidden)]
    pub struct PositionItems;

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
        typekin::facet::assert_layout::<Position, f32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, f32)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i16)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i8)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(target_pointer_width = "16")]
        impl typekin::facet::Grant<(Token, isize)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(target_pointer_width = "16")]
        impl typekin::facet::Grant<(Token, usize)> for Position {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplySub<W, Token>
        {
        }
        impl MathRhs<Position> for Position {}
        impl typekin::facet::MathSlots<Position, Token> for Position {
            type Add = typekin::facet::Disabled;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Disabled;
            type Div = typekin::facet::Disabled;
            type Rem = typekin::facet::Disabled;
        }
        impl Position {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> Position
            where
                T: typekin::facet::Make<Position, Token>,
            {
                return <T as typekin::facet::Make<Position, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Position, f32>
            where
                T: typekin::facet::TryMake<Position, Token, Rejection = f32>,
            {
                return<T as typekin::facet::TryMake<Position, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: f32) -> Position {
                return PositionItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f32 {
                return self.0;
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f32 == r && r < 4294967296.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f32 == r && r < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f32 == r && r < 2147483648.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f32 == r && r < 9223372036854775808.0 {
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
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as f32 == r && r < 4294967296.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as f32 == r && r < 18446744073709551616.0 {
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
                return if t as f32 == r && r < f32::INFINITY {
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
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as f32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as f32 == r && r < 2147483648.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as f32 == r && r < 9223372036854775808.0 {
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
                return if t as f32 == r
                    && r < 170141183460469231731687303715884105728.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: f32) -> Result<Self, f32> {
                return Ok(PositionItems::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: f32) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("Position: value rejected")
                    }
                };
            }
        }
        impl PositionItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: f32) -> Position {
                return Position(it);
            }
        }
        impl typekin::proof::FloatKin for Position {
            const DOMAIN: typekin::proof::FloatDomain<Self> =
                typekin::proof::FloatDomain::new(
                    typekin::proof::FloatKind::F32,
                )
                .with_extremes(Self(-f32::INFINITY), Self(f32::INFINITY))
                .with_domain_dsl("_");
        }
        impl AsRef<f32> for Position {
            #[inline(always)]
            fn as_ref(&self) -> &f32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Position {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        impl From<Position> for f32 {
            #[inline(always)]
            fn from(value: Position) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Position> for f64 {
            #[inline(always)]
            fn from(value: Position) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Position> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        impl TryFrom<Position> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Position> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Position> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Position> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<Position> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl TryFrom<Position> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl TryFrom<Position> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Position> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<Position> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<Position> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i64(value);
            }
        }
        impl TryFrom<Position> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Position) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i128(value);
            }
        }
        impl core::fmt::Debug for Position {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Position").field(&self.0).finish();
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Position {
            type Output = f32;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl core::fmt::LowerExp for Position {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Position {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
        impl PartialOrd for Position {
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
        impl typekin::facet::Typekin for Position {
            type Raw = f32;
            type Error = f32;
            type Conversions = typekin::facet::conversions::F32;
            const FAILURE_VALUE: &'static str = "Position: value rejected";
            const FAILURE_RESULT: &'static str =
                "Position: operation result rejected";
            const FAILURE_MAP: &'static str = "Position: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "Position: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Position: division by zero";
            const FAILURE_SYNTAX: &'static str = "Position: text not an f32";
            #[inline(always)]
            fn try_construct(it: f32) -> Result<Self, f32> {
                return Ok(PositionItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> f32 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for Position {
            #[inline(always)]
            fn construct(it: f32) -> Self {
                return PositionItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for Position {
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
        impl typekin::facet::Aspects for Position {
            type Arith = typekin::facet::Float;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::RawResult;
        }
    };
}
#[allow(unused_imports)]
pub use __position::Position;

fn main() {
    let start = Position::make(1.5);
    let end = Position::make(4.0);

    let offset: f32 = end - start;
    assert_eq!(offset, 2.5);
    assert!(start < end);

    println!("{offset}");
}
