// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#![allow(dead_code)]
#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        derive_const
    )
)]

#[doc(hidden)]
mod __my_plain {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct MyPlain(i64);

    #[doc(hidden)]
    pub struct MyPlainItems;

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
        typekin::facet::assert_layout::<MyPlain, i64>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i16)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i32)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, i64)> for MyPlain {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        impl typekin::facet::Grant<(Token, i8)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, isize)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for MyPlain {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::facet::Grant<(Token, usize)> for MyPlain {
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
        impl MathRhs<MyPlain> for MyPlain {}
        impl typekin::facet::MathSlots<MyPlain, Token> for MyPlain {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<MyPlain> for i64 {}
        impl<T> typekin::facet::MathSlots<T, Token> for MyPlain
        where
            T: typekin::facet::Math<MyPlain, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<MyPlain> for MyPlain {}
        impl typekin::facet::BitSlots<MyPlain, Token> for MyPlain {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<MyPlain> for i64 {}
        impl<T> typekin::facet::BitSlots<T, Token> for MyPlain
        where
            T: typekin::facet::Bit<MyPlain, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl MyPlain {
            pub const BITS: u32 = i64::BITS;
        }
        impl MyPlain {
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
            pub const fn isqrt(self) -> Self {
                return MyPlainItems::result_or_panic(Self::raw(self).isqrt());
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
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(value) => MyPlainItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<i64>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<i64>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<i64>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be(self) -> Self {
                return MyPlainItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return MyPlainItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(value: Self) -> Self {
                return MyPlainItems::result_or_panic(i64::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return MyPlainItems::result_or_panic(i64::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<i64>()]) -> Self {
                return MyPlainItems::result_or_panic(i64::from_ne_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<i64>()]) -> Self {
                return MyPlainItems::result_or_panic(i64::from_be_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<i64>()]) -> Self {
                return MyPlainItems::result_or_panic(i64::from_le_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn abs(self) -> Self {
                return MyPlainItems::result_or_panic(Self::raw(self).abs());
            }
            #[must_use]
            #[inline(always)]
            pub const fn unsigned_abs(self) -> u64 {
                return Self::raw(self).unsigned_abs();
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u64 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            pub const fn signum(self) -> Self {
                return MyPlainItems::result_or_panic(Self::raw(self).signum());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return MyPlainItems::result_or_panic(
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
                return MyPlainItems::result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_positive(self) -> bool {
                return Self::raw(self).is_positive();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_negative(self) -> bool {
                return Self::raw(self).is_negative();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => MyPlainItems::make(value),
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
                    Some(value) => MyPlainItems::make(value),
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
                    Some(value) => MyPlainItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return MyPlainItems::result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return MyPlainItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_unsigned(self) -> u64 {
                return Self::raw(self).cast_unsigned();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Self::raw(self).checked_abs() {
                    Some(value) => MyPlainItems::make(value),
                    None => None,
                };
            }
        }
        impl MyPlain {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> MyPlain
            where
                T: typekin::facet::Make<MyPlain, Token>,
            {
                return <T as typekin::facet::Make<MyPlain, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<MyPlain, i64>
            where
                T: typekin::facet::TryMake<MyPlain, Token, Rejection = i64>,
            {
                return<T as typekin::facet::TryMake<MyPlain, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: i64) -> MyPlain {
                return MyPlainItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i64 {
                return self.0;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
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
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as i64 == r && r >= 0 {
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
                return if t as i64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as i64 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as i64 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as i64 == r && r >= 0 {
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
                return if t as i64 == r && r >= 0 {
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
                return if t as i64 == r && r >= 0 {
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
                return if t as i64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as i64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as i64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as i64 == r && t < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                let r = Self::raw(self);
                let t = r as f64;
                return if t as i64 == r && t < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: i64) -> Result<Self, i64> {
                return Ok(MyPlainItems::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: i64) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("MyPlain: value rejected")
                    }
                };
            }
        }
        impl MyPlainItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: i64) -> MyPlain {
                return MyPlain(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: i64) -> MyPlain {
                return MyPlain(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: i64) -> Option<MyPlain> {
                return Some(MyPlain(value));
            }
        }
        impl typekin::proof::IntKin for MyPlain {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_signed(i64::BITS)
                    .with_extremes(Self(i64::MIN), Self(i64::MAX))
                    .with_domain_dsl("_");
        }
        impl AsRef<i64> for MyPlain {
            #[inline(always)]
            fn as_ref(&self) -> &i64 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyPlain {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return typekin::facet::parse::<Self>(source).ok_or(());
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<MyPlain> for isize {
            #[inline(always)]
            fn from(value: MyPlain) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyPlain> for i64 {
            #[inline(always)]
            fn from(value: MyPlain) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<MyPlain> for i128 {
            #[inline(always)]
            fn from(value: MyPlain) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<MyPlain> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<MyPlain> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<MyPlain> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<MyPlain> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<MyPlain> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<MyPlain> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl TryFrom<MyPlain> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl TryFrom<MyPlain> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<MyPlain> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<MyPlain> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<MyPlain> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl TryFrom<MyPlain> for f64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f64(value);
            }
        }
        impl core::fmt::Debug for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyPlain").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyPlain {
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
        impl<T: MathRhs<Self>> core::ops::Add<T> for MyPlain {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for MyPlain {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for MyPlain {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for MyPlain {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for MyPlain {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for MyPlain {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for MyPlain {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for MyPlain {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for MyPlain {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for MyPlain {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for MyPlain {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for MyPlain {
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
        impl core::ops::ShlAssign<u32> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for MyPlain {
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
        impl core::ops::ShrAssign<u32> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Neg for MyPlain {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::neg(self);
            }
        }
        impl core::ops::Not for MyPlain {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerExp for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl PartialEq<i64> for MyPlain
        where
            i64: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &i64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <i64 as typekin::facet::Seal<MyPlain, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<i64> for MyPlain
        where
            i64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &i64,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for MyPlain {
            type Raw = i64;
            type Error = i64;
            type Conversions = typekin::facet::conversions::I64;
            const FAILURE_VALUE: &'static str = "MyPlain: value rejected";
            const FAILURE_RESULT: &'static str =
                "MyPlain: operation result rejected";
            const FAILURE_MAP: &'static str = "MyPlain: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "MyPlain: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyPlain: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyPlain: text not an i64";
            #[inline(always)]
            fn try_construct(it: i64) -> Result<Self, i64> {
                return Ok(MyPlainItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> i64 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for MyPlain {
            #[inline(always)]
            fn construct(it: i64) -> Self {
                return MyPlainItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for MyPlain {
            type Operations = typekin::facet::DefaultSignedCore;
        }
        impl typekin::facet::Aspects for MyPlain {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for MyPlain {
            type Operations = typekin::facet::DefaultSignedOps;
        }
    };
}
#[allow(unused_imports)]
pub use __my_plain::MyPlain;

fn main() {
    println!("{:?}", MyPlain::make(123));
}
