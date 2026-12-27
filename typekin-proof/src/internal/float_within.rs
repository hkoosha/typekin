//! Whether every value of an integer or float type fits a float type, without
//! rounding.

use core::fmt;

use crate::internal::int_within::{
    self,
    RawInt,
};
use crate::internal::message::Message;
use crate::{
    FloatDomain,
    FloatFlags,
    FloatForm,
    FloatInterval,
    FloatKin,
    FloatKind,
    IntDomain,
    IntKin,
    IntPiece,
    IntValue,
};

/// A type that a float type can take values from (int or float).
///
/// The macro can't tell which type the value is being taken from:
///
/// ```ignore
/// #[typekin::normalized_float(domain = 0.0..=1000.0, friend = Within for Percent)]
/// pub struct Ratio(f64);
/// ```
///
/// Here the macro sees only the name `Percent`. If it's an integer type, the
/// domain is `<Percent as IntKin>::DOMAIN`. If it's a float type, it's
/// `<Percent as FloatKin>::DOMAIN`. The macro has to write one of them, and a
/// wrong guess wouldn't compile.
///
/// With `Source` it writes the same thing for both, and the compiler picks the
/// right impl:
///
/// ```ignore
/// <Percent as Source<_>>::DOMAIN
/// ```
///
/// The result is a [`SourceDomain`], an enum with `Int(…)` or `Float(…)`. The
/// proof then looks at which one it is and compares the values accordingly.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no numeric domain",
    label = "not an integer or float type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::integral]` or `#[typekin::normalized_float]`, or implement `typekin::proof::IntKin` or `FloatKin` for it",
    note = "for any other type, use `mapped = function({Self})`, which checks every value"
)]
pub trait Source<D>: Sized {
    const DOMAIN: SourceDomain<Self>;
}

impl<T: IntKin> Source<IntDomain<T>> for T {
    const DOMAIN: SourceDomain<Self> = SourceDomain::Int(<T as IntKin>::DOMAIN);
}

impl<T: FloatKin> Source<FloatDomain<T>> for T {
    const DOMAIN: SourceDomain<Self> =
        SourceDomain::Float(<T as FloatKin>::DOMAIN);
}

// A handwritten type could say that it holds a `u8`, and then return a `u64`
// from `raw`. So take the real type from its `raw` function, without calling
// it.
enum RawKind {
    Int(RawInt),
    Float(FloatKind),
}

trait Raw {
    const KIND: RawKind;
}

impl Raw for i8 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: true,
        bits: Self::BITS,
    });
}
impl Raw for i16 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: true,
        bits: Self::BITS,
    });
}
impl Raw for i32 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: true,
        bits: Self::BITS,
    });
}
impl Raw for i64 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: true,
        bits: Self::BITS,
    });
}
impl Raw for i128 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: true,
        bits: Self::BITS,
    });
}
impl Raw for isize {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: true,
        bits: Self::BITS,
    });
}
impl Raw for u8 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: false,
        bits: Self::BITS,
    });
}
impl Raw for u16 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: false,
        bits: Self::BITS,
    });
}
impl Raw for u32 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: false,
        bits: Self::BITS,
    });
}
impl Raw for u64 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: false,
        bits: Self::BITS,
    });
}
impl Raw for u128 {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: false,
        bits: Self::BITS,
    });
}
impl Raw for usize {
    const KIND: RawKind = RawKind::Int(RawInt {
        signed: false,
        bits: Self::BITS,
    });
}

impl Raw for f32 {
    const KIND: RawKind = RawKind::Float(FloatKind::F32);
}

impl Raw for f64 {
    const KIND: RawKind = RawKind::Float(FloatKind::F64);
}

/// The domain of a type that is either an integer or a float.
#[derive(Clone, Copy)]
pub enum SourceDomain<T> {
    Int(IntDomain<T>),
    Float(FloatDomain<T>),
}

impl<T> SourceDomain<T> {
    #[must_use]
    pub const fn is_vouched(&self) -> bool {
        return match self {
            Self::Int(domain) => domain.is_vouched(),
            Self::Float(domain) => domain.is_vouched(),
        };
    }

