//! Whether every value of one integer type fits another.
//!
//! This compares the ranges of the two types, or tries all 256 values of an
//! 8-bit type. For primitives, the macro runs the same code itself.

use crate::v1::internal::message::{
    fail_with_value,
    form_or_fail,
};
use crate::v1::{
    IntDomain,
    IntPiece,
    IntValue,
};

// -----------------------------------------------------------------------------
// Outside the range

/// The smallest number in `pieces` that is not in `min..=max`.
#[must_use]
const fn outside(
    pieces: &[IntPiece],
    min: IntValue,
    max: IntValue,
) -> Option<IntValue> {
    let mut least = None;
    let mut index = 0;
    while index < pieces.len() {
        let IntPiece { lo, hi, step } = pieces[index];
        if lo.is_below(min) {
            least = IntValue::lesser(least, lo);
        }
        else if max.is_below(hi) {
            let past = match lo.first_above(max, step) {
                Some(it) => it,
                None => hi,
            };
            least = IntValue::lesser(least, past);
        }
        index += 1;
    }
    return least;
}

// -----------------------------------------------------------------------------
// Subset check

/// The answer of [`subset`].
#[must_use]
pub enum Verdict {
    /// Every number is allowed.
    Proven,
    /// This number doesn't fit the raw type.
    Range(IntValue),
    /// This number fits the raw type, but it is not allowed.
    Domain(IntValue),
    /// Unknown: the proof would take this many steps, which is too many.
    Budget(u128),
}

/// The most steps a proof may take. The compiler starts to complain only far
/// above that (`long_running_const_eval`).
pub const WITHIN_BUDGET: u128 = 65_536;

/// Whether every number in `source` is in `min..=max` and in `target`. If not,
/// the answer names the smallest one that is not. `target` must be sorted by
/// `lo`.
pub const fn subset(
    source: &[IntPiece],
    target: &[IntPiece],
    min: IntValue,
    max: IntValue,
) -> Verdict {
    if let Some(it) = outside(source, min, max) {
        return Verdict::Range(it);
    }
    return covered(source, target, WITHIN_BUDGET);
}

/// Whether every number in `source` is in `target`, in at most `budget` steps.
pub(crate) const fn covered(
    source: &[IntPiece],
    target: &[IntPiece],
    budget: u128,
) -> Verdict {
    // Steps of 2 and 3 repeat together every 6. So two numbers that are 6 apart
    // fall on the same pieces of the target, until a piece ends.
    let mut period = 1;
    let mut index = 0;
    while index < target.len() {
        period = match lcm(period, target[index].step) {
            Some(it) => it,
            None => return Verdict::Budget(u128::MAX),
        };
        index += 1;
    }

    // So split each source piece into series whose numbers are that far apart,
    // and check each series on its own.
    let mut steps = 0u128;
    let mut index = 0;
    while index < source.len() {
        let Some(stride) = lcm(source[index].step, period)
        else {
            return Verdict::Budget(u128::MAX);
        };
        let walks = progressions(source[index], stride);
        let added = walks.checked_mul(target.len() as u128 + 1);
        steps = match added {
            Some(added) => steps.saturating_add(added),
            None => return Verdict::Budget(u128::MAX),
        };
        index += 1;
    }
    if steps > budget {
        return Verdict::Budget(steps);
    }

    let residues = residues(target);
    let mut least = None;
    let mut index = 0;
    while index < source.len() {
        let piece = source[index];
        let stride = lcm(piece.step, period).unwrap();
        let walks = progressions(piece, stride);
        let mut offset = 0;
        while offset < walks {
            let walked =
                walk(piece, offset * piece.step, stride, target, &residues);
            if let Some(point) = walked {
                least = IntValue::lesser(least, point);
            }
            offset += 1;
        }
        index += 1;
    }
    return match least {
        Some(it) => Verdict::Domain(it),
        None => Verdict::Proven,
    };
}

/// How many series `piece` splits into if the numbers of each are `stride`
/// apart. There are never more series than numbers.
#[must_use]
const fn progressions(
    piece: IntPiece,
    stride: u128,
) -> u128 {
    let all = stride / piece.step;
    return match piece.lo.distance_to(piece.hi) {
        Some(gap) if gap / piece.step < all => gap / piece.step + 1,
        _ => all,
    };
}

/// The most pieces that typekin publishes for one type.
const CACHED: usize = 256;

