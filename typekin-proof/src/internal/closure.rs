//! Whether an operation such as `+` can leave the domain.
//!
//! This file defines what can be asked, and answers it for 8-bit types by
//! trying every pair of values. For larger types the macro calculates the
//! answer from the ranges of the domain.

use crate::internal::message::Message;
use crate::{
    IntDomain,
    IntValue,
};

/// An operation on integers.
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

    /// Rounds towards zero for signed types, and down for unsigned ones.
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
    /// - `<<`
    /// - `checked_shl`
    /// - `wrapping_shl`
    /// - `strict_shl`
    /// - `overflowing_shl`
    ///
    /// Amounts of at least the width yield nothing, or wrap under `Wrapping`.
    /// Bits shifted past the width are lost.
    Shl = 18,

    /// Amounts of at least the width give 0.
    UnboundedShl = 19,
}

/// What happens if the result doesn't fit the type.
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

/// What is on the right of the operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    /// Another valid value of the same type.
    Valid,

    /// Any value of the raw type, valid or not: a primitive or a friend.
    Every,

    /// How many bits to shift by. Only for shifts.
    ShiftAmount,

    /// Nothing: `Neg`, `Not`, `Abs` and `Isqrt` take only one value.
    Unary,
}

/// Two values whose result is not valid.
// FIXME: public only because `closed` returns it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Counterexample {
    /// The value on the left.
    pub lhs: IntValue,

    /// The value on the right, `None` if the operation takes only one.
    pub rhs: Option<IntValue>,

    /// The result that is not valid.
    pub result: IntValue,
}

/// Stops the build with `head` and the calculation that fails, such as `1 + 100
/// = 101`. `before`, `between` and `after` are the texts around the two values.
/// If there is only one value, `between` is left out.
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

/// Stops the build if `op` can give a result that is not valid. This needs the
/// table of an 8-bit type.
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

/// The first two values whose result is not valid, or `None` if every result
/// is.
///
/// `valid` is the table of the type, as in `IntDomain::table`. On the left,
/// every valid value is tried. `operand` says what is tried on the right. Where
/// there is no result, such as for a division by zero, nothing can be invalid.
// FIXME: public only for the tests in `t_domain_prover.rs`.
#[must_use]
pub const fn closed(
    valid: &[bool; 256],
    signed: bool,
    op: IntOp,
    policy: OverflowPolicy,
    operand: Operand,
) -> Option<Counterexample> {
    let offset: i32 = if signed { 128 } else { 0 };
    // Collect the values on the right only once, not again for every value on
    // the left. A shift by 8 stands for every larger shift too.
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

/// Tries `lhs` with each of `rights`. Returns the first one whose result is not
/// valid, and that result.
///
/// For an operation with only one value, `rights` has one entry that is not
/// used. The calculation uses `i32`, so it never overflows. `policy` then says
/// what to do if the result doesn't fit the type.
// FIXME: public only for the tests in `t_domain_prover.rs`.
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
    // `MIN % -1` is 0, but Rust's checked version gives no result.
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
            // For two values of the type, the result is one too.
            IntOp::BitAnd => lhs & rhs,
            IntOp::BitOr => lhs | rhs,
            IntOp::BitXor => lhs ^ rhs,
            // `!x` is `-x - 1` for signed types and `255 - x` for unsigned
            // ones.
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
            // `/` rounds towards zero. For unsigned types that is down.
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
        // If the result fits the type, the policy doesn't matter.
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

/// `lhs` shifted by `amount`. Under `Wrapping`, only `amount % 8` counts.
/// `None` if there is no result.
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
        // A shift to the right rounds down. A shift by 8 leaves only 0 or -1.
        return Some(lhs >> amount);
    }
    if amount == 8 {
        return Some(0);
    }
    return Some(wrap(lhs << amount, signed));
}

/// The lowest 8 bits of `value`, read as a value of the type.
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
