//! The primitives, numbers, operators and methods that the macro knows.
//!
//! - **Primitives:** [`N`] is an integer type such as `u8`, [`F`] is `f32` or
//!   `f64`, and [`Num`] is either of them.
//! - **Sizes:** a `usize` can have 16, 32 or 64 bits ([`Width`]). The macro
//!   doesn't know which one, so it calculates everything three times.
//! - **Numbers:** [`Int`] is a number that the macro calculates with. No
//!   primitive of Rust holds both `u128::MAX` and `i128::MIN`, so the sign is
//!   stored separately.
//! - **Operators:** [`OPS`] is the table of all operators. Everything that is
//!   done for each operator uses it.
//! - **Methods:** [`FnName`] lists all methods of the primitives that typekin
//!   knows.

use std::cmp::Ordering;
use std::fmt::{
    Display,
    Formatter,
};

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::ToTokens;
use testable::testable;
use typekin_proof::IntValue;
use typekin_proof::internal::closure::IntOp;

use crate::zmachinery::lib::{
    Konsts,
    Named,
    assert_in_order,
};
use crate::zmachinery::quote::quote;

/// How many bits a `usize` has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Width {
    W16,
    W32,
    W64,
}

impl Width {
    /// All three. Something that depends on the width is stored as an array in
    /// this order.
    pub(crate) const ALL: [Self; 3] = [
        Self::W16,
        Self::W32,
        Self::W64,
    ];
    /// How many there are.
    pub(crate) const COUNT: usize = Self::ALL.len();

    /// The position in such an array.
    pub(crate) const fn index(self) -> usize {
        return self as usize;
    }

    /// The number of bits.
    pub(crate) const fn bits(self) -> u32 {
        return match self {
            Self::W16 => 16,
            Self::W32 => 32,
            Self::W64 => 64,
        };
    }
}

/// As text: `16`, `32` or `64`.
impl Display for Width {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(f, "{}", self.bits());
    }
}