/// The rest that each piece leaves when divided by its step, calculated only
/// once. Only a handwritten type can have more pieces than fit here.
#[must_use]
const fn residues(pieces: &[IntPiece]) -> [u128; CACHED] {
    let mut residues = [0; CACHED];
    let mut index = 0;
    while index < pieces.len() && index < CACHED {
        residues[index] = pieces[index].residue();
        index += 1;
    }
    return residues;
}

/// The first number of the series `lo + offset`, `lo + offset + stride`, … that
/// is in none of the `target` pieces.
///
/// Between its ends, a target piece contains either every number of the series
/// or none. The rest after dividing by its step shows which. The pieces are
/// sorted, so the search only ever moves forward.
#[must_use]
const fn walk(
    piece: IntPiece,
    offset: u128,
    stride: u128,
    target: &[IntPiece],
    residues: &[u128; CACHED],
) -> Option<IntValue> {
    let mut point = match piece.lo.checked_add(offset) {
        Some(it) => it,
        None => return None,
    };
    if piece.hi.is_below(point) {
        return None;
    }
    // The rest of the series for the last step seen. Most pieces have the same
    // step, so this is rarely calculated again.
    let (mut step, mut met) = (1, 0);
    let mut index = 0;
    loop {
        while index < target.len() {
            if target[index].step != step {
                step = target[index].step;
                met = point.residue(step);
            }
            let residue = if index < CACHED {
                residues[index]
            }
            else {
                target[index].residue()
            };
            if residue == met && !target[index].hi.is_below(point) {
                break;
            }
            index += 1;
        }
        if index == target.len() || point.is_below(target[index].lo) {
            return Some(point);
        }

        // This piece contains the series up to its end, so jump past it. If the
        // way there is too long to calculate, report the number as missing. If
        // the jump goes above `u128::MAX`, there is nothing left to check.
        let gap = match point.distance_to(target[index].hi) {
            Some(it) => it,
            None => {
                return Some(point);
            }
        };
        point = match point.step_past(gap, stride) {
            Some(it) => it,
            None => {
                return None;
            }
        };
        if piece.hi.is_below(point) {
            return None;
        }
    }
}

/// The least common multiple, or `None` if it is above `u128::MAX`.
#[must_use]
const fn lcm(
    left: u128,
    right: u128,
) -> Option<u128> {
    if left == right || right == 1 {
        return Some(left);
    }
    return (left / gcd(left, right)).checked_mul(right);
}

/// The greatest common divisor.
#[must_use]
pub const fn gcd(
    left: u128,
    right: u128,
) -> u128 {
    let (mut left, mut right) = (left, right);
    while right != 0 {
        let rest = left % right;
        left = right;
        right = rest;
    }
    return left;
}

// -----------------------------------------------------------------------------
// Integer domains

/// A primitive integer type: `i16` is signed with 16 bits.
#[derive(Clone, Copy)]
pub struct RawInt {
    pub(crate) signed: bool,

    pub(crate) bits: u32,
}

impl RawInt {
    // Functions, so that generated code doesn't name the field `bits`. It
    // would clash with its own variables of that name.

    /// The signed type with this many bits: `i16` for 16.
    #[must_use]
    pub const fn of_signed(bits: u32) -> Self {
        return Self { signed: true, bits };
    }

    /// The unsigned type with this many bits: `u16` for 16.
    #[must_use]
    pub const fn of_unsigned(bits: u32) -> Self {
        return Self {
            signed: false,
            bits,
        };
    }

    /// The smallest and the largest value of the type. Also for a number of
    /// bits that no primitive has, from 1 to 128.
    #[must_use]
    pub(crate) const fn bounds(self) -> (IntValue, IntValue) {
        let ones = u128::MAX >> (u128::BITS - self.bits);
        if self.signed {
            let max = ones >> 1;
            return (IntValue::lte0(max + 1), IntValue::gte0(max));
        }
        return (IntValue::gte0(0), IntValue::gte0(ones));
    }
}

/// Stops the build unless every value of `source` is valid for the target, as
/// `Within` requires.
pub const fn int_from_int<T>(
    source: &IntDomain<T>,
    raw: RawInt,
    target: Result<&[IntPiece], &str>,
    (range, domain, cannot, budget): (&str, &str, &str, &str),
) {
    let source = form_or_fail(source.form(), cannot);
    let target = form_or_fail(target, cannot);
    let (min, max) = raw.bounds();
    match subset(source.pieces(), target, min, max) {
        Verdict::Proven => {}
        Verdict::Range(it) => fail_with_value(range, it),
        Verdict::Domain(it) => fail_with_value(domain, it),
        Verdict::Budget(needed) => {
            fail_with_value(budget, IntValue::gte0(needed))
        }
    }
}

