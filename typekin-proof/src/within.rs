//! The integer subset and closure checks for typekin expansions. The macro
//! also checks primitive sources here before emitting code for typekin types.

use crate::IntDomain;
pub use crate::implied::{
    float_from_float,
    float_from_int,
};

/// An integer in sign and magnitude, so that one type covers every primitive
/// integer, from `i128::MIN` to `u128::MAX`. Zero is never negative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntValue {
    /// Whether the integer is below zero.
    pub negative: bool,
    /// Its distance from zero.
    pub magnitude: u128,
}

impl IntValue {
    #[must_use]
    pub const fn new(value: i128) -> Self {
        return Self {
            negative: value < 0,
            magnitude: value.unsigned_abs(),
        };
    }

    /// An integer of at least zero, which may exceed `i128::MAX`.
    #[must_use]
    pub const fn gte0(magnitude: u128) -> Self {
        return Self {
            negative: false,
            magnitude,
        };
    }

    /// `-magnitude`, for a positive magnitude: zero is never negative.
    pub(crate) const fn lt0(magnitude: u128) -> Self {
        assert!(magnitude != 0, "typekin negative integer zero");
        return Self {
            negative: true,
            magnitude,
        };
    }

    /// What the integer leaves when divided by `step`, never negative: `-1`
    /// leaves `2` with step `3`.
    pub(crate) const fn residue(
        self,
        step: u128,
    ) -> u128 {
        let rest = self.magnitude % step;
        if self.negative && rest != 0 {
            return step - rest;
        }
        return rest;
    }
}

/// The integers `lo, lo + step, …, hi`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntPiece {
    /// The least member.
    pub lo: IntValue,
    /// The greatest member.
    pub hi: IntValue,
    /// The distance between neighbouring members, at least 1.
    pub step: u128,
}

impl IntPiece {
    /// Every integer in `lo..=hi`. Only a `u128` type holds values above
    /// `i128::MAX`, for which there is [`gte0`](Self::gte0).
    #[must_use]
    pub const fn new(
        lo: i128,
        hi: i128,
    ) -> Self {
        return Self {
            lo: IntValue::new(lo),
            hi: IntValue::new(hi),
            step: 1,
        };
    }

    /// Every integer in `lo..=hi`, both at least zero, which may exceed
    /// `i128::MAX`.
    #[must_use]
    pub const fn gte0(
        lo: u128,
        hi: u128,
    ) -> Self {
        return Self {
            lo: IntValue::gte0(lo),
            hi: IntValue::gte0(hi),
            step: 1,
        };
    }

    /// Only every `step`-th integer from `lo`. The step must lead to `hi`.
    #[must_use]
    pub const fn with_step(
        mut self,
        step: u128,
    ) -> Self {
        self.step = step;
        return self;
    }

    /// What every member leaves when divided by the step, never negative:
    /// `-1` leaves `2` with step `3`. With step 1 it is always 0.
    #[must_use]
    pub const fn residue(self) -> u128 {
        return self.lo.residue(self.step);
    }

    /// Whether `value` is a member.
    pub(crate) const fn contains(
        self,
        value: IntValue,
    ) -> bool {
        if less(self.hi, value) {
            return false;
        }
        return match gap(self.lo, value) {
            Some(gap) => gap % self.step == 0,
            None => false,
        };
    }
}

/// A counterexample of an enumeration proof.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Counterexample {
    /// The left operand.
    pub lhs: IntValue,
    /// The right operand; `None` for a unary operation.
    pub rhs: Option<IntValue>,
    /// The result validation rejects.
    pub result: IntValue,
}

// -----------------------------------------------------------------------------
// Messages

/// A message built without `format!`, which constants cannot call. A proof
/// panics with it; the macro reports it as a compile error.
pub struct Message {
    bytes: [u8; 512],
    len: usize,
}

impl Default for Message {
    fn default() -> Self {
        return Self::new();
    }
}

impl Message {
    pub const fn new() -> Self {
        return Self {
            bytes: [0; 512],
            len: 0,
        };
    }