/// The `#[cfg(…)]` for these widths. Empty if it is all of them.
fn width_cfg(widths: &[Width]) -> TokenStream {
    let widths = widths.iter().map(Width::to_string).collect::<Vec<_>>();
    return match widths.as_slice() {
        [width] => quote! { #[cfg(target_pointer_width = #width)] },
        _ if widths.len() == Width::COUNT => TokenStream::new(),
        _ => quote! { #[cfg(any(#(target_pointer_width = #widths),*))] },
    };
}

/// Code that can depend on the width, and the `#[cfg(…)]` for each version. If
/// it is the same for all of them, there is only one version.
pub(crate) fn by_width(
    values: [TokenStream; Width::COUNT]
) -> Vec<(TokenStream, TokenStream)> {
    let first = values[0].to_string();
    if values.iter().all(|it| it.to_string() == first) {
        return vec![(TokenStream::new(), values[0].clone())];
    }
    return Width::ALL
        .into_iter()
        .zip(values)
        .map(|(width, value)| (width_cfg(&[width]), value))
        .collect();
}

/// The same for any values. Widths with the same value are combined.
pub(crate) fn by_width_grouped<T: PartialEq>(
    values: [T; Width::COUNT]
) -> Vec<(TokenStream, T)> {
    let mut groups = Vec::<(Vec<Width>, T)>::new();
    for (width, value) in Width::ALL.into_iter().zip(values) {
        match groups.iter_mut().find(|(_, it)| *it == value) {
            Some((widths, _)) => widths.push(width),
            None => groups.push((vec![width], value)),
        }
    }
    return groups
        .into_iter()
        .map(|(widths, value)| (width_cfg(&widths), value))
        .collect();
}

/// The `#[cfg(…)]` for the widths where `enabled` is true. `None` if there is
/// none.
pub(crate) fn pointer_width_cfg(
    enabled: impl FnMut(Width) -> bool
) -> Option<TokenStream> {
    return by_width_grouped(Width::ALL.map(enabled))
        .into_iter()
        .find_map(|(cfg, enabled)| enabled.then_some(cfg));
}

/// An integer type.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[allow(clippy::upper_case_acronyms)]
pub(crate) enum N {
    USIZ,
    ISIZ,
    U008,
    U016,
    U032,
    U064,
    U128,
    I008,
    I016,
    I032,
    I064,
    I128,
}

impl Named for N {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::USIZ, "usize"),
        (Self::ISIZ, "isize"),
        (Self::U008, "u8"),
        (Self::U016, "u16"),
        (Self::U032, "u32"),
        (Self::U064, "u64"),
        (Self::U128, "u128"),
        (Self::I008, "i8"),
        (Self::I016, "i16"),
        (Self::I032, "i32"),
        (Self::I064, "i64"),
        (Self::I128, "i128"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(N::TABLE, 0);

impl N {
    /// The unsigned type of the same size: `u8` for `i8`.
    pub(crate) fn unsigned(self) -> N {
        return match self {
            N::USIZ | N::ISIZ => N::USIZ,
            N::U008 | N::I008 => N::U008,
            N::U016 | N::I016 => N::U016,
            N::U032 | N::I032 => N::U032,
            N::U064 | N::I064 => N::U064,
            N::U128 | N::I128 => N::U128,
        };
    }

    /// The signed type of the same size: `i8` for `u8`.
    pub(crate) fn signed(self) -> N {
        return match self {
            N::USIZ | N::ISIZ => N::ISIZ,
            N::U008 | N::I008 => N::I008,
            N::U016 | N::I016 => N::I016,
            N::U032 | N::I032 => N::I032,
            N::U064 | N::I064 => N::I064,
            N::U128 | N::I128 => N::I128,
        };
    }

    /// The name of the `NonZero` type: `NonZeroU8` for `u8`.
    pub(crate) fn non_zero_rust_name(&self) -> &'static str {
        return match self {
            N::USIZ => "NonZeroUsize",
            N::ISIZ => "NonZeroIsize",
            N::U008 => "NonZeroU8",
            N::U016 => "NonZeroU16",
            N::U032 => "NonZeroU32",
            N::U064 => "NonZeroU64",
            N::U128 => "NonZeroU128",
            N::I008 => "NonZeroI8",
            N::I016 => "NonZeroI16",
            N::I032 => "NonZeroI32",
            N::I064 => "NonZeroI64",
            N::I128 => "NonZeroI128",
        };
    }

    /// The number of bits. The width only matters for `usize` and `isize`.
    pub(crate) fn bits_for_pointer_width(
        self,
        width: Width,
    ) -> u32 {
        return match self {
            N::USIZ | N::ISIZ => width.bits(),
            N::U008 | N::I008 => 8,
            N::U016 | N::I016 => 16,
            N::U032 | N::I032 => 32,
            N::U064 | N::I064 => 64,
            N::U128 | N::I128 => 128,
        };
    }

    /// Whether it can be negative.
    pub fn is_signed(&self) -> bool {
        return matches!(
            self,
            N::ISIZ | N::I008 | N::I016 | N::I032 | N::I064 | N::I128
        );
    }
}

/// An integer type whose size is known. A `usize` has a different one for each
/// width.
#[derive(Clone, Copy)]
pub(crate) struct IntTy {
    pub(crate) signed: bool,
    pub(crate) bits: u32,
    pub(crate) min: Int,
    pub(crate) max: Int,
}

impl IntTy {
    /// The type with this many bits, from 1 to 128. Rust has no `i3`, but the
    /// tests use such types, because they can try every value (ADR 0005).
    #[testable]
    fn of(
        signed: bool,
        bits: u32,
    ) -> Self {
        // For `i8` this is 128, because the smallest value is -128.
        let half = 1u128 << (bits - 1);
        let (min, max) = match signed {
            true => (Int::Negative(half), Int::NonNegative(half - 1)),
            false => (Int::NonNegative(0), Int::NonNegative(half - 1 + half)),
        };
        return Self {
            signed,
            bits,
            min,
            max,
        };
    }

    /// Whether the number fits into the type.
    pub(crate) fn contains(
        self,
        value: Int,
    ) -> bool {
        return self.min <= value && value <= self.max;
    }

    /// A number in which all bits of the type are 1.
    pub(crate) fn mask(self) -> u128 {
        return match self.bits {
            u128::BITS => u128::MAX,
            bits => (1u128 << bits) - 1,
        };
    }

    /// The number that the type stores for these bits. All bits that are too
    /// high are dropped, and for a signed type the highest one is the sign.
    pub(crate) fn wrap(
        self,
        pattern: u128,
    ) -> Int {
        let masked = pattern & self.mask();
        if !self.signed || (masked >> (self.bits - 1)) & 1 == 0 {
            return Int::NonNegative(masked);
        }
        return Int::Negative((!masked & self.mask()) + 1);
    }
}

impl N {
    /// The type with its size.
    pub(crate) fn at(
        self,
        width: Width,
    ) -> IntTy {
        let bits = self.bits_for_pointer_width(width);
        return IntTy::of(self.is_signed(), bits);
    }

    /// The smallest and the largest number of the type.
    pub(crate) fn bounds_for_pointer_width(
        self,
        width: Width,
    ) -> (Int, Int) {
        let ty = self.at(width);
        return (ty.min, ty.max);
    }

    /// Whether every value also fits into `to`.
    #[testable]
    fn can_safe_cast_to(
        self,
        to: Self,
        width: Width,
    ) -> bool {
        let (source, target) = (self.at(width), to.at(width));
        return target.min <= source.min && source.max <= target.max;
    }

    /// The number of bits without the sign. If a float has at least that many
    /// digits, it can hold every value exactly.
    pub(crate) fn magnitude_bits_for_pointer_width(
        self,
        width: Width,
    ) -> u32 {
        let bits = self.bits_for_pointer_width(width);
        return match self.is_signed() {
            true => bits - 1,
            false => bits,
        };
    }
}

// =============================================================================

/// A float type.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[allow(clippy::upper_case_acronyms)]
pub(crate) enum F {
    F032,
    F064,
}

impl Named for F {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::F032, "f32"),
        (Self::F064, "f64"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(F::TABLE, 0);

impl F {
    /// The number of bits.
    pub fn bits(&self) -> u32 {
        return match self {
            Self::F032 => 32,
            Self::F064 => 64,
        };
    }

    /// How many binary digits a value can have: 24 for `f32`, and 53 for `f64`.
    pub fn mantissa_digits(&self) -> u32 {
        return match self {
            Self::F032 => f32::MANTISSA_DIGITS,
            Self::F064 => f64::MANTISSA_DIGITS,
        };
    }

    /// Whether every value also fits into `to`.
    pub(crate) fn can_safe_cast_to(
        self,
        to: Self,
    ) -> bool {
        return self.bits() <= to.bits();
    }

    /// Whether it can hold every value of the integer type exactly.
    pub(crate) fn represents_every(
        self,
        int: N,
        width: Width,
    ) -> bool {
        return int.magnitude_bits_for_pointer_width(width)
            <= self.mantissa_digits();
    }
}

/// A power of two as a float literal: `8.0` for 3. Floats can hold these
/// exactly, so nothing is rounded.
pub(crate) fn pow2_literal(exponent: u32) -> String {
    // The digits in reverse order. They are doubled `exponent` times.
    let mut digits = vec![1u8];
    for _ in 0..exponent {
        let mut carry = 0;
        for digit in &mut digits {
            let doubled = *digit * 2 + carry;
            *digit = doubled % 10;
            carry = doubled / 10;
        }
        if carry > 0 {
            digits.push(carry);
        }
    }
    let mut result = digits
        .iter()
        .rev()
        .map(|it| char::from(b'0' + it))
        .collect::<String>();
    result.push_str(".0");
    return result;
}

// =============================================================================

/// Writes a primitive as `::core::primitive::u8`. So nothing goes wrong if you
/// have a type of your own that is called `u8`.
fn primitive_path(
    name: &str,
    tokens: &mut TokenStream,
) {
    let name = Ident::new(name, Span::call_site());
    tokens.extend(quote! { ::core::primitive::#name });
}

impl ToTokens for N {
    fn to_tokens(
        &self,
        tokens: &mut TokenStream,
    ) {
        primitive_path(self.name(), tokens);
    }
}

impl ToTokens for F {
    fn to_tokens(
        &self,
        tokens: &mut TokenStream,
    ) {
        primitive_path(self.name(), tokens);
    }
}

impl ToTokens for Num {
    fn to_tokens(
        &self,
        tokens: &mut TokenStream,
    ) {
        primitive_path(self.name(), tokens);
    }
}

// =============================================================================

/// An integer or float type.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub(crate) enum Num {
    Int(N),
    Float(F),
}

impl From<N> for Num {
    fn from(it: N) -> Self {
        return Self::Int(it);
    }
}

impl From<F> for Num {
    fn from(it: F) -> Self {
        return Self::Float(it);
    }
}

impl Num {
    /// The type with this name.
    pub fn of(name: impl AsRef<str>) -> Option<Self> {
        let name = name.as_ref();
        return N::of(name)
            .map(Self::Int)
            .or_else(|| F::of(name).map(Self::Float));
    }

    /// All types: first the integers, then the floats.
    pub fn items() -> impl Iterator<Item = Self> {
        return N::items().map(Self::Int).chain(F::items().map(Self::Float));
    }

    /// Its name, such as `u8`.
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Int(it) => it.name(),
            Self::Float(it) => it.name(),
        };
    }

    /// The integer type. `None` for a float.
    pub fn int(&self) -> Option<N> {
        return match self {
            Self::Int(it) => Some(*it),
            Self::Float(_) => None,
        };
    }

    /// Whether `as` keeps every value exactly.
    pub(crate) fn can_safe_cast_to(
        self,
        to: Self,
        width: Width,
    ) -> bool {
        return match (self, to) {
            (Self::Int(from), Self::Int(to)) => {
                from.can_safe_cast_to(to, width)
            }
            (Self::Int(from), Self::Float(to)) => {
                to.represents_every(from, width)
            }
            (Self::Float(_), Self::Int(_)) => false,
            (Self::Float(from), Self::Float(to)) => from.can_safe_cast_to(to),
        };
    }
}

/// A number. For `Negative` the minus is not included, so `Negative(5)` is -5.
/// Zero is always `NonNegative`.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Int {
    Negative(u128),
    NonNegative(u128),
}

impl Ord for Int {
    fn cmp(
        &self,
        that: &Self,
    ) -> Ordering {
        return match (self, that) {
            (Self::Negative(_), Self::NonNegative(_)) => Ordering::Less,
            (Self::NonNegative(_), Self::Negative(_)) => Ordering::Greater,
            (Self::NonNegative(l), Self::NonNegative(r)) => l.cmp(r),
            (Self::Negative(l), Self::Negative(r)) => r.cmp(l),
        };
    }
}

impl PartialOrd for Int {
    fn partial_cmp(
        &self,
        that: &Self,
    ) -> Option<Ordering> {
        return Some(self.cmp(that));
    }
}

impl Display for Int {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            Self::Negative(value) => write!(f, "-{value}"),
            Self::NonNegative(value) => write!(f, "{value}"),
        };
    }
}