/// Whether every value of `source` is valid for the target. `false` can also
/// mean that this is unknown.
#[must_use]
pub const fn int_implies<T>(
    source: &IntDomain<T>,
    raw: RawInt,
    target: &[IntPiece],
) -> bool {
    let Ok(form) = source.form()
    else {
        return false;
    };
    let (min, max) = raw.bounds();
    return matches!(subset(form.pieces(), target, min, max), Verdict::Proven);
}

/// Stops the build unless every value of `source` fits the target's raw type.
pub const fn int_fits<T>(
    source: &IntDomain<T>,
    raw: RawInt,
    (range, cannot): (&str, &str),
) {
    let (min, max) = raw.bounds();
    let all = IntPiece::full(source.signed(), source.bits());
    if outside(all, min, max).is_none() {
        return;
    }
    let form = form_or_fail(source.form(), cannot);
    if let Some(value) = outside(form.pieces(), min, max) {
        fail_with_value(range, value);
    }
}

/// Stops the build unless every value fits into `width` bits, which is what a
/// packed record gives the field. For example, 16 doesn't fit into 4 bits.
pub const fn assert_window<T>(
    domain: &IntDomain<T>,
    width: u32,
    (head, wide, cannot): (&str, &str, &str),
) {
    if domain.bits() < width {
        fail_with_value(wide, IntValue::gte0(domain.bits() as u128));
    }
    if domain.bits() == width {
        return;
    }

    let window = RawInt {
        signed: domain.signed(),
        bits: width,
    };
    // The table is exact, so use it if there is one. It stops the build at the
    // first value that doesn't fit.
    if let Some(mut values) = table(domain, window, Some(head)) {
        while values.next_value().is_some() {}
        return;
    }
    let form = form_or_fail(domain.form(), cannot);
    let (min, max) = window.bounds();
    if let Some(value) = outside(form.pieces(), min, max) {
        fail_with_value(head, value);
    }
}

/// Whether the type can never hold zero. A packed record with such a field is
/// never zero either.
#[must_use]
pub const fn excludes_zero<T>(domain: &IntDomain<T>) -> bool {
    if let Some(table) = domain.table() {
        return !table[if domain.signed() { 128 } else { 0 }];
    }
    let Ok(form) = domain.form()
    else {
        return false;
    };
    let mut index = 0;
    while index < form.pieces().len() {
        if form.pieces()[index].contains(IntValue::new(0)) {
            return false;
        }
        index += 1;
    }
    return true;
}

/// Goes through the values that an 8-bit type can hold. The generated code uses
/// it to run the target's own functions on each of them.
// FIXME: implement `Iterator` in place of `next_value` once constants can
// iterate.
pub struct Table<'a> {
    valid: &'static [bool; 256],
    offset: i16,
    index: usize,
    min: IntValue,
    max: IntValue,
    loss: Option<&'a str>,
}

/// Starts with the smallest value. `None` if `source` has no table. `loss`
/// begins the error message for a value that doesn't fit the target's raw type.
/// If it is `None`, every value fits.
#[must_use]
pub const fn table<'a, T>(
    source: &IntDomain<T>,
    raw: RawInt,
    loss: Option<&'a str>,
) -> Option<Table<'a>> {
    let Some(valid) = source.table()
    else {
        return None;
    };
    let (min, max) = raw.bounds();
    return Some(Table {
        valid,
        offset: if source.signed() { 128 } else { 0 },
        index: 0,
        min,
        max,
        loss,
    });
}

impl Table<'_> {
    /// The next value, or `None` after the last one. Stops the build if it
    /// doesn't fit the target's raw type.
    pub const fn next_value(&mut self) -> Option<i16> {
        while self.index < self.valid.len() {
            let index = self.index;
            self.index += 1;
            if !self.valid[index] {
                continue;
            }
            let raw = index as i16 - self.offset;
            let point = IntValue::new(raw as i128);
            if !(point.is_below(self.min) || self.max.is_below(point)) {
                return Some(raw);
            }
            if let Some(head) = self.loss {
                fail_with_value(head, point);
            }
        }
        return None;
    }
}

/// Stops the build if the target rejects `raw`.
pub const fn table_check(
    raw: i16,
    valid: bool,
    head: &str,
) {
    if !valid {
        fail_with_value(head, IntValue::new(raw as i128));
    }
}
