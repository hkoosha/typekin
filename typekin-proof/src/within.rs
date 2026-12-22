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
pub struct Value {
    /// Whether the integer is below zero.
    pub negative: bool,
    /// Its distance from zero.
    pub magnitude: u128,
}

impl Value {
    /// An integer of at least zero.
    #[must_use]
    pub const fn non_negative(magnitude: u128) -> Self {
        return Self {
            negative: false,
            magnitude,
        };
    }
}

/// The integers `lo, lo + modulus, …, hi`, for the modulus of the form the
/// piece belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Piece {
    /// What every member leaves when divided by the modulus, never negative:
    /// `-1` leaves `2` modulo `3`.
    pub residue: u128,
    /// The least member.
    pub lo: Value,
    /// The greatest member.
    pub hi: Value,
}

/// The borrowed counterpart of [`crate::Form`], with the same invariants but
/// unchecked: its pieces are sorted by `(residue, lo)`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Form<'a> {
    pub modulus: u128,
    pub pieces: &'a [Piece],
}

/// A counterexample of an enumeration proof.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pair {
    /// The left operand.
    pub lhs: Value,
    /// The right operand; `None` for a unary operation.
    pub rhs: Option<Value>,
    /// The result validation rejects.
    pub result: Value,
}

// -----------------------------------------------------------------------------
// Messages

/// A message assembled during const evaluation, which `panic!` takes as one
/// `&str`.
pub struct Text {
    bytes: [u8; 512],
    len: usize,
}

impl Default for Text {
    fn default() -> Self {
        return Self::new();
    }
}