impl std::fmt::Debug for Int {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return Display::fmt(self, f);
    }
}

impl Int {
    /// The number with the opposite sign.
    pub(crate) fn negate(self) -> Self {
        return match self {
            Self::Negative(value) => Self::NonNegative(value),
            Self::NonNegative(0) => Self::NonNegative(0),
            Self::NonNegative(value) => Self::Negative(value),
        };
    }

    /// The number minus 1. `None` if it is too small to be stored.
    pub(crate) fn predecessor(self) -> Option<Self> {
        return match self {
            Self::Negative(u128::MAX) => None,
            Self::Negative(value) => Some(Self::Negative(value + 1)),
            Self::NonNegative(0) => Some(Self::Negative(1)),
            Self::NonNegative(value) => Some(Self::NonNegative(value - 1)),
        };
    }

    /// The number plus 1. `None` if it is too large to be stored.
    pub(crate) fn successor(self) -> Option<Self> {
        return match self {
            Self::Negative(1) => Some(Self::NonNegative(0)),
            Self::Negative(value) => Some(Self::Negative(value - 1)),
            Self::NonNegative(u128::MAX) => None,
            Self::NonNegative(value) => Some(Self::NonNegative(value + 1)),
        };
    }
}

impl From<Int> for IntValue {
    fn from(value: Int) -> Self {
        return Self {
            negative: value.is_negative(),
            magnitude: value.magnitude(),
        };
    }
}

impl From<IntValue> for Int {
    fn from(value: IntValue) -> Self {
        return Self::from_sign_magnitude(value.negative, value.magnitude);
    }
}

// Nothing is rounded here. If a result can't be stored, it is `None`.
impl Int {
    /// The number with this sign and value.
    pub(crate) fn from_sign_magnitude(
        negative: bool,
        magnitude: u128,
    ) -> Self {
        return match negative && magnitude != 0 {
            true => Self::Negative(magnitude),
            false => Self::NonNegative(magnitude),
        };
    }