    /// The table of an 8-bit type, so that the target's own functions can run
    /// on every value. All of them fit an `i16`.
    #[must_use]
    pub const fn table(&self) -> Option<int_within::Table<'static>> {
        let raw = RawInt {
            signed: true,
            bits: i16::BITS,
        };
        return match self {
            Self::Int(domain) => int_within::table(domain, raw, None),
            Self::Float(_) => None,
        };
    }

    /// Stops the build if `raw` returns another type than the published one.
    #[expect(private_bounds, reason = "only primitive raw types may match")]
    #[track_caller]
    pub const fn check_raw<A, R: Raw>(
        &self,
        _: fn(A) -> R,
    ) {
        let agrees = match (self, R::KIND) {
            (Self::Int(domain), RawKind::Int(RawInt { signed, bits })) => {
                domain.signed() == signed && domain.bits() == bits
            }
            (Self::Float(domain), RawKind::Float(kind)) => {
                domain.kind() as u8 == kind as u8
            }
            _ => false,
        };
        assert!(agrees, "published domain does not match the raw type");
    }

    /// Whether every value can become a float without rounding. This has to be
    /// known before the target checks a value, because a rounded one is a
    /// different number.
    pub const fn prove_exact(
        &self,
        kind: FloatKind,
    ) -> FloatVerdict {
        let domain = match self {
            Self::Float(domain) => {
                return float_conversion(domain.kind(), kind);
            }
            Self::Int(domain) => domain,
        };
        let raw = IntPiece::full(domain.signed(), domain.bits());
        let (pieces, no_form) = match domain.form() {
            Ok(form) => (form.pieces(), None),
            Err(reason) => (raw, Some(reason)),
        };
        return match (first_inexact(pieces, kind), no_form) {
            (None, _) => FloatVerdict::Proven,
            (Some(_), Some(reason)) => FloatVerdict::NoForm(reason),
            (Some(value), None) => FloatVerdict::Inexact(value),
        };
    }

    /// Whether every value is valid for the target, without rounding.
    pub const fn prove(
        &self,
        target: FloatSet<'_>,
    ) -> FloatVerdict {
        return match self {
            Self::Float(domain) => match domain.form() {
                Ok(form) => float_from_float(FloatSet::from_form(form), target),
                Err(reason) => {
                    // The numbers are unknown, but the type and the flags are
                    // not.
                    let mut raw = FloatSet::full(domain.kind());
                    raw.flags = domain.flags();
                    match float_from_float(raw, target) {
                        FloatVerdict::OutsideFloat(..) => {
                            FloatVerdict::NoForm(reason)
                        }
                        verdict => verdict,
                    }
                }
            },
            Self::Int(domain) => {
                if let Some(table) = self.table() {
                    return from_table(table, target);
                }
                let reason = match domain.form() {
                    Ok(form) => return float_from_int(form.pieces(), target),
                    Err(reason) => reason,
                };
                // The values are unknown, but maybe the whole raw type fits.
                // Every `i16` fits an `f32`, for example.
                let raw = IntPiece::full(domain.signed(), domain.bits());
                if float_from_int(raw, target).is_proven() {
                    FloatVerdict::Proven
                }
                else {
                    FloatVerdict::NoForm(reason)
                }
            }
        };
    }
}

/// Like `FloatForm`, but the ranges don't have to be `'static`, so the macro
/// can use its own. Here too, only the flags decide about NaN and the two
/// zeros.
#[derive(Clone, Copy)]
pub struct FloatSet<'a> {
    kind: FloatKind,
    intervals: &'a [FloatInterval],
    flags: FloatFlags,
}

impl<'a> FloatSet<'a> {
    #[must_use]
    pub const fn new(
        kind: FloatKind,
        intervals: &'a [FloatInterval],
        flags: FloatFlags,
    ) -> Self {
        return Self {
            kind,
            intervals,
            flags,
        };
    }

    #[must_use]
    const fn from_form(form: FloatForm) -> Self {
        return Self::new(form.kind(), form.intervals(), form.flags());
    }