    /// Appends `text`, dropping the characters that do not fit.
    pub const fn push(
        &mut self,
        text: &str,
    ) {
        let bytes = text.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            let lead = bytes[index];
            let width = if lead < 0x80 {
                1
            }
            else if lead >= 0xf0 {
                4
            }
            else if lead >= 0xe0 {
                3
            }
            else {
                2
            };
            if self.len + width > self.bytes.len() {
                return;
            }
            let mut offset = 0;
            while offset < width {
                self.bytes[self.len] = bytes[index + offset];
                self.len += 1;
                offset += 1;
            }
            index += width;
        }
    }

    /// Appends `value` in decimal.
    pub const fn push_value(
        &mut self,
        value: IntValue,
    ) {
        if value.negative {
            self.push("-");
        }
        let mut digits = [0u8; 39];
        let mut count = 0;
        let mut rest = value.magnitude;
        loop {
            digits[count] = b'0' + (rest % 10) as u8;
            count += 1;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        while count > 0 && self.len < self.bytes.len() {
            count -= 1;
            self.bytes[self.len] = digits[count];
            self.len += 1;
        }
    }

    pub const fn as_str(&self) -> &str {
        let (text, _) = self.bytes.split_at(self.len);
        return match core::str::from_utf8(text) {
            Ok(it) => it,
            Err(_) => "",
        };
    }
}

/// Fails the proof with `head`, then the value that does not fit.
pub const fn fail_with_value(
    head: &str,
    value: IntValue,
) -> ! {
    let mut message = Message::new();
    message.push(head);
    message.push_value(value);
    panic!("{}", message.as_str());
}

/// Fails the proof with `head`, then the operation and its rejected result.
/// `shape` is the text before, between, and after the operands; a unary
/// operation has nothing between.
pub const fn fail_with_counterexample(
    head: &str,
    shape: (&str, &str, &str),
    counterexample: Counterexample,
) -> ! {
    let (before, between, after) = shape;
    let Counterexample { lhs, rhs, result } = counterexample;
    let mut message = Message::new();
    message.push(head);
    message.push(before);
    message.push_value(lhs);
    if let Some(rhs) = rhs {
        message.push(between);
        message.push_value(rhs);
    }
    message.push(after);
    message.push(" = ");
    message.push_value(result);
    panic!("{}", message.as_str());
}

/// Fails the proof with `head`, then why it could not run.
pub const fn fail_with_reason(
    head: &str,
    reason: &str,
) -> ! {
    let mut message = Message::new();
    message.push(head);
    message.push(reason);
    panic!("{}", message.as_str());
}

// -----------------------------------------------------------------------------
// Outside the range

/// The least member of `pieces` outside `min..=max`. Piece ends are
/// members: a piece starting below `min` starts with one, and a piece
/// ending above `max` holds a first member past it.
pub const fn outside(
    pieces: &[IntPiece],
    min: IntValue,
    max: IntValue,
) -> Option<IntValue> {
    let mut least = None;
    let mut index = 0;
    while index < pieces.len() {
        let IntPiece { lo, hi, step } = pieces[index];
        if less(lo, min) {
            least = lesser(least, lo);
        }
        else if less(max, hi) {
            let past = match after(lo, max, step) {
                Some(it) => it,
                None => hi,
            };
            least = lesser(least, past);
        }
        index += 1;
    }
    return least;
}

/// The least of `start, start + step, …` above `bound`; `None`
/// beyond `u128::MAX`.
pub(crate) const fn after(
    start: IntValue,
    bound: IntValue,
    step: u128,
) -> Option<IntValue> {
    if less(bound, start) {
        return Some(start);
    }
    return match gap(start, bound) {
        Some(gap) => jump(start, gap, step),
        None => None,
    };
}

/// The least of `start + step, start + 2 * step, …` above
/// `start + gap`; `None` beyond `u128::MAX`.
const fn jump(
    start: IntValue,
    gap: u128,
    step: u128,
) -> Option<IntValue> {
    let jumps = match (gap / step).checked_add(1) {
        Some(it) => it,
        None => return None,
    };
    return match jumps.checked_mul(step) {
        Some(jump) => add(start, jump),
        None => None,
    };
}

/// The lesser of `least`, if any, and `value`.
pub(crate) const fn lesser(
    least: Option<IntValue>,
    value: IntValue,
) -> Option<IntValue> {
    return match least {
        Some(it) if !less(value, it) => Some(it),
        _ => Some(value),
    };
}

/// `left < right`.
pub(crate) const fn less(
    left: IntValue,
    right: IntValue,
) -> bool {
    return match (left.negative, right.negative) {
        (true, false) => true,
        (false, true) => false,
        (false, false) => left.magnitude < right.magnitude,
        (true, true) => left.magnitude > right.magnitude,
    };
}