    /// The value without the sign.
    pub(crate) fn magnitude(self) -> u128 {
        return match self {
            Self::Negative(value) | Self::NonNegative(value) => value,
        };
    }

    /// Whether it is less than zero.
    pub(crate) fn is_negative(self) -> bool {
        return matches!(self, Self::Negative(_));
    }

    /// `self + rhs`
    pub(crate) fn checked_add(
        self,
        rhs: Self,
    ) -> Option<Self> {
        let (left, right) = (self.magnitude(), rhs.magnitude());
        if self.is_negative() == rhs.is_negative() {
            return Some(Self::from_sign_magnitude(
                self.is_negative(),
                left.checked_add(right)?,
            ));
        }
        return Some(match left >= right {
            true => Self::from_sign_magnitude(self.is_negative(), left - right),
            false => Self::from_sign_magnitude(rhs.is_negative(), right - left),
        });
    }

    /// `self - rhs`
    pub(crate) fn checked_sub(
        self,
        rhs: Self,
    ) -> Option<Self> {
        return self.checked_add(rhs.negate());
    }

    /// `self * rhs`
    pub(crate) fn checked_mul(
        self,
        rhs: Self,
    ) -> Option<Self> {
        return Some(Self::from_sign_magnitude(
            self.is_negative() != rhs.is_negative(),
            self.magnitude().checked_mul(rhs.magnitude())?,
        ));
    }

    /// `self / rhs`, rounded towards zero as in Rust. `None` if `rhs` is 0.
    pub(crate) fn checked_div(
        self,
        rhs: Self,
    ) -> Option<Self> {
        return Some(Self::from_sign_magnitude(
            self.is_negative() != rhs.is_negative(),
            self.magnitude().checked_div(rhs.magnitude())?,
        ));
    }

    /// `self % rhs`, with the sign of `self` as in Rust.
    pub(crate) fn checked_rem(
        self,
        rhs: Self,
    ) -> Option<Self> {
        return Some(Self::from_sign_magnitude(
            self.is_negative(),
            self.magnitude().checked_rem(rhs.magnitude())?,
        ));
    }

    /// `self.div_euclid(rhs)`
    pub(crate) fn checked_div_euclid(
        self,
        rhs: Self,
    ) -> Option<Self> {
        let quotient = self.checked_div(rhs)?;
        if !self.checked_rem(rhs)?.is_negative() {
            return Some(quotient);
        }
        return match rhs.is_negative() {
            true => quotient.checked_add(Self::NonNegative(1)),
            false => quotient.checked_sub(Self::NonNegative(1)),
        };
    }

    /// `self.rem_euclid(rhs)`, which is never negative.
    pub(crate) fn checked_rem_euclid(
        self,
        rhs: Self,
    ) -> Option<Self> {
        let remainder = self.checked_rem(rhs)?;
        return match remainder.is_negative() {
            true => remainder.checked_add(Self::NonNegative(rhs.magnitude())),
            false => Some(remainder),
        };
    }

    /// How many bits are needed to write the number: 3 for 5 (`101`). `None` if
    /// it is negative.
    pub(crate) fn bitlen(self) -> Option<u32> {
        return match self {
            Self::Negative(_) => None,
            Self::NonNegative(value) => {
                Some(u128::BITS - value.leading_zeros())
            }
        };
    }

    /// The square root, rounded down. `None` if the number is negative.
    pub(crate) fn isqrt(self) -> Option<Self> {
        return match self {
            Self::Negative(_) => None,
            Self::NonNegative(value) => Some(Self::NonNegative(value.isqrt())),
        };
    }

    /// The bits of the number, as a computer stores it in 128 bits.
    pub(crate) fn pattern(self) -> u128 {
        return match self {
            Int::NonNegative(it) => it,
            Int::Negative(it) => it.wrapping_neg(),
        };
    }

    /// The number as an `i128`. It must fit.
    pub(crate) fn to_i128(self) -> i128 {
        return self.pattern() as i128;
    }

    /// The number of an `i128`.
    pub(crate) fn from_i128(value: i128) -> Int {
        return Int::from_sign_magnitude(value < 0, value.unsigned_abs());
    }

    /// `self >> amount`, without any limit for the amount. The result is
    /// rounded down, so -1 stays -1.
    pub(crate) fn shr_floor(
        self,
        amount: u32,
    ) -> Int {
        return match self {
            Int::NonNegative(it) => {
                Int::NonNegative(it.checked_shr(amount).unwrap_or(0))
            }
            // Division rounds towards zero, but a shift rounds down. So for
            // negative numbers, this rounds up without the sign.
            Int::Negative(it) => {
                Int::Negative((it - 1).checked_shr(amount).unwrap_or(0) + 1)
            }
        };
    }

    /// The largest number with the same number of bits: 7 for 5. The number
    /// must not be negative.
    pub(crate) fn mask(self) -> Int {
        let bits = self.bitlen().expect("mask of a non-negative value");
        return Int::NonNegative(match bits {
            u128::BITS => u128::MAX,
            bits => (1u128 << bits) - 1,
        });
    }

    /// `-self - 1`, which is the same as `!self` for a signed type.
    pub(crate) fn bitwise_not(self) -> Int {
        return self
            .negate()
            .checked_sub(Int::NonNegative(1))
            .expect("`!` of a primitive value fits");
    }
}

/// A set of numbers, as ranges that are sorted and don't touch.
#[derive(Clone)]
pub(crate) struct IntervalSet(Vec<(Int, Int)>);