    #[must_use]
    pub const fn full(kind: FloatKind) -> Self {
        return Self::new(kind, FloatInterval::full(kind), FloatFlags::ALL);
    }

    // Numbers the floats in order, so that the next float is always one higher.
    // Both zeros are number 0. It is skipped, because the flags decide about
    // them.
    #[must_use]
    const fn rank(
        &self,
        bits: u64,
    ) -> i64 {
        let sign = sign_bit(self.kind);
        if bits & sign != 0 {
            return -((bits ^ sign) as i64);
        }
        return bits as i64;
    }

    #[must_use]
    const fn bits(
        &self,
        rank: i64,
    ) -> u64 {
        if rank < 0 {
            return sign_bit(self.kind) | rank.unsigned_abs();
        }
        return rank as u64;
    }

    #[must_use]
    const fn value(
        &self,
        rank: i64,
    ) -> f64 {
        return self.kind.value(self.bits(rank));
    }

    #[must_use]
    const fn ends(
        &self,
        index: usize,
    ) -> (i64, i64) {
        let FloatInterval { lo, hi } = self.intervals[index];
        return (self.rank(lo), self.rank(hi));
    }

    // The end of the range that contains `value`. Ask for the values in
    // ascending order: `index` never goes back.
    const fn through(
        &self,
        index: &mut usize,
        value: f64,
    ) -> Option<i64> {
        while *index < self.intervals.len() {
            let (lo, hi) = self.ends(*index);
            if value <= self.value(hi) {
                if self.value(lo) <= value {
                    return Some(hi);
                }
                return None;
            }
            *index += 1;
        }
        return None;
    }
}

#[must_use]
const fn sign_bit(kind: FloatKind) -> u64 {
    return match kind {
        FloatKind::F32 => 1 << 31,
        FloatKind::F64 => 1 << 63,
    };
}

const fn float_conversion(
    source: FloatKind,
    target: FloatKind,
) -> FloatVerdict {
    return match (source, target) {
        (FloatKind::F64, FloatKind::F32) => FloatVerdict::Narrowing,
        _ => FloatVerdict::Proven,
    };
}

/// Whether every float in `source` is in `target`. If not, the answer names the
/// first one that is not. The two zeros are checked separately, and NaN last.
pub const fn float_from_float(
    source: FloatSet<'_>,
    target: FloatSet<'_>,
) -> FloatVerdict {
    let kind = source.kind;
    let conversion = float_conversion(kind, target.kind);
    if !conversion.is_proven() {
        return conversion;
    }
    let outside = outside_nonzero(&source, &target);
    if let Some(rank) = outside
        && rank < 0
    {
        return FloatVerdict::OutsideFloat(kind, source.bits(rank));
    }
    if source.flags.neg_zero && !target.flags.neg_zero {
        return FloatVerdict::OutsideFloat(kind, sign_bit(kind));
    }
    if source.flags.pos_zero && !target.flags.pos_zero {
        return FloatVerdict::OutsideFloat(kind, 0);
    }
    if let Some(rank) = outside {
        return FloatVerdict::OutsideFloat(kind, source.bits(rank));
    }
    if source.flags.nan && !target.flags.nan {
        let bits = match kind {
            FloatKind::F32 => f32::NAN.to_bits() as u64,
            FloatKind::F64 => f64::NAN.to_bits(),
        };
        return FloatVerdict::OutsideFloat(kind, bits);
    }
    return FloatVerdict::Proven;
}

