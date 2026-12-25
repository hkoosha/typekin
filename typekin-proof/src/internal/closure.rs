//! Whether an operator stays inside its domain: the operations and rules a
//! closure proof asks about, and the proof for 8-bit types, which tries every
//! pair of operands. The macro proves wider types itself, on their intervals.

use crate::internal::message::Message;
use crate::{
    IntDomain,
    IntValue,
};

/// An integer operation a closure proof checks: by the macro's interval
/// proofs, and by enumeration over an 8-bit table (`prove_closed`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum IntOp {
    Add = 1,
    Sub = 2,
    Mul = 3,
    Div = 4,
    Rem = 5,
    DivEuclid = 6,
    RemEuclid = 7,
    BitAnd = 8,
    BitOr = 9,
    BitXor = 10,
    Neg = 11,
    Not = 12,
    Abs = 13,
    Isqrt = 14,

    /// Signed rounds towards zero, unsigned down.
    Midpoint = 15,

    /// Any shift amount:
    /// - `>>`
    /// - `checked_shr`
    /// - `wrapping_shr`
    /// - `strict_shr`
    /// - `overflowing_shr`
    ///
    /// Amounts of at least the width yield nothing, or wrap under `Wrapping`.
    Shr = 16,

    /// Amounts of at least the width give 0 (non-negative) or -1 (negative).
    UnboundedShr = 17,

    /// Any shift amount:
    /// - <<
    /// - checked_shl
    /// - wrapping_shl
    /// - strict_shl`
    /// overflowing_shl
    ///
    /// Amounts of at least the width yield nothing, or wrap under `Wrapping`.
    /// bits shifted past the width are lost.
    Shl = 18,

    /// Amounts of at least the width give 0.
    UnboundedShl = 19,
}

/// What an operation yields where its exact result does not fit the type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum OverflowPolicy {
    /// Overflow not allowed (panics or produces `None`).
    /// Also:
    /// - Division and remainder by zero
    /// - Signed `MIN / -1`
    /// - Signed `MIN % -1`
    /// - Signed `MIN.rem_euclid(-1)`
    /// - `abs` and `neg` of `MIN`
    /// - `isqrt` of a negative
    /// - shift amounts of at least the width.
    Checked = 0,

    /// The result modulo `2^BITS` (`wrapping_*`, and plain operators, which
    /// may wrap in release).
    ///
    /// Division by zero still yields no value;
    /// `MIN / -1` is `MIN`, `MIN % -1` is 0;
    /// shift amounts are masked.
    Wrapping = 1,

    /// The nearest bound of the type (`saturating_*`).
    /// Division by zero yields no value. Shifts behave as under `Checked`.
    Saturating = 2,
}

/// The right operands a closure proof takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    /// Every valid value: another value of the type.
    Valid,

    /// Every value of the type: its primitive, or a friend.
    Every,

    /// Every shift amount (any non-negative amount); only for shifts.
    ShiftAmount,

    /// None: a unary operation (`Neg`, `Not`, `Abs`, `Isqrt`).
    Unary,
}

/// A counterexample of an enumeration proof.
// FIXME: public only because `closed` returns it. Narrow both together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Counterexample {
    /// The left operand.
    pub lhs: IntValue,

    /// The right operand; `None` for a unary operation.
    pub rhs: Option<IntValue>,

    /// The result validation rejects.
    pub result: IntValue,
}

/// Fails the proof with `head`, then the operation and its rejected result.
/// `before`, `between`, and `after` are the text around the operands; a unary
/// operation has nothing between.
// FIXME: format in `panic!` directly once it can in constants.
const fn fail_with_counterexample(
    head: &str,
    (before, between, after): (&str, &str, &str),
    Counterexample { lhs, rhs, result }: Counterexample,
) -> ! {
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

/// A `prove` entry over a `u8`- or `i8`-backed type's own validation table.
pub const fn prove_closed<T>(
    source: &IntDomain<T>,
    op: IntOp,
    policy: OverflowPolicy,
    operand: Operand,
    head: &str,
    (before, between, after): (&str, &str, &str),
) {
    let Some(table) = source.table()
    else {
        panic!("typekin closure enumeration violated");
    };
    if let Some(counterexample) =
        closed(table, source.signed(), op, policy, operand)
    {
        fail_with_counterexample(
            head,
            (before, between, after),
            counterexample,
        );
    }
}

/// The first operand pair of an 8-bit type whose result `valid` rejects,
/// where `valid[i]` says whether the raw value `i` (unsigned) or `i - 128`
/// (signed) is valid, as `IntDomain::table` publishes it. The left operand
/// ranges over the valid values, the right one over `operand`'s; a pair
/// without a result (a zero divisor, overflow under `Checked`) is no
/// counterexample.
/// `None` proves every result of valid operands valid.
// FIXME: public only for the tests in `t_domain_prover` of `typekin-macro`,
// which need the evaluator there to compare with. Narrow it to `pub(crate)`
// once they are in this crate.
#[must_use]
pub const fn closed(
    valid: &[bool; 256],
    signed: bool,
    op: IntOp,
    policy: OverflowPolicy,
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
            Operand::ShiftAmount => right <= 8,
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
// FIXME: public only for the tests in `t_domain_prover` of `typekin-macro`, as
// `closed` is. Narrow it to `pub(crate)` once they are in this crate.
#[must_use]
pub const fn row(
    op: &IntOp,
    policy: &OverflowPolicy,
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
            (IntOp::Rem | IntOp::RemEuclid, OverflowPolicy::Checked,)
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
                OverflowPolicy::Checked => continue,
                OverflowPolicy::Wrapping => wrap(exact, signed),
                OverflowPolicy::Saturating => {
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
#[must_use]
const fn shift(
    op: &IntOp,
    policy: &OverflowPolicy,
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
        (false, OverflowPolicy::Wrapping) => amount % 8,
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
#[must_use]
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