/// `value + delta`; `None` above `u128::MAX`.
const fn add(
    value: IntValue,
    delta: u128,
) -> Option<IntValue> {
    if !value.negative {
        return match value.magnitude.checked_add(delta) {
            Some(it) => Some(IntValue::gte0(it)),
            None => None,
        };
    }
    if delta >= value.magnitude {
        return Some(IntValue::gte0(delta - value.magnitude));
    }
    return Some(IntValue::lt0(value.magnitude - delta));
}

/// `hi - lo` for `lo <= hi`; `None` otherwise or above `u128::MAX`.
const fn gap(
    lo: IntValue,
    hi: IntValue,
) -> Option<u128> {
    return match (lo.negative, hi.negative) {
        (false, false) => hi.magnitude.checked_sub(lo.magnitude),
        (true, true) => lo.magnitude.checked_sub(hi.magnitude),
        (true, false) => lo.magnitude.checked_add(hi.magnitude),
        (false, true) => None,
    };
}

// -----------------------------------------------------------------------------
// Subset check

/// The verdict of `subset`.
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
                least = lesser(least, point);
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
const fn progressions(
    piece: IntPiece,
    stride: u128,
) -> u128 {
    let all = stride / piece.step;
    return match gap(piece.lo, piece.hi) {
        Some(gap) if gap / piece.step < all => gap / piece.step + 1,
        _ => all,
    };
}

/// The most pieces typekin publishes in a form.
const CACHED: usize = 256;

/// The residue of each piece, computed once per proof: every walk compares
/// with them. Only a longer handwritten form has pieces beyond.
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
const fn walk(
    piece: IntPiece,
    offset: u128,
    stride: u128,
    target: &[IntPiece],
    residues: &[u128; CACHED],
) -> Option<IntValue> {
    let mut point = match add(piece.lo, offset) {
        Some(it) => it,
        None => return None,
    };
    if less(piece.hi, point) {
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
            if residue == met && !less(target[index].hi, point) {
                break;
            }
            index += 1;
        }
        if index == target.len() || less(point, target[index].lo) {
            return Some(point);
        }

        // The piece covers every point up to its end; jump past it. A gap
        // too large to measure is reported as uncovered, and a jump beyond
        // `u128::MAX` lands beyond every value of any type, so beyond `hi`.
        let gap = match gap(point, target[index].hi) {
            Some(it) => it,
            None => {
                return Some(point);
            }
        };
        point = match jump(point, gap, stride) {
            Some(it) => it,
            None => {
                return None;
            }
        };
        if less(piece.hi, point) {
            return None;
        }
    }
}

/// The least common multiple; `None` above `u128::MAX`.
const fn lcm(
    left: u128,
    right: u128,
) -> Option<u128> {
    if left == right || right == 1 {
        return Some(left);
    }
    return (left / gcd(left, right)).checked_mul(right);
}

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

/// The raw type's single interval, including both ends of `i128`/`u128`.
const fn full((signed, bits): (bool, u32)) -> &'static [IntPiece] {
    return IntDomain::<()>::new(signed, bits).form().unwrap().pieces();
}

const fn bounds(raw: (bool, u32)) -> (IntValue, IntValue) {
    let IntPiece { lo, hi, .. } = full(raw)[0];
    return (lo, hi);
}

/// A form proof of `Within` against the target's accepted set. The source
/// publishes the API set instead; in particular, `refine` never shrinks it.
pub const fn int_from_int<T>(
    source: &IntDomain<T>,
    raw: (bool, u32),
    target: Result<&[IntPiece], &str>,
    (range, domain, cannot, budget): (&str, &str, &str, &str),
) {
    let Some(source_form) = source.form()
    else {
        fail_with_reason(cannot, source.no_form());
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

/// The table tier of `Within` and `typekin` friends. The caller supplies
/// only the validation, which can call per-type `const fn`s.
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
            if !(less(point, self.min) || less(self.max, point)) {
                return Some(raw);
            }
            if let Some(head) = self.loss {
                fail_with_value(head, point);
            }
        }
        return None;
    }
}