impl IntervalSet {
    /// The set of these ranges. They can overlap and be in any order. A range
    /// whose end is before its start is ignored.
    pub(crate) fn new(mut intervals: Vec<(Int, Int)>) -> Self {
        intervals.retain(|(lo, hi)| lo <= hi);
        intervals.sort();
        let mut result = Vec::<(Int, Int)>::with_capacity(intervals.len());
        for (lo, hi) in intervals {
            if let Some(last) = result.last_mut()
                && last.1.successor().is_none_or(|it| lo <= it)
            {
                last.1 = last.1.max(hi);
                continue;
            }
            result.push((lo, hi));
        }
        return Self(result);
    }
}

/// The ranges.
impl std::ops::Deref for IntervalSet {
    type Target = [(Int, Int)];

    fn deref(&self) -> &Self::Target {
        return &self.0;
    }
}

// =============================================================================

/// An operator. Generated code always follows this order.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Neg,
    Not,
}

impl Op {
    /// Its row in [`OPS`].
    pub(crate) fn spec(self) -> &'static OpSpec {
        return &OPS[self as usize];
    }
}

/// What is on the right side.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OpKind {
    /// A value, for `+ - * / %`. The result can be too large.
    Arith,
    /// A value, for `& | ^`.
    Bitwise,
    /// How many bits to shift by, for `<< >>`.
    Shift,
    /// Nothing, as in `-x` and `!x`.
    Unary,
}

impl OpKind {
    /// Whether there is a value on the right side.
    pub(crate) fn has_operand(self) -> bool {
        return matches!(self, Self::Arith | Self::Bitwise);
    }
}

/// What the macro has to know about an operator.
pub(crate) struct OpSpec {
    pub(crate) op: Op,
    /// The trait, such as `Add`. For `+=` it is `AddAssign`.
    pub(crate) trait_name: &'static str,
    /// The method, such as `add`.
    pub(crate) method: &'static str,
    pub(crate) kind: OpKind,
    /// The setting in `konst` for all operators of this kind.
    pub(crate) family: Konsts,
    /// The setting in `konst` for only this one.
    pub(crate) konst: Konsts,
    /// The same operator in `typekin-proof`.
    pub(crate) closure: IntOp,
    /// How it is written, such as `+`.
    pub(crate) symbol: &'static str,
    /// The method that returns `None` if the result is not valid, such as
    /// `checked_add`.
    pub(crate) checked: FnName,
}

impl OpSpec {
    /// The operator as code.
    pub(crate) fn token(&self) -> TokenStream {
        return self.symbol.parse().expect("an operator symbol is a token");
    }

    /// The trait `ApplyAdd` in the facet crate. It is for the value on the
    /// right side.
    pub(crate) fn apply_trait(&self) -> String {
        return format!("Apply{}", self.trait_name);
    }

    /// Its method, `apply_add`.
    pub(crate) fn apply_method(&self) -> Ident {
        return quote::format_ident!("apply_{}", self.method);
    }

    /// Both settings in `konst`. The one for only this operator counts more.
    pub(crate) fn konsts(&self) -> [Konsts; 2] {
        return [
            self.konst,
            self.family,
        ];
    }
}

/// All operators.
pub(crate) const OPS: &[OpSpec] = &[
    OpSpec {
        op: Op::Add,
        trait_name: "Add",
        method: "add",
        kind: OpKind::Arith,
        family: Konsts::Math,
        konst: Konsts::Add,
        closure: IntOp::Add,
        symbol: "+",
        checked: FnName::CheckedAdd,
    },
    OpSpec {
        op: Op::Sub,
        trait_name: "Sub",
        method: "sub",
        kind: OpKind::Arith,
        family: Konsts::Math,
        konst: Konsts::Sub,
        closure: IntOp::Sub,
        symbol: "-",
        checked: FnName::CheckedSub,
    },
    OpSpec {
        op: Op::Mul,
        trait_name: "Mul",
        method: "mul",
        kind: OpKind::Arith,
        family: Konsts::Math,
        konst: Konsts::Mul,
        closure: IntOp::Mul,
        symbol: "*",
        checked: FnName::CheckedMul,
    },
    OpSpec {
        op: Op::Div,
        trait_name: "Div",
        method: "div",
        kind: OpKind::Arith,
        family: Konsts::Math,
        konst: Konsts::Div,
        closure: IntOp::Div,
        symbol: "/",
        checked: FnName::CheckedDiv,
    },
    OpSpec {
        op: Op::Rem,
        trait_name: "Rem",
        method: "rem",
        kind: OpKind::Arith,
        family: Konsts::Math,
        konst: Konsts::Rem,
        closure: IntOp::Rem,
        symbol: "%",
        checked: FnName::CheckedRem,
    },
    OpSpec {
        op: Op::BitAnd,
        trait_name: "BitAnd",
        method: "bitand",
        kind: OpKind::Bitwise,
        family: Konsts::Bit,
        konst: Konsts::And,
        closure: IntOp::BitAnd,
        symbol: "&",
        checked: FnName::CheckedBitAnd,
    },
    OpSpec {
        op: Op::BitOr,
        trait_name: "BitOr",
        method: "bitor",
        kind: OpKind::Bitwise,
        family: Konsts::Bit,
        konst: Konsts::Or,
        closure: IntOp::BitOr,
        symbol: "|",
        checked: FnName::CheckedBitOr,
    },
    OpSpec {
        op: Op::BitXor,
        trait_name: "BitXor",
        method: "bitxor",
        kind: OpKind::Bitwise,
        family: Konsts::Bit,
        konst: Konsts::Xor,
        closure: IntOp::BitXor,
        symbol: "^",
        checked: FnName::CheckedBitXor,
    },
    OpSpec {
        op: Op::Shl,
        trait_name: "Shl",
        method: "shl",
        kind: OpKind::Shift,
        family: Konsts::Math,
        konst: Konsts::Shl,
        closure: IntOp::Shl,
        symbol: "<<",
        checked: FnName::CheckedShl,
    },
    OpSpec {
        op: Op::Shr,
        trait_name: "Shr",
        method: "shr",
        kind: OpKind::Shift,
        family: Konsts::Math,
        konst: Konsts::Shr,
        closure: IntOp::Shr,
        symbol: ">>",
        checked: FnName::CheckedShr,
    },
    OpSpec {
        op: Op::Neg,
        trait_name: "Neg",
        method: "neg",
        kind: OpKind::Unary,
        family: Konsts::Math,
        konst: Konsts::Neg,
        closure: IntOp::Neg,
        symbol: "-",
        checked: FnName::CheckedNeg,
    },
    OpSpec {
        op: Op::Not,
        trait_name: "Not",
        method: "not",
        kind: OpKind::Unary,
        family: Konsts::Bit,
        konst: Konsts::Not,
        closure: IntOp::Not,
        symbol: "!",
        checked: FnName::CheckedNot,
    },
];

