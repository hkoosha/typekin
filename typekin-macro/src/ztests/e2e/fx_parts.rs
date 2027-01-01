use core::fmt::{
    Debug,
    Formatter,
};
use core::hash::{
    Hash,
    Hasher,
};
use core::ops::Add;
use core::str::FromStr;
use std::cmp::Ordering;

/// One type for each part, without exactly that part.
macro_rules! without {
    ($($name:ident: $part:ident,)*) => {
        $(
            #[typekin::integral(
                domain = -1000..=1000,
                overlay = [display, serde, core_overflow],
                without = $part,
            )]
            pub(crate) struct $name(i16);
        )*
    };
}

without! {
    NoDebug: debug,
    NoHash: hash,
    NoOrd: ord,
    NoBinary: binary,
    NoOctal: octal,
    NoLowerHex: LowerHex,
    NoUpperHex: upper_hex,
    NoLowerExp: lower_exp,
    NoUpperExp: UpperExp,
    NoFromStr: from_str,
    NoInto: into,
    NoTryInto: try_into,
    NoAsRef: as_ref,
    NoDisplay: display,
    NoSerialize: serialize,
    NoDeserialize: deserialize,
    NoCoreBits: core_bits,
    NoCoreBytes: core_bytes,
    NoCoreMath: core_math,
    NoCoreWrapping: core_wrapping,
    NoCoreSaturating: core_saturating,
    NoCoreOverflowing: core_overflowing,
    NoCoreStrict: core_strict,
    NoAdd: Add,
    NoSub: sub,
    NoMul: mul,
    NoDiv: div,
    NoRem: rem,
    NoNeg: neg,
    NoBitAnd: bit_and,
    NoBitOr: bit_or,
    NoBitXor: bit_xor,
    NoNot: not,
    NoShl: shl,
    NoShr: shr,
    NoAddAssign: add_assign,
    NoShlAssign: ShlAssign,
    NoMakeClamped: make_clamped,
    NoFromF64Clamped: from_f64_clamped,
    NoMap: map,
    NoSelfMath: self_math,
    NoSelfBit: self_bit,
    NoMathOps: MathOps,
    NoBitOps: bit_ops,
    NoAssignOps: assign_ops,
    NoClamped: clamped,
    NoNumberFormat: number_format,
    NoCoreMethods: core_methods,
    NoConversions: conversions,
    NoSerde: serde,
}

/// A feature after a role that turns it off.
#[typekin::integral(overlay = [nominal, number_format])]
pub(crate) struct FormattedId(u8);

/// The same the other way around: the role wins.
#[typekin::integral(overlay = [number_format, nominal])]
pub(crate) struct PlainId(u8);

/// A macro with its own overlay puts it first.
#[typekin::nominal(overlay = ordering)]
pub(crate) struct SortedId(u8);

/// The traits that are removed here are written by hand below.
#[typekin::integral(
    domain = ..=100,
    overlay = unsafe,
    without = [debug, hash, ord, from_str, add],
)]
pub(crate) struct Own(u8);

impl Debug for Own {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> core::fmt::Result {
        return write!(formatter, "own {}", self.raw());
    }
}

/// Ignores the last bit.
impl Hash for Own {
    fn hash<H: Hasher>(
        &self,
        state: &mut H,
    ) {
        (self.raw() | 1).hash(state);
    }
}

#[expect(
    clippy::derive_ord_xor_partial_ord,
    reason = "a type without `Ord` keeps the generated `PartialOrd`"
)]
impl Ord for Own {
    fn cmp(
        &self,
        that: &Self,
    ) -> Ordering {
        return self.raw().cmp(&that.raw());
    }
}

/// Reads the number after a `#`.
impl FromStr for Own {
    type Err = ();

    fn from_str(source: &str) -> Result<Self, ()> {
        let digits = source.strip_prefix('#').ok_or(())?;
        let raw = digits.parse().map_err(|_| ())?;
        return Self::try_make(raw).map_err(|_| ());
    }
}

/// Stops at 100.
impl Add for Own {
    type Output = Self;

    fn add(
        self,
        that: Self,
    ) -> Self {
        return Self::make_clamped(self.raw() + that.raw());
    }
}

/// `PartialEq` by hand, beside the other comparisons of a text.
#[typekin::text(without = partial_eq)]
pub(crate) struct Caseless(String);

impl PartialEq for Caseless {
    fn eq(
        &self,
        that: &Self,
    ) -> bool {
        return self.eq_ignore_ascii_case(that);
    }
}

#[typekin::text(overlay = serde, without = deserialize)]
pub(crate) struct WriteOnly(String);

/// With the feature `nightly`, the other comparisons are `const`. Then
/// `PartialEq` must be too, except with `konst = false`.
#[typekin::packed(
    konst = false,
    repr = u16,
    without = [partial_eq, Serialize],
    overlay = [ordering, serde],
)]
pub(crate) struct ReadOnly {
    #[bits(0..8)]
    pub(crate) low: u8,
    #[bits(8..16)]
    pub(crate) high: u8,
}

/// Compares only the low byte.
impl PartialEq for ReadOnly {
    fn eq(
        &self,
        that: &Self,
    ) -> bool {
        return self.low() == that.low();
    }
}

#[typekin::bitflag(
    repr = u8,
    serde = value,
    integral = [without = [not, bit_xor, deserialize]],
)]
pub(crate) enum Mode {
    Read = 1,
    Write = 2,
}