/// Check the target's validation on a value yielded by the table tier.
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
    let Some(form) = source.form()
    else {
        if let Some((_, cannot, _)) = exact {
            let all = full((source.signed(), source.bits()));
            if outside(all, min, max).is_some() {
                fail_with_reason(cannot, source.no_form());
            }
        }
        return;
    };
    let form = form.pieces();
    if let Some((lossy, _, budget)) = exact {
        match subset(form, full(raw), min, max) {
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

// -----------------------------------------------------------------------------
// Closure by enumeration

/// An integer operation a closure proof checks: by the macro's interval
/// proofs, and by enumeration over an 8-bit table (`prove_closed`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    DivEuclid,
    RemEuclid,
    BitAnd,
    BitOr,
    BitXor,
    /// Any shift amount: `>>`, `checked_shr`, `wrapping_shr`, `strict_shr`,
    /// `overflowing_shr`. Amounts of at least the width yield nothing, or
    /// wrap under `Wrapping`.
    Shr,
    /// Amounts of at least the width give 0 (non-negative) or -1
    /// (negative).
    UnboundedShr,
    /// Any shift amount: `<<`, `checked_shl`, `wrapping_shl`, `strict_shl`,
    /// `overflowing_shl`. Amounts of at least the width yield nothing, or
    /// wrap under `Wrapping`; bits shifted past the width are lost.
    Shl,
    /// Amounts of at least the width give 0.
    UnboundedShl,
    Neg,
    Not,
    Abs,
    /// Signed rounds towards zero, unsigned down.
    Midpoint,
    Isqrt,
}

/// What an operation yields where its exact result does not fit the type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Policy {
    /// No value (panic or `None`). Also: division and remainder by zero,
    /// signed `MIN / -1`, `MIN % -1` and `MIN.rem_euclid(-1)`, `isqrt` of a
    /// negative, `abs` and `neg` of `MIN`, shift amounts of at least the
    /// width.
    Checked,
    /// The result modulo `2^BITS` (`wrapping_*`, and plain operators, which
    /// may wrap in release). Division by zero still yields no value;
    /// `MIN / -1` is `MIN`, `MIN % -1` is 0; shift amounts are masked.
    Wrapping,
    /// The nearest bound of the type (`saturating_*`). Division by zero
    /// yields no value. Shifts behave as under `Checked`.
    Saturating,
}

/// The right operands a closure proof takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    /// Every valid value: another value of the type.
    Valid,
    /// Every value of the type: its primitive, or a friend.
    Every,
    /// Every shift amount (any non-negative amount); only for shifts.
    Amount,
    /// None: a unary operation (`Neg`, `Not`, `Abs`, `Isqrt`).
    Unary,
}

/// A `prove` entry over a `u8`- or `i8`-backed type's own validation table.
pub const fn prove_closed<T>(
    source: &IntDomain<T>,
    op: IntOp,
    policy: Policy,
    operand: Operand,
    head: &str,
    shape: (&str, &str, &str),
) {
    let Some(table) = source.table()
    else {
        panic!("typekin closure enumeration violated");
    };
    if let Some(counterexample) =
        closed(table, source.signed(), op, policy, operand)
    {
        fail_with_counterexample(head, shape, counterexample);
    }
}

/// The first operand pair of an 8-bit type whose result `valid` rejects,
/// where `valid[i]` says whether the raw value `i` (unsigned) or `i - 128`
/// (signed) is valid, as `IntDomain::table` publishes it. The left operand
/// ranges over the valid values, the right one over `operand`'s; a pair
/// without a result (a zero divisor, overflow under `Checked`) is no
/// counterexample.
/// `None` proves every result of valid operands valid.
pub const fn closed(
    valid: &[bool; 256],
    signed: bool,
    op: IntOp,
    policy: Policy,
    operand: Operand,
) -> Option<Counterexample> {
    let offset: i32 = if signed { 128 } else { 0 };
    // The right operands, once. An amount of 8 stands for every amount of
    // at least the width.
    let mut rights = [0; 256];
    let mut count = 0;
    let mut right: i32 = 0;
    while right < 256 {
        let taken = match operand {
            Operand::Valid => valid[right as usize],
            Operand::Every => true,
            Operand::Amount => right <= 8,
            Operand::Unary => right == 0,
        };
        if taken {
            rights[count] = match operand {
                Operand::Valid | Operand::Every => right - offset,
                _ => right,
            };
            count += 1;
        }
        right += 1;
    }
    let (rights, _) = rights.split_at(count);

    let mut left: i32 = 0;
    while left < 256 {
        if valid[left as usize] {
            let lhs = left - offset;
            if let Some((rhs, result)) =
                row(&op, &policy, signed, lhs, rights, valid)
            {
                let rhs = match operand {
                    Operand::Unary => None,
                    _ => Some(IntValue::new(rhs as i128)),
                };
                return Some(Counterexample {
                    lhs: IntValue::new(lhs as i128),
                    rhs,
                    result: IntValue::new(result as i128),
                });
            }
        }
        left += 1;
    }
    return None;
}

