//! Typekin expansions' interface for floating-point `Within`. It compares
//! only exact values. The macro can borrow local forms; constants in the
//! expansion read the source through its `Kin` impl.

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
/// #[typekin::float(domain = 0.0..=1000.0, friend = Within for Percent)]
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
/// The result is a [`SourceDomain`], an enum with `Int(…)` or `Float(…)`. The proof
/// then looks at which one it is and compares the values accordingly.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no numeric domain",
    label = "not an integer or float type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::integral]` or `#[typekin::float]`, or implement `typekin::proof::IntKin` or `FloatKin` for it",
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

// A safe, handwritten Kin impl may publish an arbitrary raw kind. Infer the
// actual one from its `raw` method without invoking it, even in a constant.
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

    /// Every signed or unsigned byte fits both i16 and either float kind.
    /// Return all admitted values for per-type const validation callbacks.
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

    /// Check the published kind against the return type of `Source::raw`.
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

    /// A conversion must be exact *before* the target can validate it.
    /// Trust in the published values is a separate question.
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

    /// Check the published set; trust in it is a separate question.
    pub const fn prove(
        &self,
        target: FloatSet<'_>,
    ) -> FloatVerdict {
        return match self {
            Self::Float(domain) => match domain.form() {
                Ok(form) => float_from_float(FloatSet::from_form(form), target),
                Err(reason) => {
                    // The validation is opaque, not the kind or flags.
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
                // For example, every i16 is exact in f32, even when a
                // callback is the only thing known about the source.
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

/// The borrowed counterpart of `FloatForm`, with the same invariants.
/// Neither zero nor NaN takes its membership from the intervals.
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

    // Ranks number the floats in order, so that a walk can step from one to
    // the next. Both zeros have rank 0; we skip it and check their flags
    // separately.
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

    // Last target rank covered from a nonzero value. The caller visits
    // increasing values, so no earlier interval need be examined again.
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

/// The first unaccepted source value, not a rounded target approximation.
/// NaN denotes the whole class; neither sign of zero stands for the other.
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
                // A hole in f64 need not contain a f32. Find the first
                // source value past this interval by exact comparisons,
                // never by rounding a f64 endpoint to f32.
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

/// Check exact representability first, even when an earlier exact value
/// fails the target's validation. Pieces may overlap, so the least such value
/// can be in any of them.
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

// Both formats have enough exponent bits for every u128 with a short
// enough significand. Zero also satisfies this inequality.
#[must_use]
const fn exact(
    magnitude: u128,
    precision: u32,
) -> bool {
    return magnitude.leading_zeros() + magnitude.trailing_zeros() + precision
        >= u128::BITS;
}

#[must_use]
const fn inexact(
    piece: IntPiece,
    precision: u32,
) -> Option<IntValue> {
    let IntPiece { lo, hi, step } = piece;
    if !exact(lo.magnitude, precision) {
        return Some(lo);
    }
    // Every member is divisible by 2^shift. Within ±2^(precision+shift)
    // all are exact. Outside, an exact member needs at least one more
    // factor of two, so its immediate neighbour cannot also have it.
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

// Cast only after the exactness proof. A whole accepted run can be skipped
// by jumping past the floor of its upper bound; a hole between successive
// members of the progression does not refute the proof.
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
                // Stop before zero even if the interval spans it. Round
                // negative fractions away from zero for the floor.
                if upper >= 0.0 {
                    IntValue::lt0(1)
                }
                else {
                    let whole = -upper as u128;
                    IntValue::lt0(whole + ((whole as f64) < -upper) as u128)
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

// `Display` for floats is not const. Spell special values and common
// integers directly, and give a lossless Rust expression for other values.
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