/// The first number in `source` that is not in `target`, leaving out zero.
#[must_use]
const fn outside_nonzero(
    source: &FloatSet<'_>,
    target: &FloatSet<'_>,
) -> Option<i64> {
    let mut interval = 0;
    let mut index = 0;
    while interval < source.intervals.len() {
        let (mut next, end) = source.ends(interval);
        interval += 1;
        while next <= end {
            if next == 0 {
                next += 1;
                continue;
            }
            let Some(last) = target.through(&mut index, source.value(next))
            else {
                return Some(next);
            };
            if matches!(
                (source.kind, target.kind),
                (FloatKind::F32, FloatKind::F64)
            ) {
                // There can be a gap after this range that is too small to
                // contain an `f32`. So look for the next real `f32`, by halving
                // the distance each time.
                let bound = target.value(last);
                if source.value(end) <= bound {
                    break;
                }
                let mut past = end;
                while next + 1 < past {
                    let mid = next.midpoint(past);
                    if source.value(mid) <= bound {
                        next = mid;
                    }
                    else {
                        past = mid;
                    }
                }
                next = past;
            }
            else {
                next = last + 1;
            }
        }
    }
    return None;
}

/// Whether every integer in `pieces` is in `target`. An integer that would be
/// rounded is reported first. The pieces may overlap, so all of them are
/// checked to find the smallest integer that fails.
pub const fn float_from_int(
    pieces: &[IntPiece],
    target: FloatSet<'_>,
) -> FloatVerdict {
    if let Some(value) = first_inexact(pieces, target.kind) {
        return FloatVerdict::Inexact(value);
    }
    let mut least = None;
    let mut index = 0;
    while index < pieces.len() {
        if let Some(value) = outside_piece(pieces[index], &target) {
            least = IntValue::lesser(least, value);
        }
        index += 1;
    }
    return match least {
        None => FloatVerdict::Proven,
        Some(value) => FloatVerdict::OutsideInt(value),
    };
}

/// The smallest integer that a float can't hold exactly.
#[must_use]
const fn first_inexact(
    pieces: &[IntPiece],
    kind: FloatKind,
) -> Option<IntValue> {
    let precision = match kind {
        FloatKind::F32 => f32::MANTISSA_DIGITS,
        FloatKind::F64 => f64::MANTISSA_DIGITS,
    };
    let mut least = None;
    let mut index = 0;
    while index < pieces.len() {
        if let Some(value) = inexact(pieces[index], precision) {
            least = IntValue::lesser(least, value);
        }
        index += 1;
    }
    return least;
}

// Whether a float with `precision` bits holds `magnitude` exactly. Only the
// bits from the first 1 to the last 1 have to fit. The number itself is never
// too large: both float types go beyond `u128::MAX`.
#[must_use]
const fn exact(
    magnitude: u128,
    precision: u32,
) -> bool {
    return magnitude.leading_zeros() + magnitude.trailing_zeros() + precision
        >= u128::BITS;
}

/// The smallest integer of one piece that a float can't hold exactly.
#[must_use]
const fn inexact(
    piece: IntPiece,
    precision: u32,
) -> Option<IntValue> {
    let IntPiece { lo, hi, step } = piece;
    if !exact(lo.magnitude, precision) {
        return Some(lo);
    }
    // Every number here can be divided by 2^shift, so all of them are exact up
    // to 2^(precision + shift). Above that, a number is exact only if it can be
    // divided by 2 once more, and two neighbours never both can.
    let shift = (lo.magnitude | step).trailing_zeros();
    let Some(limit) = 1u128.checked_shl(precision + shift)
    else {
        return None;
    };
    if lo.negative
        && lo.magnitude > limit
        && let Some(next) = lo.first_above(lo, step)
        && !hi.is_below(next)
        && !exact(next.magnitude, precision)
    {
        return Some(next);
    }
    if hi.negative || hi.magnitude <= limit {
        return None;
    }
    let first = if lo.negative {
        IntValue::gte0(piece.residue())
    }
    else {
        lo
    };
    let value = first.first_above(IntValue::gte0(limit), step).unwrap();
    if !exact(value.magnitude, precision) {
        return Some(value);
    }
    if value.magnitude < hi.magnitude {
        return Some(IntValue::gte0(value.magnitude + step));
    }
    return None;
}