assert_in_order!(OPS, op);
// No operator is missing.
const _: () = assert!(OPS.len() == Op::Not as usize + 1);

// =============================================================================

/// A method that typekin knows: those of the primitives, those of `String`, and
/// those that a `domain` can use. They are sorted by name, so that lists of
/// them are sorted too.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum FnName {
    Abs,
    AbsDiff,
    Acos,
    Acosh,
    AsBytes,
    AsStr,
    Asin,
    Asinh,
    Atan,
    Atan2,
    Atanh,
    BitWidth,
    BorrowingSub,
    Capacity,
    CarryingAdd,
    CarryingMul,
    CarryingMulAdd,
    CastSigned,
    CastUnsigned,
    Cbrt,
    Ceil,
    CheckedAbs,
    CheckedAdd,
    CheckedBitAnd,
    CheckedBitOr,
    CheckedBitXor,
    CheckedDiv,
    CheckedDivEuclid,
    CheckedIlog,
    CheckedIlog10,
    CheckedIlog2,
    CheckedIsqrt,
    CheckedMul,
    CheckedNeg,
    CheckedNextMultipleOf,
    CheckedNextPowerOfTwo,
    CheckedNot,
    CheckedPow,
    CheckedRem,
    CheckedRemEuclid,
    CheckedShl,
    CheckedShr,
    CheckedSub,
    Clamp,
    Classify,
    Clear,
    Copysign,
    Cos,
    Cosh,
    CountOnes,
    CountZeros,
    DivCeil,
    DivEuclid,
    EqIgnoreAsciiCase,
    EscapeAscii,
    Exp,
    Exp2,
    ExpM1,
    Floor,
    Fract,
    FromBe,
    FromBeBytes,
    FromBits,
    FromLe,
    FromLeBytes,
    FromNeBytes,
    FunnelShl,
    FunnelShr,
    HighestOne,
    Hypot,
    Ilog,
    Ilog10,
    Ilog2,
    Insert,
    InsertStr,
    IntoBytes,
    IsAscii,
    IsAsciiAlphabetic,
    IsAsciiAlphanumeric,
    IsAsciiControl,
    IsAsciiDigit,
    IsAsciiGraphic,
    IsAsciiHexdigit,
    IsAsciiLowercase,
    IsAsciiPunctuation,
    IsAsciiUppercase,
    IsAsciiWhitespace,
    IsEmpty,
    IsFinite,
    IsInfinite,
    IsMultipleOf,
    IsNan,
    IsNegative,
    IsNormal,
    IsPositive,
    IsPowerOfTwo,
    IsSignNegative,
    IsSignPositive,
    IsSubnormal,
    IsolateHighestOne,
    IsolateLowestOne,
    Isqrt,
    LeadingOnes,
    LeadingZeros,
    Len,
    Ln,
    Ln1p,
    Log,
    Log10,
    Log2,
    LowestOne,
    Max,
    Midpoint,
    Min,
    MulAdd,
    NextDown,
    NextMultipleOf,
    NextPowerOfTwo,
    NextUp,
    OverflowingAbs,
    OverflowingAdd,
    OverflowingDiv,
    OverflowingDivEuclid,
    OverflowingMul,
    OverflowingNeg,
    OverflowingPow,
    OverflowingRem,
    OverflowingRemEuclid,
    OverflowingShl,
    OverflowingShr,
    OverflowingSub,
    Pop,
    Pow,
    Powf,
    Powi,
    Push,
    PushStr,
    Recip,
    RemEuclid,
    Remove,
    ReplaceRange,
    Retain,
    ReverseBits,
    RotateLeft,
    RotateRight,
    Round,
    RoundTiesEven,
    SaturatingAbs,
    SaturatingAdd,
    SaturatingDiv,
    SaturatingMul,
    SaturatingNeg,
    SaturatingPow,
    SaturatingSub,
    Signum,
    Sin,
    SinCos,
    Sinh,
    Sqrt,
    StrictAbs,
    StrictAdd,
    StrictDiv,
    StrictDivEuclid,
    StrictMul,
    StrictNeg,
    StrictPow,
    StrictRem,
    StrictRemEuclid,
    StrictShl,
    StrictShr,
    StrictSub,
    SwapBytes,
    Tan,
    Tanh,
    ToAsciiLowercase,
    ToAsciiUppercase,
    ToBe,
    ToBeBytes,
    ToBits,
    ToDegrees,
    ToLe,
    ToLeBytes,
    ToNeBytes,
    ToRadians,
    TotalCmp,
    TrailingOnes,
    TrailingZeros,
    Trunc,
    Truncate,
    UnboundedShl,
    UnboundedShr,
    UnsignedAbs,
    WrappingAbs,
    WrappingAdd,
    WrappingDiv,
    WrappingDivEuclid,
    WrappingMul,
    WrappingNeg,
    WrappingPow,
    WrappingRem,
    WrappingRemEuclid,
    WrappingShl,
    WrappingShr,
    WrappingSub,
}

