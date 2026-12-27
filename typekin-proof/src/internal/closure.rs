//! Whether an operation such as `+` can leave the domain, for a domain that
//! calls your own functions. The macro can't look into them, so a constant
//! tries every pair of valid values instead. That needs at most 256 values to
//! try: every value of an 8-bit type, or, for a wider type, the values the rest
//! of the domain admits. The macro answers the question itself for a domain
//! without your own functions, at any width.

use crate::internal::int_within::RawInt;
use crate::internal::message::Message;
use crate::{
    IntPiece,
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

    /// Any value of the raw type, valid or not: a primitive or a friend. Only
    /// 8-bit types have few enough to try them all.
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

/// How many values [`Values`] can hold. Trying every pair of them takes at
/// most 65536 steps.
const CAPACITY: usize = 256;

/// How far above the first value [`Values`] can look a value up in a table.
const WINDOW: usize = 4096;

/// The sign bit of the 128 bits that hold a value.
const SIGN: u128 = 1 << 127;

/// At most 256 values of one integer type, from the smallest to the largest.
///
/// Each value goes in and out as its bits, widened to 128 bits: with copies of
/// the sign bit for a signed type, and with zeros for an unsigned one. So
/// `-1_i16` is `u128::MAX`, and `value as i16` gets it back.
#[derive(Clone, Copy, Debug)]
pub struct Values {
    signed: bool,
    bits: u32,

    /// The bits of the values, with the sign bit flipped for a signed type, so
    /// that `<` orders them.
    keys: [u128; CAPACITY],
    count: usize,

    /// The key of the first value added.
    base: u128,

    /// Whether the value with the key `base + offset` is one of them, for every
    /// `offset` below `WINDOW`. Looking a value up here MAY be faster in
    /// constants than searching `keys`. All 256 values of an 8-bit type fit.
    table: [bool; WINDOW],

    /// Whether some value is outside `table`.
    outside: bool,
}

impl Values {
    /// No values yet, of the signed type with this many bits: `i16` for 16.
    #[must_use]
    pub const fn of_signed(bits: u32) -> Self {
        return Self::empty(true, bits);
    }

    /// No values yet, of the unsigned type with this many bits: `u16` for 16.
    #[must_use]
    pub const fn of_unsigned(bits: u32) -> Self {
        return Self::empty(false, bits);
    }

    #[must_use]
    const fn empty(
        signed: bool,
        bits: u32,
    ) -> Self {
        return Self {
            signed,
            bits,
            keys: [0; CAPACITY],
            count: 0,
            base: 0,
            table: [false; WINDOW],
            outside: false,
        };
    }

    /// Adds every value of `pieces`, as
    /// [`IntForm::pieces`](crate::IntForm::pieces) has them.
    ///
    /// # Panics
    ///
    /// If there are more than 256 values then.
    #[must_use]
    pub const fn with_pieces(
        mut self,
        pieces: &[IntPiece],
    ) -> Self {
        let mut index = 0;
        while index < pieces.len() {
            let IntPiece { lo, hi, step } = pieces[index];
            let mut value = lo;
            loop {
                self.insert(value.bits());
                match value.checked_add(step) {
                    Some(next) if !hi.is_below(next) => value = next,
                    _ => break,
                }
            }
            index += 1;
        }
        return self;
    }

    /// How many values there are.
    #[must_use]
    pub const fn len(&self) -> usize {
        return self.count;
    }

    /// Whether there are none.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        return self.count == 0;
    }

    /// The bits of the value at `index`, counted from the smallest.
    ///
    /// # Panics
    ///
    /// If `index` is not below [`len`](Self::len).
    #[must_use]
    pub const fn get(
        &self,
        index: usize,
    ) -> u128 {
        assert!(index < self.count, "typekin closure enumeration violated");
        return self.raw(index);
    }

    /// Adds the value with the bits `raw`, keeping the order. Adding values
    /// from the smallest MAY be faster, and lookups MAY be faster if the first
    /// value is the smallest.
    ///
    /// # Panics
    ///
    /// If there are already 256 values.
    pub const fn insert(
        &mut self,
        raw: u128,
    ) {
        assert!(
            self.count < CAPACITY,
            "typekin closure enumeration violated"
        );
        let key = self.key(raw);
        if self.count == 0 {
            self.base = key;
        }
        let mut index = self.count;
        while index > 0 && key < self.keys[index - 1] {
            self.keys[index] = self.keys[index - 1];
            index -= 1;
        }
        self.keys[index] = key;
        self.count += 1;
        match self.offset(key) {
            Some(offset) => self.table[offset] = true,
            None => self.outside = true,
        }
    }

    /// Whether the value with the bits `raw` is one of them.
    const fn contains(
        &self,
        raw: u128,
    ) -> bool {
        let key = self.key(raw);
        if let Some(offset) = self.offset(key) {
            return self.table[offset];
        }
        if !self.outside {
            return false;
        }
        let (mut lo, mut hi) = (0, self.count);
        while lo < hi {
            let middle = lo + (hi - lo) / 2;
            let found = self.keys[middle];
            if found == key {
                return true;
            }
            if found < key {
                lo = middle + 1;
            }
            else {
                hi = middle;
            }
        }
        return false;
    }

    /// Where `table` has the value with `key`, if it has room for it.
    const fn offset(
        &self,
        key: u128,
    ) -> Option<usize> {
        if key >= self.base && key - self.base < WINDOW as u128 {
            return Some((key - self.base) as usize);
        }
        return None;
    }

    /// The bits of the value at `index`.
    const fn raw(
        &self,
        index: usize,
    ) -> u128 {
        return self.key(self.keys[index]);
    }

    /// The key of the value with the bits `raw`, or the other way round.
    const fn key(
        &self,
        raw: u128,
    ) -> u128 {
        return if self.signed { raw ^ SIGN } else { raw };
    }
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

/// Stops the build if `op` can give a result that is not one of the `valid`
/// values.
pub const fn prove_closed(
    valid: &Values,
    op: IntOp,
    policy: OverflowPolicy,
    operand: Operand,
    head: &str,
    (before, between, after): (&str, &str, &str),
) {
    if let Some(counterexample) = closed(valid, op, policy, operand) {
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
/// On the left, every `valid` value is tried, from the smallest. `operand` says
/// what is tried on the right, also from the smallest. Where there is no
/// result, such as for a division by zero, nothing can be invalid.
///
/// # Panics
///
/// With [`Operand::Every`], if the type doesn't have 8 bits.
// FIXME: public only for the tests in `t_domain_prover.rs`.
#[must_use]
pub const fn closed(
    valid: &Values,
    op: IntOp,
    policy: OverflowPolicy,
    operand: Operand,
) -> Option<Counterexample> {
    let (signed, bits) = (valid.signed, valid.bits);
    let bounds = bounds(signed, bits);
    // The values on the right. A shift by the width stands for every larger
    // shift too.
    let mut rights = [0; CAPACITY];
    let mut count = 0;
    match operand {
        Operand::Valid => {
            while count < valid.count {
                rights[count] = valid.raw(count);
                count += 1;
            }
        }
        Operand::Every => {
            assert!(bits == 8, "typekin closure enumeration violated");
            while count < CAPACITY {
                let value = count as i128;
                rights[count] = match signed {
                    true => (value - 128) as u128,
                    false => value as u128,
                };
                count += 1;
            }
        }
        Operand::ShiftAmount => {
            while count <= bits as usize {
                rights[count] = count as u128;
                count += 1;
            }
        }
        Operand::Unary => count = 1,
    }

    let (rights, _) = rights.as_slice().split_at(count);
    let mut left = 0;
    while left < valid.count {
        let lhs = valid.raw(left);
        left += 1;
        let Some((rhs, result)) =
            row(op, policy, (signed, bits), valid, bounds, lhs, rights)
        else {
            continue;
        };
        let rhs = match operand {
            Operand::Unary => None,
            Operand::ShiftAmount => Some(IntValue::gte0(rhs)),
            Operand::Valid | Operand::Every => Some(value_of(rhs, signed)),
        };
        return Some(Counterexample {
            lhs: value_of(lhs, signed),
            rhs,
            result: value_of(result, signed),
        });
    }
    return None;
}

/// The result of `op` on `lhs` and `rhs`, or `None` if there is none. The
/// values are bits as in [`Values`], of a type with `signed` and `bits`. For
/// a shift, `rhs` is the amount; an operation with only one value ignores it.
// FIXME: public only for the tests in `t_domain_prover.rs`.
#[must_use]
pub const fn apply(
    op: IntOp,
    policy: OverflowPolicy,
    signed: bool,
    bits: u32,
    lhs: u128,
    rhs: u128,
) -> Option<u128> {
    // With no valid values, every result is reported.
    const NONE: Values = Values::of_unsigned(8);
    let bounds = bounds(signed, bits);
    return match row(op, policy, (signed, bits), &NONE, bounds, lhs, &[rhs]) {
        Some((_, result)) => Some(result),
        None => None,
    };
}

/// The result of an operation, before the policy says what to do if it
/// doesn't fit the type.
enum Exact {
    /// The result, which fits 128 bits (signed for a signed type), but maybe
    /// not the type.
    Value(u128),

    /// A result that doesn't even fit 128 bits: whether it is above or below
    /// them, and its lowest 128 bits.
    Beyond { above: bool, low: u128 },
}

/// Tries `lhs` with each of `rights`, of the type with `signed` and `bits`.
/// Returns the first one whose result is not one of `valid`, and that result.
/// `(min, max)` are the smallest and the largest value of the type.
///
/// A signed type calculates in `i128` and an unsigned one in `u128`, so only a
/// result that doesn't fit those can't be exact. Constants run the loop for
/// every pair of values, and function calls MAY cost them more than the
/// arithmetic, so it calls as few as it can.
const fn row(
    op: IntOp,
    policy: OverflowPolicy,
    (signed, bits): (bool, u32),
    valid: &Values,
    (min, max): (u128, u128),
    lhs: u128,
    rights: &[u128],
) -> Option<(u128, u128)> {
    // Keys as in `Values`, so that `<` orders both signs.
    let flip = if signed { SIGN } else { 0 };
    let (min_key, max_key) = (min ^ flip, max ^ flip);
    let a = lhs as i128;
    let mut index = 0;
    'rights: while index < rights.len() {
        let rhs = rights[index];
        index += 1;
        let b = rhs as i128;
        let exact = match (op, signed) {
            (
                IntOp::Div | IntOp::Rem | IntOp::DivEuclid | IntOp::RemEuclid,
                _,
            ) if rhs == 0 => {
                continue;
            }
            // `MIN % -1` is 0, but Rust's checked version gives no result.
            (IntOp::Rem | IntOp::RemEuclid, true) if b == -1 => {
                if lhs == min && matches!(policy, OverflowPolicy::Checked) {
                    continue;
                }
                Exact::Value(0)
            }
            // Below 64 bits, sums, differences and products fit 128 bits, and
            // plain operators MAY cost constants less than `checked_*`.
            (IntOp::Add, true) if bits < 64 => Exact::Value((a + b) as u128),
            (IntOp::Sub, true) if bits < 64 => Exact::Value((a - b) as u128),
            (IntOp::Mul, true) if bits < 64 => Exact::Value((a * b) as u128),
            (IntOp::Add, false) if bits < 64 => Exact::Value(lhs + rhs),
            (IntOp::Mul, false) if bits < 64 => Exact::Value(lhs * rhs),
            (IntOp::Add, true) => match a.checked_add(b) {
                Some(it) => Exact::Value(it as u128),
                None => Exact::Beyond {
                    above: b > 0,
                    low: a.wrapping_add(b) as u128,
                },
            },
            (IntOp::Add, false) => match lhs.checked_add(rhs) {
                Some(it) => Exact::Value(it),
                None => Exact::Beyond {
                    above: true,
                    low: lhs.wrapping_add(rhs),
                },
            },
            (IntOp::Sub, true) => match a.checked_sub(b) {
                Some(it) => Exact::Value(it as u128),
                None => Exact::Beyond {
                    above: b < 0,
                    low: a.wrapping_sub(b) as u128,
                },
            },
            (IntOp::Sub, false) => match lhs.checked_sub(rhs) {
                Some(it) => Exact::Value(it),
                None => Exact::Beyond {
                    above: false,
                    low: lhs.wrapping_sub(rhs),
                },
            },
            (IntOp::Mul, true) => match a.checked_mul(b) {
                Some(it) => Exact::Value(it as u128),
                None => Exact::Beyond {
                    above: (a < 0) == (b < 0),
                    low: a.wrapping_mul(b) as u128,
                },
            },
            (IntOp::Mul, false) => match lhs.checked_mul(rhs) {
                Some(it) => Exact::Value(it),
                None => Exact::Beyond {
                    above: true,
                    low: lhs.wrapping_mul(rhs),
                },
            },
            // Only `i128::MIN / -1` doesn't fit.
            (IntOp::Div, true) => match a.checked_div(b) {
                Some(it) => Exact::Value(it as u128),
                None => Exact::Beyond {
                    above: true,
                    low: lhs,
                },
            },
            (IntOp::DivEuclid, true) => match a.checked_div_euclid(b) {
                Some(it) => Exact::Value(it as u128),
                None => Exact::Beyond {
                    above: true,
                    low: lhs,
                },
            },
            (IntOp::Rem, true) => Exact::Value((a % b) as u128),
            (IntOp::RemEuclid, true) => Exact::Value(a.rem_euclid(b) as u128),
            (IntOp::Div | IntOp::DivEuclid, false) => Exact::Value(lhs / rhs),
            (IntOp::Rem | IntOp::RemEuclid, false) => Exact::Value(lhs % rhs),
            // For two values of the type, the result is one too.
            (IntOp::BitAnd, _) => Exact::Value(lhs & rhs),
            (IntOp::BitOr, _) => Exact::Value(lhs | rhs),
            (IntOp::BitXor, _) => Exact::Value(lhs ^ rhs),
            // The copies of the sign bit flip with it.
            (IntOp::Not, true) => Exact::Value(!lhs),
            (IntOp::Not, false) => Exact::Value(lhs ^ max),
            // Only the negation of `i128::MIN` doesn't fit.
            (IntOp::Neg, true) => match a.checked_neg() {
                Some(it) => Exact::Value(it as u128),
                None => Exact::Beyond {
                    above: true,
                    low: lhs,
                },
            },
            (IntOp::Neg, false) if lhs == 0 => Exact::Value(0),
            (IntOp::Neg, false) => Exact::Beyond {
                above: false,
                low: lhs.wrapping_neg(),
            },
            (IntOp::Abs, true) => match a.checked_abs() {
                Some(it) => Exact::Value(it as u128),
                None => Exact::Beyond {
                    above: true,
                    low: lhs,
                },
            },
            (IntOp::Abs, false) => Exact::Value(lhs),
            (IntOp::Isqrt, true) if a < 0 => continue,
            (IntOp::Isqrt, true) => Exact::Value(a.isqrt() as u128),
            (IntOp::Isqrt, false) => Exact::Value(lhs.isqrt()),
            (IntOp::Midpoint, true) => Exact::Value(a.midpoint(b) as u128),
            (IntOp::Midpoint, false) => Exact::Value(lhs.midpoint(rhs)),
            (
                IntOp::Shr
                | IntOp::UnboundedShr
                | IntOp::Shl
                | IntOp::UnboundedShl,
                _,
            ) => match shift(op, policy, signed, bits, lhs, rhs) {
                Some(it) => Exact::Value(it),
                None => continue,
            },
        };
        let result = 'result: {
            let (above, low) = match exact {
                Exact::Value(it) => {
                    let key = it ^ flip;
                    // If the result fits the type, the policy doesn't matter.
                    if min_key <= key && key <= max_key {
                        break 'result it;
                    }
                    (key > max_key, it)
                }
                Exact::Beyond { above, low } => (above, low),
            };
            match policy {
                OverflowPolicy::Checked => continue 'rights,
                OverflowPolicy::Wrapping => wrap(low, signed, bits),
                OverflowPolicy::Saturating => {
                    if above {
                        max
                    }
                    else {
                        min
                    }
                }
            }
        };
        // `Values::contains`, without the call where `table` has room.
        let key = result ^ flip;
        let found = match key >= valid.base && key - valid.base < WINDOW as u128
        {
            true => valid.table[(key - valid.base) as usize],
            false => valid.outside && valid.contains(result),
        };
        if !found {
            return Some((rhs, result));
        }
    }
    return None;
}

/// `lhs` shifted by `amount`. Under `Wrapping`, only `amount % bits` counts.
/// `None` if there is no result.
const fn shift(
    op: IntOp,
    policy: OverflowPolicy,
    signed: bool,
    bits: u32,
    lhs: u128,
    amount: u128,
) -> Option<u128> {
    let (left, unbounded) = match op {
        IntOp::Shl => (true, false),
        IntOp::UnboundedShl => (true, true),
        IntOp::UnboundedShr => (false, true),
        _ => (false, false),
    };
    let width = bits as u128;
    let amount = match (unbounded, policy) {
        (true, _) if amount >= width => width,
        (false, OverflowPolicy::Wrapping) => amount % width,
        (false, _) if amount >= width => return None,
        _ => amount,
    };
    let amount = amount as u32;
    if !left {
        // A shift to the right rounds down. A shift by the width leaves only 0
        // or -1.
        if amount == u128::BITS {
            let negative = signed && (lhs as i128) < 0;
            return Some(if negative { u128::MAX } else { 0 });
        }
        return Some(match signed {
            true => ((lhs as i128) >> amount) as u128,
            false => lhs >> amount,
        });
    }
    if amount == bits {
        return Some(0);
    }
    return Some(wrap(lhs << amount, signed, bits));
}

/// The bits of the lowest `bits` set.
const fn mask(bits: u32) -> u128 {
    return u128::MAX >> (u128::BITS - bits);
}

/// The smallest and the largest value of the type, as bits.
const fn bounds(
    signed: bool,
    bits: u32,
) -> (u128, u128) {
    let (min, max) = RawInt { signed, bits }.bounds();
    return (min.bits(), max.bits());
}

/// The lowest `bits` of `value`, read as a value of the type.
const fn wrap(
    value: u128,
    signed: bool,
    bits: u32,
) -> u128 {
    let mask = mask(bits);
    let low = value & mask;
    if signed && bits < u128::BITS && low >> (bits - 1) == 1 {
        return low | !mask;
    }
    return low;
}

/// The value with the bits `raw`.
const fn value_of(
    raw: u128,
    signed: bool,
) -> IntValue {
    return match signed {
        true => IntValue::new(raw as i128),
        false => IntValue::gte0(raw),
    };
}