impl Text {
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
        value: Value,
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

/// A counterexample appended to the proof's static message head.
pub const fn refute(
    head: &str,
    value: Value,
) -> ! {
    let mut text = Text::new();
    text.push(head);
    text.push_value(value);
    panic!("{}", text.as_str());
}

/// The first rejected operand pair and its result, omitting the right
/// operand for a unary operation.
pub const fn refute_pair(
    head: &str,
    shape: (&str, &str, &str),
    pair: Pair,
) -> ! {
    let (before, between, after) = shape;
    let Pair { lhs, rhs, result } = pair;
    let mut text = Text::new();
    text.push(head);
    text.push(before);
    text.push_value(lhs);
    if let Some(rhs) = rhs {
        text.push(between);
        text.push_value(rhs);
    }
    text.push(after);
    text.push(" = ");
    text.push_value(result);
    panic!("{}", text.as_str());
}

/// Why a proof could not run, after its static message head.
pub const fn explain(
    head: &str,
    reason: &str,
) -> ! {
    let mut text = Text::new();
    text.push(head);
    text.push(reason);
    panic!("{}", text.as_str());
}

// -----------------------------------------------------------------------------
// Outside the range

/// The least member of `form` outside `min..=max`. Piece ends are
/// members: a piece starting below `min` starts with one, and a piece
/// ending above `max` holds a first member past it.
pub const fn outside(
    form: Form,
    min: Value,
    max: Value,
) -> Option<Value> {
    let Form { modulus, pieces } = form;
    let mut least = None;
    let mut index = 0;
    while index < pieces.len() {
        let Piece { lo, hi, .. } = pieces[index];
        if less(lo, min) {
            least = lesser(least, lo);
        }
        else if less(max, hi) {
            let past = match after(lo, max, modulus) {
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
    start: Value,
    bound: Value,
    step: u128,
) -> Option<Value> {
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
    start: Value,
    gap: u128,
    step: u128,
) -> Option<Value> {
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
    least: Option<Value>,
    value: Value,
) -> Option<Value> {
    return match least {
        Some(it) if !less(value, it) => Some(it),
        _ => Some(value),
    };
}

/// `left < right`.
pub(crate) const fn less(
    left: Value,
    right: Value,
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
    value: Value,
    delta: u128,
) -> Option<Value> {
    if !value.negative {
        return match value.magnitude.checked_add(delta) {
            Some(it) => Some(Value::non_negative(it)),
            None => None,
        };
    }
    if delta >= value.magnitude {
        return Some(Value::non_negative(delta - value.magnitude));
    }
    return Some(Value {
        negative: true,
        magnitude: value.magnitude - delta,
    });
}

/// `hi - lo` for `lo <= hi`; `None` otherwise or above `u128::MAX`.
const fn gap(
    lo: Value,
    hi: Value,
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
    Range(Value),
    /// A source member inside the raw range but outside the target's form.
    Domain(Value),
    /// The walk would take this many steps, above the budget.
    Budget(u128),
}

/// The steps the walk may take: far below `long_running_const_eval`.
pub const WITHIN_BUDGET: u128 = 65_536;

/// Whether every member of `source` lies in `min..=max` and in
/// `target`; a counterexample is the least member that does not.
pub const fn subset(
    source: Form,
    target: Form,
    min: Value,
    max: Value,
) -> Verdict {
    if let Some(it) = outside(source, min, max) {
        return Verdict::Range(it);
    }

    // With `step` the lcm of the moduli, each source piece splits into
    // `step / source.modulus` progressions of stride `step`, and every
    // point of one progression leaves the same residue modulo the target's.
    let divisor = gcd(source.modulus, target.modulus);
    let step = match (source.modulus / divisor).checked_mul(target.modulus) {
        Some(it) => it,
        None => {
            return Verdict::Budget(u128::MAX);
        }
    };
    let progressions = step / source.modulus;
    let walks = match progressions.checked_mul(source.pieces.len() as u128) {
        Some(it) => it,
        None => {
            return Verdict::Budget(u128::MAX);
        }
    };
    let steps = match walks.checked_mul(target.pieces.len() as u128 + 1) {
        Some(it) => it,
        None => {
            return Verdict::Budget(u128::MAX);
        }
    };
    if steps > WITHIN_BUDGET {
        return Verdict::Budget(steps);
    }

    let mut least = None;
    let mut index = 0;
    while index < source.pieces.len() {
        let Piece { lo, hi, .. } = source.pieces[index];
        let mut offset = 0;
        while offset < progressions {
            if let Some(point) =
                walk(lo, offset * source.modulus, hi, step, target)
            {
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

/// The first point of `lo + offset, lo + offset + step, …` up to
/// `end` that no target piece covers. The points share one residue modulo
/// the target's modulus, so the walk only visits that residue's pieces, in
/// order.
const fn walk(
    lo: Value,
    offset: u128,
    end: Value,
    step: u128,
    target: Form,
) -> Option<Value> {
    let mut point = match add(lo, offset) {
        Some(it) => it,
        None => return None,
    };
    if less(end, point) {
        return None;
    }
    let Form { modulus, pieces } = target;
    let residue = residue(point, modulus);
    let mut index = 0;
    while index < pieces.len() && pieces[index].residue < residue {
        index += 1;
    }
    loop {
        while index < pieces.len()
            && pieces[index].residue == residue
            && less(pieces[index].hi, point)
        {
            index += 1;
        }
        if index == pieces.len()
            || pieces[index].residue != residue
            || less(point, pieces[index].lo)
        {
            return Some(point);
        }

        // The piece covers every point up to its end; jump past it. A gap
        // too large to measure is reported as uncovered, and a jump beyond
        // `u128::MAX` lands beyond every value of any type, so beyond `end`.
        let gap = match gap(point, pieces[index].hi) {
            Some(it) => it,
            None => {
                return Some(point);
            }
        };
        point = match jump(point, gap, step) {
            Some(it) => it,
            None => {
                return None;
            }
        };
        if less(end, point) {
            return None;
        }
    }
}

/// The Euclidean residue of `value` modulo `modulus`.
pub(crate) const fn residue(
    value: Value,
    modulus: u128,
) -> u128 {
    let rest = value.magnitude % modulus;
    if value.negative && rest != 0 {
        return modulus - rest;
    }
    return rest;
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
const fn full((signed, bits): (bool, u32)) -> Form<'static> {
    return IntDomain::<()>::new(signed, bits).form().unwrap().view();
}

const fn bounds(raw: (bool, u32)) -> (Value, Value) {
    let Piece { lo, hi, .. } = full(raw).pieces[0];
    return (lo, hi);
}

/// A form proof of `Within` against the target's accepted set. The source
/// publishes the API set instead; in particular, `refine` never shrinks it.
pub const fn int_from_int<T>(
    source: &IntDomain<T>,
    raw: (bool, u32),
    target: Result<Form<'_>, &str>,
    (range, domain, cannot, budget): (&str, &str, &str, &str),
) {
    let Some(source_form) = source.form()
    else {
        explain(cannot, source.no_form());
    };
    let target = match target {
        Ok(form) => form,
        Err(reason) => explain(cannot, reason),
    };
    let (min, max) = bounds(raw);
    match subset(source_form.view(), target, min, max) {
        Verdict::Proven => {}
        Verdict::Range(it) => refute(range, it),
        Verdict::Domain(it) => refute(domain, it),
        Verdict::Budget(needed) => refute(budget, Value::non_negative(needed)),
    }
}

/// The table tier of `Within` and `typekin` friends. The caller supplies
/// only the validation, which can call per-type `const fn`s.
pub struct Table<'a> {
    valid: &'static [bool; 256],
    offset: i16,
    index: usize,
    min: Value,
    max: Value,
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
            let point = value(raw as i32);
            if !(less(point, self.min) || less(self.max, point)) {
                return Some(raw);
            }
            if let Some(head) = self.loss {
                refute(head, point);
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
        refute(head, value(raw as i32));
    }
}

/// Which checks of a `typekin` friend its form implies. Opaque checks
/// (including callbacks) stay false. For comparisons and arithmetic the
/// cast itself must be exact, even when no checks can be skipped.
pub const fn int_implied<T>(
    source: &IntDomain<T>,
    raw: (bool, u32),
    exact: Option<(&str, &str, &str)>,
    checks: &[(usize, Form<'_>)],
    implied: &mut [bool],
) {
    let (min, max) = bounds(raw);
    let Some(form) = source.form()
    else {
        if let Some((_, cannot, _)) = exact {
            let all = full((source.signed(), source.bits()));
            if outside(all, min, max).is_some() {
                explain(cannot, source.no_form());
            }
        }
        return;
    };
    let form = form.view();
    if let Some((lossy, _, budget)) = exact {
        match subset(form, full(raw), min, max) {
            Verdict::Range(it) => refute(lossy, it),
            Verdict::Budget(needed) => {
                refute(budget, Value::non_negative(needed))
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
    if let Some(pair) = closed(table, source.signed(), op, policy, operand) {
        refute_pair(head, shape, pair);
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
) -> Option<Pair> {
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
                    _ => Some(value(rhs)),
                };
                return Some(Pair {
                    lhs: value(lhs),
                    rhs,
                    result: value(result),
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

/// `value` in sign and magnitude.
pub(crate) const fn value(value: i32) -> Value {
    return Value {
        negative: value < 0,
        magnitude: value.unsigned_abs() as u128,
    };
}