// The smallest integer of the piece that is not in `target`. All of them are
// known to be exact here. If a range contains a number, continue after the end
// of the range. A gap doesn't matter as long as no number of the piece is in
// it.
#[must_use]
const fn outside_piece(
    piece: IntPiece,
    target: &FloatSet<'_>,
) -> Option<IntValue> {
    let IntPiece {
        lo: mut next,
        hi: end,
        step,
    } = piece;
    let mut index = 0;
    while !end.is_below(next) {
        let bound = if next.magnitude == 0 {
            if !target.flags.pos_zero {
                return Some(next);
            }
            next
        }
        else {
            let mut value = next.magnitude as f64;
            if next.negative {
                value = -value;
            }
            let Some(last) = target.through(&mut index, value)
            else {
                return Some(next);
            };
            let upper = target.value(last);
            if next.negative {
                // The flags decide about zero, so stop at -1. Otherwise round
                // down: -2.5 becomes -3.
                if upper >= 0.0 {
                    IntValue::lte0(1)
                }
                else {
                    let whole = -upper as u128;
                    IntValue::lte0(whole + ((whole as f64) < -upper) as u128)
                }
            }
            else {
                IntValue::gte0(upper as u128)
            }
        };
        if !bound.is_below(end) {
            break;
        }
        next = next.first_above(bound, step).unwrap();
    }
    return None;
}

const fn from_table(
    mut table: int_within::Table<'_>,
    target: FloatSet<'_>,
) -> FloatVerdict {
    let mut index = 0;
    while let Some(value) = table.next_value() {
        let admitted = if value == 0 {
            target.flags.pos_zero
        }
        else {
            target.through(&mut index, value as f64).is_some()
        };
        if !admitted {
            return FloatVerdict::OutsideInt(IntValue::new(value as i128));
        }
    }
    return FloatVerdict::Proven;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum FloatVerdict {
    Proven,
    Narrowing,
    NoForm(&'static str),
    Inexact(IntValue),
    OutsideInt(IntValue),
    OutsideFloat(FloatKind, u64),
}

impl FloatVerdict {
    #[must_use]
    pub const fn is_proven(self) -> bool {
        return matches!(self, Self::Proven);
    }

    #[track_caller]
    pub const fn require(
        self,
        head: &str,
    ) {
        if !self.is_proven() {
            panic!("{}", self.message(head).as_str());
        }
    }

    #[must_use]
    pub const fn message(
        self,
        head: &str,
    ) -> Message {
        let mut message = Message::new();
        message.push(head);
        match self {
            Self::Proven => message.push("proven"),
            Self::Narrowing => {
                message.push("an `f64` to `f32` conversion rounds")
            }
            Self::NoForm(reason) => message.push(reason),
            Self::Inexact(value) => {
                message.push("value not exactly representable: ");
                message.push_value(value);
            }
            Self::OutsideInt(value) => {
                message.push("value outside the target domain: ");
                message.push_value(value);
            }
            Self::OutsideFloat(kind, bits) => {
                message.push("value outside the target domain: ");
                push_float(&mut message, kind, bits);
            }
        }
        return message;
    }
}

impl fmt::Display for FloatVerdict {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return f.write_str(self.message("").as_str());
    }
}

// Constants can't format floats yet. So write whole numbers and special values
// by hand, and any other float as `f32::from_bits(…)`, which is exact.
// FIXME: drop once floats can be formatted in constants.
const fn push_float(
    message: &mut Message,
    kind: FloatKind,
    bits: u64,
) {
    let value = kind.value(bits);
    if value.is_nan() {
        message.push("NaN");
    }
    else if value == 0.0 {
        message.push(if bits == 0 { "+0.0" } else { "-0.0" });
    }
    else if value.is_infinite() {
        message.push(if value < 0.0 { "-inf" } else { "+inf" });
    }
    else if value.abs() as u128 != u128::MAX
        && value.abs() as u128 as f64 == value.abs()
    {
        message.push_value(IntValue {
            negative: value < 0.0,
            magnitude: value.abs() as u128,
        });
        message.push(".0");
    }
    else {
        message.push(match kind {
            FloatKind::F32 => "f32::from_bits(",
            FloatKind::F64 => "f64::from_bits(",
        });
        message.push_value(IntValue::gte0(bits as u128));
        message.push(")");
    }
}