/// The first of `rights` for which `op` of the 8-bit value `lhs` under
/// `policy` yields a result `valid` rejects, and that result. A right
/// operand is a shift amount, at least 0, for shifts, and ignored for unary
/// operations. Each result is computed exactly in `i32`, then settled by the
/// policy where it leaves the type.
pub const fn row(
    op: &IntOp,
    policy: &Policy,
    signed: bool,
    lhs: i32,
    rights: &[i32],
    valid: &[bool; 256],
) -> Option<(i32, i32)> {
    let (min, max, offset): (i32, i32, i32) = if signed {
        (-128, 127, 128)
    }
    else {
        (0, 255, 0)
    };
    // Checked arithmetic also has no `MIN % -1` or `MIN.rem_euclid(-1)`.
    let no_remainder = signed
        && lhs == min
        && matches!(
            (op, policy),
            (IntOp::Rem | IntOp::RemEuclid, Policy::Checked,)
        );
    let mut index = 0;
    while index < rights.len() {
        let rhs = rights[index];
        index += 1;
        let exact = match op {
            IntOp::Add => lhs + rhs,
            IntOp::Sub => lhs - rhs,
            IntOp::Mul => lhs * rhs,
            IntOp::Div | IntOp::Rem | IntOp::DivEuclid | IntOp::RemEuclid
                if rhs == 0 =>
            {
                continue;
            }
            IntOp::Rem | IntOp::RemEuclid if no_remainder && rhs == -1 => {
                continue;
            }
            IntOp::Div => lhs / rhs,
            IntOp::Rem => lhs % rhs,
            IntOp::DivEuclid => lhs.div_euclid(rhs),
            IntOp::RemEuclid => lhs.rem_euclid(rhs),
            // Values of the type stay in it: sign extension commutes with
            // the bit operations.
            IntOp::BitAnd => lhs & rhs,
            IntOp::BitOr => lhs | rhs,
            IntOp::BitXor => lhs ^ rhs,
            // `!x` is `-x - 1` for a signed `x`, `255 - x` for an unsigned
            // one.
            IntOp::Not => {
                if signed {
                    !lhs
                }
                else {
                    255 - lhs
                }
            }
            IntOp::Shr
            | IntOp::UnboundedShr
            | IntOp::Shl
            | IntOp::UnboundedShl => {
                match shift(op, policy, signed, lhs, rhs) {
                    Some(it) => it,
                    None => continue,
                }
            }
            IntOp::Neg => -lhs,
            IntOp::Abs => {
                if lhs < 0 {
                    -lhs
                }
                else {
                    lhs
                }
            }
            // `/` truncates towards zero, and the sum of two unsigned values
            // is never negative.
            IntOp::Midpoint => (lhs + rhs) / 2,
            IntOp::Isqrt => {
                if lhs < 0 {
                    continue;
                }
                let mut root = 0;
                while (root + 1) * (root + 1) <= lhs {
                    root += 1;
                }
                root
            }
        };
        // Inside the type, every policy yields the exact result.
        let result = if exact < min || exact > max {
            match policy {
                Policy::Checked => continue,
                Policy::Wrapping => wrap(exact, signed),
                Policy::Saturating => {
                    if exact < min {
                        min
                    }
                    else {
                        max
                    }
                }
            }
        }
        else {
            exact
        };
        if !valid[(result + offset) as usize] {
            return Some((rhs, result));
        }
    }
    return None;
}

/// A shift of `lhs` by `amount`, which `Wrapping` takes modulo the width.
const fn shift(
    op: &IntOp,
    policy: &Policy,
    signed: bool,
    lhs: i32,
    amount: i32,
) -> Option<i32> {
    let (left, unbounded) = match op {
        IntOp::Shl => (true, false),
        IntOp::UnboundedShl => (true, true),
        IntOp::UnboundedShr => (false, true),
        _ => (false, false),
    };
    let amount = match (unbounded, policy) {
        (true, _) if amount >= 8 => 8,
        (false, Policy::Wrapping) => amount % 8,
        (false, _) if amount >= 8 => return None,
        _ => amount,
    };
    if !left {
        // An arithmetic shift of the exact value is the floor of its
        // quotient; 8 places leave 0 or -1.
        return Some(lhs >> amount);
    }
    if amount == 8 {
        return Some(0);
    }
    return Some(wrap(lhs << amount, signed));
}

/// `value` modulo `2^8`, as the 8-bit type reads it.
const fn wrap(
    value: i32,
    signed: bool,
) -> i32 {
    let low = value & 0xff;
    if signed && low > 127 {
        return low - 256;
    }
    return low;
}
