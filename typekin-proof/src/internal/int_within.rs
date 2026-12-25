//! Whether one integer domain fits into another: by the pieces of their forms,
//! or value by value over the table of an 8-bit type. The macro runs the same
//! check for primitive sources, before it writes code for typekin types.

use crate::internal::message::{
    fail_with_reason,
    fail_with_value,
};
use crate::{
    IntDomain,
    IntPiece,
    IntValue,
};

// -----------------------------------------------------------------------------
// Outside the range

/// The least member of `pieces` outside `min..=max`. Piece ends are
/// members: a piece starting below `min` starts with one, and a piece
/// ending above `max` holds a first member past it.
#[must_use]
pub const fn outside(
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

/// The verdict of `subset`.
#[must_use]
pub enum Verdict {
    Proven,
    /// A source member outside the target's raw range.
    Range(IntValue),
    /// A source member inside the raw range but outside the target's form.
    Domain(IntValue),
    /// The walk would take this many steps, above the budget.
    Budget(u128),
}

/// The steps the walk may take: far below `long_running_const_eval`.
pub const WITHIN_BUDGET: u128 = 65_536;

/// Whether every member of `source` lies in `min..=max` and in
/// `target`; a counterexample is the least member that does not. The pieces
/// of `target` are sorted by `lo`.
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

/// [`subset`] without a range, in at most `budget` steps.
pub(crate) const fn covered(
    source: &[IntPiece],
    target: &[IntPiece],
    budget: u128,
) -> Verdict {
    // Moving by a common multiple of the target's steps never changes which
    // of its pieces meet a point.
    let mut period = 1;
    let mut index = 0;
    while index < target.len() {
        period = match lcm(period, target[index].step) {
            Some(it) => it,
            None => return Verdict::Budget(u128::MAX),
        };
        index += 1;
    }

    // Each source piece therefore splits into progressions of the common
    // multiple of that period and its own step, one walk each.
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

/// How many progressions of `stride`, a multiple of its step, `piece` splits
/// into: no more than it has members.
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

/// The most pieces typekin publishes in a form.
const CACHED: usize = 256;

/// The residue of each piece, computed once per proof: every walk compares
/// with them. Only a longer handwritten form has pieces beyond.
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

/// The first member of `piece` among `lo + offset, lo + offset + stride, …`
/// that no target piece covers. A target piece meets all of these points or
/// none, by its residue. Those that meet them are in ascending order, so the
/// walk never goes back.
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
    // The points' residue by the step of the last piece looked at, which
    // most pieces share.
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

        // The piece covers every point up to its end; jump past it. A gap
        // too large to measure is reported as uncovered, and a jump beyond
        // `u128::MAX` lands beyond every value of any type, so beyond `hi`.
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

/// The least common multiple; `None` above `u128::MAX`.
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

#[must_use]
const fn bounds((signed, bits): (bool, u32)) -> (IntValue, IntValue) {
    let IntPiece { lo, hi, .. } = IntPiece::full(signed, bits)[0];
    return (lo, hi);
}

/// A form proof of `Within`: every value the source publishes lies in the
/// set the target accepts.
pub const fn int_from_int<T>(
    source: &IntDomain<T>,
    raw: (bool, u32),
    target: Result<&[IntPiece], &str>,
    (range, domain, cannot, budget): (&str, &str, &str, &str),
) {
    let source_form = match source.form() {
        Ok(form) => form,
        Err(reason) => fail_with_reason(cannot, reason),
    };
    let target = match target {
        Ok(form) => form,
        Err(reason) => fail_with_reason(cannot, reason),
    };
    let (min, max) = bounds(raw);
    match subset(source_form.pieces(), target, min, max) {
        Verdict::Proven => {}
        Verdict::Range(it) => fail_with_value(range, it),
        Verdict::Domain(it) => fail_with_value(domain, it),
        Verdict::Budget(needed) => {
            fail_with_value(budget, IntValue::gte0(needed))
        }
    }
}

/// Prove that the published values fit a packed field's window, the bits
/// the record gives it: a 4-bit field must never hold 16. The check
/// applies even to unvouched data; only a vouched field may skip masking
/// and validation when the record is built.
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

    // The window is narrower than the raw type, so even the unsigned
    // upper bound fits without shifting by 128.
    let (min, max) = if domain.signed() {
        let half = 1i128 << (width - 1);
        (IntValue::new(-half), IntValue::new(half - 1))
    }
    else {
        (IntValue::new(0), IntValue::gte0((1u128 << width) - 1))
    };
    // The exact table takes precedence over a conservative hull.
    if let Some(table) = domain.table() {
        let bias = if domain.signed() { 128 } else { 0 };
        let mut index = 0;
        while index < table.len() {
            if table[index] {
                let value = IntValue::new(index as i128 - bias);
                if value.is_below(min) || max.is_below(value) {
                    fail_with_value(head, value);
                }
            }
            index += 1;
        }
        return;
    }
    let form = match domain.form() {
        Ok(form) => form,
        Err(reason) => fail_with_reason(cannot, reason),
    };
    if let Some(value) = outside(form.pieces(), min, max) {
        fail_with_value(head, value);
    }
}

/// Whether this field alone proves that the packed record is never zero,
/// because the field never is. Unlike the fit check, an unvouched field
/// cannot prove it: a wrong answer would put zero in a `NonZero`.
#[must_use]
pub const fn vouches_non_zero<T>(domain: &IntDomain<T>) -> bool {
    if !domain.is_vouched() {
        return false;
    }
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

/// The table tier of `Within` and `typekin` friends. The caller supplies
/// only the validation, which can call per-type `const fn`s.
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

/// `loss` names a failed exact conversion. Without it, skip out-of-range
/// values: a `Make` friend rejects those before running any checks.
#[must_use]
pub const fn table<'a, T>(
    source: &IntDomain<T>,
    raw: (bool, u32),
    loss: Option<&'a str>,
) -> Option<Table<'a>> {
    let Some(valid) = source.table()
    else {
        return None;
    };
    let (min, max) = bounds(raw);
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
    /// The next admitted value that fits, before narrowing to the target.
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
pub const fn table_check(
    raw: i16,
    valid: bool,
    head: &str,
) {
    if !valid {
        fail_with_value(head, IntValue::new(raw as i128));
    }
}

/// Which checks of a `typekin` friend its form implies. Opaque checks
/// (including callbacks) stay false. For comparisons and arithmetic the
/// cast itself must be exact, even when no checks can be skipped.
pub const fn int_implied<T>(
    source: &IntDomain<T>,
    raw: (bool, u32),
    exact: Option<(&str, &str, &str)>,
    checks: &[(usize, &[IntPiece])],
    implied: &mut [bool],
) {
    let (min, max) = bounds(raw);
    let form = match source.form() {
        Ok(form) => form,
        Err(reason) => {
            if let Some((_, cannot, _)) = exact {
                let all = IntPiece::full(source.signed(), source.bits());
                if outside(all, min, max).is_some() {
                    fail_with_reason(cannot, reason);
                }
            }
            return;
        }
    };
    let form = form.pieces();
    if let Some((lossy, _, budget)) = exact {
        match subset(form, IntPiece::full(raw.0, raw.1), min, max) {
            Verdict::Range(it) => fail_with_value(lossy, it),
            Verdict::Budget(needed) => {
                fail_with_value(budget, IntValue::gte0(needed))
            }
            Verdict::Proven | Verdict::Domain(..) => {}
        }
    }
    let mut i = 0;
    while i < checks.len() {
        let (index, target) = checks[i];
        implied[index] =
            matches!(subset(form, target, min, max), Verdict::Proven);
        i += 1;
    }
}