impl Named for FnName {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Abs, "abs"),
        (Self::AbsDiff, "abs_diff"),
        (Self::Acos, "acos"),
        (Self::Acosh, "acosh"),
        (Self::AsBytes, "as_bytes"),
        (Self::AsStr, "as_str"),
        (Self::Asin, "asin"),
        (Self::Asinh, "asinh"),
        (Self::Atan, "atan"),
        (Self::Atan2, "atan2"),
        (Self::Atanh, "atanh"),
        (Self::BitWidth, "bit_width"),
        (Self::BorrowingSub, "borrowing_sub"),
        (Self::Capacity, "capacity"),
        (Self::CarryingAdd, "carrying_add"),
        (Self::CarryingMul, "carrying_mul"),
        (Self::CarryingMulAdd, "carrying_mul_add"),
        (Self::CastSigned, "cast_signed"),
        (Self::CastUnsigned, "cast_unsigned"),
        (Self::Cbrt, "cbrt"),
        (Self::Ceil, "ceil"),
        (Self::CheckedAbs, "checked_abs"),
        (Self::CheckedAdd, "checked_add"),
        (Self::CheckedBitAnd, "checked_bitand"),
        (Self::CheckedBitOr, "checked_bitor"),
        (Self::CheckedBitXor, "checked_bitxor"),
        (Self::CheckedDiv, "checked_div"),
        (Self::CheckedDivEuclid, "checked_div_euclid"),
        (Self::CheckedIlog, "checked_ilog"),
        (Self::CheckedIlog10, "checked_ilog10"),
        (Self::CheckedIlog2, "checked_ilog2"),
        (Self::CheckedIsqrt, "checked_isqrt"),
        (Self::CheckedMul, "checked_mul"),
        (Self::CheckedNeg, "checked_neg"),
        (Self::CheckedNextMultipleOf, "checked_next_multiple_of"),
        (Self::CheckedNextPowerOfTwo, "checked_next_power_of_two"),
        (Self::CheckedNot, "checked_not"),
        (Self::CheckedPow, "checked_pow"),
        (Self::CheckedRem, "checked_rem"),
        (Self::CheckedRemEuclid, "checked_rem_euclid"),
        (Self::CheckedShl, "checked_shl"),
        (Self::CheckedShr, "checked_shr"),
        (Self::CheckedSub, "checked_sub"),
        (Self::Clamp, "clamp"),
        (Self::Classify, "classify"),
        (Self::Clear, "clear"),
        (Self::Copysign, "copysign"),
        (Self::Cos, "cos"),
        (Self::Cosh, "cosh"),
        (Self::CountOnes, "count_ones"),
        (Self::CountZeros, "count_zeros"),
        (Self::DivCeil, "div_ceil"),
        (Self::DivEuclid, "div_euclid"),
        (Self::EqIgnoreAsciiCase, "eq_ignore_ascii_case"),
        (Self::EscapeAscii, "escape_ascii"),
        (Self::Exp, "exp"),
        (Self::Exp2, "exp2"),
        (Self::ExpM1, "exp_m1"),
        (Self::Floor, "floor"),
        (Self::Fract, "fract"),
        (Self::FromBe, "from_be"),
        (Self::FromBeBytes, "from_be_bytes"),
        (Self::FromBits, "from_bits"),
        (Self::FromLe, "from_le"),
        (Self::FromLeBytes, "from_le_bytes"),
        (Self::FromNeBytes, "from_ne_bytes"),
        (Self::FunnelShl, "funnel_shl"),
        (Self::FunnelShr, "funnel_shr"),
        (Self::HighestOne, "highest_one"),
        (Self::Hypot, "hypot"),
        (Self::Ilog, "ilog"),
        (Self::Ilog10, "ilog10"),
        (Self::Ilog2, "ilog2"),
        (Self::Insert, "insert"),
        (Self::InsertStr, "insert_str"),
        (Self::IntoBytes, "into_bytes"),
        (Self::IsAscii, "is_ascii"),
        (Self::IsAsciiAlphabetic, "is_ascii_alphabetic"),
        (Self::IsAsciiAlphanumeric, "is_ascii_alphanumeric"),
        (Self::IsAsciiControl, "is_ascii_control"),
        (Self::IsAsciiDigit, "is_ascii_digit"),
        (Self::IsAsciiGraphic, "is_ascii_graphic"),
        (Self::IsAsciiHexdigit, "is_ascii_hexdigit"),
        (Self::IsAsciiLowercase, "is_ascii_lowercase"),
        (Self::IsAsciiPunctuation, "is_ascii_punctuation"),
        (Self::IsAsciiUppercase, "is_ascii_uppercase"),
        (Self::IsAsciiWhitespace, "is_ascii_whitespace"),
        (Self::IsEmpty, "is_empty"),
        (Self::IsFinite, "is_finite"),
        (Self::IsInfinite, "is_infinite"),
        (Self::IsMultipleOf, "is_multiple_of"),
        (Self::IsNan, "is_nan"),
        (Self::IsNegative, "is_negative"),
        (Self::IsNormal, "is_normal"),
        (Self::IsPositive, "is_positive"),
        (Self::IsPowerOfTwo, "is_power_of_two"),
        (Self::IsSignNegative, "is_sign_negative"),
        (Self::IsSignPositive, "is_sign_positive"),
        (Self::IsSubnormal, "is_subnormal"),
        (Self::IsolateHighestOne, "isolate_highest_one"),
        (Self::IsolateLowestOne, "isolate_lowest_one"),
        (Self::Isqrt, "isqrt"),
        (Self::LeadingOnes, "leading_ones"),
        (Self::LeadingZeros, "leading_zeros"),
        (Self::Len, "len"),
        (Self::Ln, "ln"),
        (Self::Ln1p, "ln_1p"),
        (Self::Log, "log"),
        (Self::Log10, "log10"),
        (Self::Log2, "log2"),
        (Self::LowestOne, "lowest_one"),
        (Self::Max, "max"),
        (Self::Midpoint, "midpoint"),
        (Self::Min, "min"),
        (Self::MulAdd, "mul_add"),
        (Self::NextDown, "next_down"),
        (Self::NextMultipleOf, "next_multiple_of"),
        (Self::NextPowerOfTwo, "next_power_of_two"),
        (Self::NextUp, "next_up"),
        (Self::OverflowingAbs, "overflowing_abs"),
        (Self::OverflowingAdd, "overflowing_add"),
        (Self::OverflowingDiv, "overflowing_div"),
        (Self::OverflowingDivEuclid, "overflowing_div_euclid"),
        (Self::OverflowingMul, "overflowing_mul"),
        (Self::OverflowingNeg, "overflowing_neg"),
        (Self::OverflowingPow, "overflowing_pow"),
        (Self::OverflowingRem, "overflowing_rem"),
        (Self::OverflowingRemEuclid, "overflowing_rem_euclid"),
        (Self::OverflowingShl, "overflowing_shl"),
        (Self::OverflowingShr, "overflowing_shr"),
        (Self::OverflowingSub, "overflowing_sub"),
        (Self::Pop, "pop"),
        (Self::Pow, "pow"),
        (Self::Powf, "powf"),
        (Self::Powi, "powi"),
        (Self::Push, "push"),
        (Self::PushStr, "push_str"),
        (Self::Recip, "recip"),
        (Self::RemEuclid, "rem_euclid"),
        (Self::Remove, "remove"),
        (Self::ReplaceRange, "replace_range"),
        (Self::Retain, "retain"),
        (Self::ReverseBits, "reverse_bits"),
        (Self::RotateLeft, "rotate_left"),
        (Self::RotateRight, "rotate_right"),
        (Self::Round, "round"),
        (Self::RoundTiesEven, "round_ties_even"),
        (Self::SaturatingAbs, "saturating_abs"),
        (Self::SaturatingAdd, "saturating_add"),
        (Self::SaturatingDiv, "saturating_div"),
        (Self::SaturatingMul, "saturating_mul"),
        (Self::SaturatingNeg, "saturating_neg"),
        (Self::SaturatingPow, "saturating_pow"),
        (Self::SaturatingSub, "saturating_sub"),
        (Self::Signum, "signum"),
        (Self::Sin, "sin"),
        (Self::SinCos, "sin_cos"),
        (Self::Sinh, "sinh"),
        (Self::Sqrt, "sqrt"),
        (Self::StrictAbs, "strict_abs"),
        (Self::StrictAdd, "strict_add"),
        (Self::StrictDiv, "strict_div"),
        (Self::StrictDivEuclid, "strict_div_euclid"),
        (Self::StrictMul, "strict_mul"),
        (Self::StrictNeg, "strict_neg"),
        (Self::StrictPow, "strict_pow"),
        (Self::StrictRem, "strict_rem"),
        (Self::StrictRemEuclid, "strict_rem_euclid"),
        (Self::StrictShl, "strict_shl"),
        (Self::StrictShr, "strict_shr"),
        (Self::StrictSub, "strict_sub"),
        (Self::SwapBytes, "swap_bytes"),
        (Self::Tan, "tan"),
        (Self::Tanh, "tanh"),
        (Self::ToAsciiLowercase, "to_ascii_lowercase"),
        (Self::ToAsciiUppercase, "to_ascii_uppercase"),
        (Self::ToBe, "to_be"),
        (Self::ToBeBytes, "to_be_bytes"),
        (Self::ToBits, "to_bits"),
        (Self::ToDegrees, "to_degrees"),
        (Self::ToLe, "to_le"),
        (Self::ToLeBytes, "to_le_bytes"),
        (Self::ToNeBytes, "to_ne_bytes"),
        (Self::ToRadians, "to_radians"),
        (Self::TotalCmp, "total_cmp"),
        (Self::TrailingOnes, "trailing_ones"),
        (Self::TrailingZeros, "trailing_zeros"),
        (Self::Trunc, "trunc"),
        (Self::Truncate, "truncate"),
        (Self::UnboundedShl, "unbounded_shl"),
        (Self::UnboundedShr, "unbounded_shr"),
        (Self::UnsignedAbs, "unsigned_abs"),
        (Self::WrappingAbs, "wrapping_abs"),
        (Self::WrappingAdd, "wrapping_add"),
        (Self::WrappingDiv, "wrapping_div"),
        (Self::WrappingDivEuclid, "wrapping_div_euclid"),
        (Self::WrappingMul, "wrapping_mul"),
        (Self::WrappingNeg, "wrapping_neg"),
        (Self::WrappingPow, "wrapping_pow"),
        (Self::WrappingRem, "wrapping_rem"),
        (Self::WrappingRemEuclid, "wrapping_rem_euclid"),
        (Self::WrappingShl, "wrapping_shl"),
        (Self::WrappingShr, "wrapping_shr"),
        (Self::WrappingSub, "wrapping_sub"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(FnName::TABLE, 0);
