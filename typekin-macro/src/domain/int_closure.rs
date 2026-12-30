//! Proves that the result of an operation is always valid, so that it doesn't
//! have to be checked.
//!
//! For `..=100`, `a / b` can never be more than 100. So the generated code just
//! divides. But `a + b` can be 200, so it has to be checked. With
//! `prove = [add]` that is an error, and the message shows an example:
//! `1 + 100 = 101`.
//!
//! # How it works
//!
//! Trying all values would take too long. So this works with ranges instead: if
//! `a` is in `0..=100` and `b` in `1..=100`, then `a / b` is in `0..=100`. The
//! steps are:
//!
//! 1. **Split:** take the ranges of the domain from `int_form`, and split them
//!    into negative and other numbers. Most rules are only simple if the sign
//!    is known.
//! 2. **Calculate:** find the range of the result for each pair of ranges.
//! 3. **Overflow:** change that range as the type does it. For `wrapping`, a
//!    result that is too large could be anything.
//! 4. **Check:** the operation is proven if every result is in the domain.
//!
//! A range alone is often not enough. Two multiples of 4 always add up to a
//! multiple of 4. And if the lowest bit of `a` is 0, it is also 0 in `a & b`.
//! So these facts are tracked too (`Congruence` and `KnownBits`).
//!
//! The range of the results can be too large, but never too small. So the proof
//! can miss something that is true. But it must never say yes if the answer is
//! no, because then a type could hold a value that is not valid.
//!
//! If there is no proof, this file looks for an example where the result is not
//! valid. It only tries values near the ends of the ranges, so it doesn't
//! always find one.

use std::cell::{
    OnceCell,
    RefCell,
};

use testable::testable;
use typekin_proof::IntPiece;
use typekin_proof::internal::closure::{
    IntOp,
    Operand,
    OverflowPolicy,
};
use typekin_proof::internal::int_within::{
    self,
    gcd,
};

use crate::domain::int::{
    Bound,
    RNode,
    ResolvedDomain,
};
use crate::domain::int_form::{
    Form,
    MAX_PIECES,
    first_member,
    last_member,
};
use crate::zmachinery::runner::spelled;
use crate::zmachinery::values::{
    Int,
    IntTy,
    IntervalSet,
    Width,
};

/// How many ranges are used to look for an example.
const CANDIDATE_PIECES: usize = 16;

/// How many ranges an operand may have, if `work` pairs may be checked. If both
/// sides are values of the type, their number is multiplied. If there are more
/// ranges, some of them are merged.
fn parts(
    rhs: Operand,
    work: usize,
) -> usize {
    return match rhs {
        Operand::Valid => work.isqrt(),
        Operand::Every | Operand::ShiftAmount | Operand::Unary => work,
    }
    .max(1);
}

/// The answer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Closure {
    /// Every result is valid.
    Proven,

    /// Nothing can be said, because the domain can't be written as ranges. This
    /// is the part of it that is the reason, such as `count_ones in {1}`.
    Ineligible(String),

    /// Not proven, and this is an example. `all_widths` says whether it is one
    /// for a `usize` of any size.
    Refuted {
        lhs: Int,
        rhs: Option<Int>,
        result: Int,
        width: Width,
        all_widths: bool,
    },

    /// Not proven, but there is no example. The results are somewhere in
    /// `lo..=hi`.
    Unknown { lo: Int, hi: Int, width: Width },

    /// Not proven and without an example, because the domain has more ranges
    /// than `MAX_PIECES`. Nothing is known about the results.
    TooManyPieces,
}

/// What is known about a result (ADR 0005).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[testable]
enum Rule {
    /// Its range (E1 to E8, E16, E21). Every proof needs that.
    Intervals,
    /// What it is a multiple of (E17 to E20).
    Congruences,
    /// Which of its bits are always 0 or 1 (E22 to E24, E26).
    KnownBits,
}

/// For which operations a rule can be used.
struct Evidence {
    rule: Rule,
    ops: &'static [IntOp],
    policies: &'static [OverflowPolicy],
    rhs: &'static [Operand],
}

/// All rules that can be used. A rule that is not in this list is not used, so
/// nothing is proven without a written reason. A unit test checks that every
/// case the macro asks for is here.
const EVIDENCE: &[Evidence] = {
    use IntOp::*;
    use Operand::*;
    use OverflowPolicy::*;
    use Rule::*;
    const EVERY: &[OverflowPolicy] = &[
        Checked,
        Wrapping,
        Saturating,
    ];
    const BINARY: &[Operand] = &[
        Valid,
        Every,
    ];
    &[
        // E1-E3, E8, E16, E21.
        Evidence {
            rule: Intervals,
            ops: &[
                Add,
                Sub,
                Mul,
                Div,
                DivEuclid,
                Midpoint,
            ],
            policies: EVERY,
            rhs: BINARY,
        },
        // E1, E2, E4, E8, E16, E21.
        Evidence {
            rule: Intervals,
            ops: &[
                Rem,
                RemEuclid,
            ],
            policies: EVERY,
            rhs: BINARY,
        },
        // E1, E2, E5, E8, E16, E21.
        Evidence {
            rule: Intervals,
            ops: &[
                BitAnd,
                BitOr,
                BitXor,
            ],
            policies: EVERY,
            rhs: BINARY,
        },
        // E1, E2, E6, E8, E16, E21.
        Evidence {
            rule: Intervals,
            ops: &[
                Shr,
                UnboundedShr,
            ],
            policies: EVERY,
            rhs: &[ShiftAmount],
        },
        // E1, E2, E6, E8, E16, E21, E25.
        Evidence {
            rule: Intervals,
            ops: &[
                Shl,
                UnboundedShl,
            ],
            policies: EVERY,
            rhs: &[ShiftAmount],
        },
        // E1, E2, E7, E8, E16, E21.
        Evidence {
            rule: Intervals,
            ops: &[
                Neg,
                Not,
                Abs,
                Isqrt,
            ],
            policies: EVERY,
            rhs: &[Unary],
        },
        // E17, E20.
        Evidence {
            rule: Congruences,
            ops: &[
                Add,
                Sub,
            ],
            policies: EVERY,
            rhs: BINARY,
        },
        // E18, E19, E20.
        Evidence {
            rule: Congruences,
            ops: &[Mul],
            policies: EVERY,
            rhs: BINARY,
        },
        // E22, E23, E26.
        Evidence {
            rule: KnownBits,
            ops: &[
                BitAnd,
                BitOr,
                BitXor,
            ],
            policies: EVERY,
            rhs: BINARY,
        },
        // E22, E24, E26.
        Evidence {
            rule: KnownBits,
            ops: &[
                Shr,
                UnboundedShr,
                Shl,
                UnboundedShl,
            ],
            policies: EVERY,
            rhs: &[ShiftAmount],
        },
    ]
};

/// Whether this rule can be used for this operation.
#[testable]
fn evidenced(
    rule: Rule,
    op: IntOp,
    policy: OverflowPolicy,
    rhs: Operand,
) -> bool {
    return EVIDENCE.iter().any(|it| {
        return it.rule == rule
            && it.ops.contains(&op)
            && it.policies.contains(&policy)
            && it.rhs.contains(&rhs);
    });
}

/// Whether there is only one operand, as in `-a`.
fn is_unary(op: IntOp) -> bool {
    return matches!(op, IntOp::Neg | IntOp::Not | IntOp::Abs | IntOp::Isqrt);
}

/// Whether it is a shift.
pub(crate) fn is_shift(op: IntOp) -> bool {
    return matches!(
        op,
        IntOp::Shr | IntOp::UnboundedShr | IntOp::Shl | IntOp::UnboundedShl
    );
}

/// Whether a shift by more bits than the type has is allowed. The result is
/// then 0, or -1.
fn unbounded(op: IntOp) -> bool {
    return matches!(op, IntOp::UnboundedShr | IntOp::UnboundedShl);
}

/// Whether it is a shift to the left.
fn shifts_left(op: IntOp) -> bool {
    return matches!(op, IntOp::Shl | IntOp::UnboundedShl);
}

/// Whether the right side must not be 0.
fn divides(op: IntOp) -> bool {
    return matches!(
        op,
        IntOp::Div | IntOp::Rem | IntOp::DivEuclid | IntOp::RemEuclid
    );
}

/// Whether the result can be too large or too small for the type.
fn overflows(op: IntOp) -> bool {
    return matches!(
        op,
        IntOp::Add
            | IntOp::Sub
            | IntOp::Mul
            | IntOp::Div
            | IntOp::DivEuclid
            | IntOp::Neg
            | IntOp::Abs
    );
}

// =============================================================================
// Exact semantics

/// A number. It can also be larger or smaller than anything that fits into 128
/// bits.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Ext {
    Below,
    Exact(Int),
    Above,
}

impl Ext {
    /// A number that is too large, or too small.
    fn beyond(negative: bool) -> Self {
        return match negative {
            true => Self::Below,
            false => Self::Above,
        };
    }

    /// The nearest value of the type.
    fn clamped(
        self,
        ty: IntTy,
    ) -> Int {
        return match self {
            Self::Below => ty.min,
            Self::Above => ty.max,
            Self::Exact(it) => it.clamp(ty.min, ty.max),
        };
    }

    /// The number, if it is known that it fits.
    fn exact(self) -> Int {
        let Self::Exact(it) = self
        else {
            unreachable!("bound clamped to the type");
        };
        return it;
    }
}

/// The result as on paper, before anything overflows. `None` if there is none,
/// as for a division by zero. Shifts are not included.
fn exact(
    op: IntOp,
    ty: IntTy,
    lhs: Int,
    rhs: Option<Int>,
) -> Option<Ext> {
    let right = || rhs.expect("binary operation has a right-hand operand");
    return match op {
        IntOp::Add => Some(match lhs.checked_add(right()) {
            Some(it) => Ext::Exact(it),
            None => Ext::beyond(lhs.is_negative()),
        }),
        IntOp::Sub => Some(match lhs.checked_sub(right()) {
            Some(it) => Ext::Exact(it),
            None => Ext::beyond(lhs.is_negative()),
        }),
        IntOp::Mul => Some(match lhs.checked_mul(right()) {
            Some(it) => Ext::Exact(it),
            None => Ext::beyond(lhs.is_negative() != right().is_negative()),
        }),
        IntOp::Div => lhs.checked_div(right()).map(Ext::Exact),
        IntOp::Rem => lhs.checked_rem(right()).map(Ext::Exact),
        IntOp::DivEuclid => lhs.checked_div_euclid(right()).map(Ext::Exact),
        IntOp::RemEuclid => lhs.checked_rem_euclid(right()).map(Ext::Exact),
        IntOp::BitAnd => {
            Some(Ext::Exact(ty.wrap(lhs.pattern() & right().pattern())))
        }
        IntOp::BitOr => {
            Some(Ext::Exact(ty.wrap(lhs.pattern() | right().pattern())))
        }
        IntOp::BitXor => {
            Some(Ext::Exact(ty.wrap(lhs.pattern() ^ right().pattern())))
        }
        IntOp::Neg => Some(Ext::Exact(lhs.negate())),
        IntOp::Not => Some(Ext::Exact(ty.wrap(!lhs.pattern()))),
        IntOp::Abs => Some(Ext::Exact(Int::NonNegative(lhs.magnitude()))),
        // Signed types round towards zero, unsigned ones down. It never
        // overflows.
        IntOp::Midpoint => Some(Ext::Exact(match ty.signed {
            true => Int::from_i128(lhs.to_i128().midpoint(right().to_i128())),
            false => {
                Int::NonNegative(lhs.magnitude().midpoint(right().magnitude()))
            }
        })),
        IntOp::Isqrt => lhs.isqrt().map(Ext::Exact),
        IntOp::Shr | IntOp::UnboundedShr | IntOp::Shl | IntOp::UnboundedShl => {
            unreachable!("shifts are evaluated by `shift`")
        }
    };
}

/// The result of a shift. `None` if there is none.
fn shift(
    op: IntOp,
    policy: OverflowPolicy,
    ty: IntTy,
    lhs: Int,
    amount: Int,
) -> Option<Int> {
    let bits = Int::NonNegative(ty.bits as u128);
    let in_range = !amount.is_negative() && amount < bits;
    let amount = match (unbounded(op), policy) {
        (false, OverflowPolicy::Wrapping) => amount
            .checked_rem_euclid(bits)
            .expect("nonzero width")
            .magnitude() as u32,
        (false, _) => match in_range {
            true => amount.magnitude() as u32,
            false => return None,
        },
        // A negative number is very large as a `u32`.
        (true, _) => match in_range {
            true => amount.magnitude() as u32,
            false => ty.bits,
        },
    };
    return Some(match shifts_left(op) {
        true => ty.wrap(lhs.pattern().checked_shl(amount).unwrap_or(0)),
        false => lhs.shr_floor(amount),
    });
}

/// The result as the type calculates it. `None` if the operation panics or
/// returns `None`. For a shift, `rhs` is the number of bits.
#[testable]
fn eval(
    op: IntOp,
    policy: OverflowPolicy,
    ty: IntTy,
    lhs: Int,
    rhs: Option<Int>,
) -> Option<Int> {
    if is_shift(op) {
        return shift(op, policy, ty, lhs, rhs.expect("shift amount"));
    }
    if policy == OverflowPolicy::Wrapping {
        let (left, right) = (lhs.pattern(), rhs.map(Int::pattern));
        let wrapped = match op {
            IntOp::Add => right.map(|it| left.wrapping_add(it)),
            IntOp::Sub => right.map(|it| left.wrapping_sub(it)),
            IntOp::Mul => right.map(|it| left.wrapping_mul(it)),
            _ => None,
        };
        if let Some(it) = wrapped {
            return Some(ty.wrap(it));
        }
    }

    let value = exact(op, ty, lhs, rhs)?;
    if policy == OverflowPolicy::Checked
        && matches!(op, IntOp::Rem | IntOp::RemEuclid)
        && ty.signed
        && lhs == ty.min
        && rhs == Some(Int::Negative(1))
    {
        return None;
    }
    return match policy {
        OverflowPolicy::Checked => match value {
            Ext::Exact(it) if ty.contains(it) => Some(it),
            _ => None,
        },
        OverflowPolicy::Wrapping => Some(ty.wrap(value.exact().pattern())),
        OverflowPolicy::Saturating => Some(value.clamped(ty)),
    };
}

// =============================================================================
// Eligibility

impl ResolvedDomain {
    /// Whether every result of this operation is valid. `work` limits how many
    /// pairs of ranges are checked for each width.
    pub(crate) fn closure(
        &self,
        op: IntOp,
        rhs: Operand,
        policy: OverflowPolicy,
        work: usize,
    ) -> Closure {
        match rhs {
            Operand::Unary => assert!(is_unary(op), "{op:?} is binary"),
            Operand::ShiftAmount => {
                assert!(is_shift(op), "{op:?} is not a shift")
            }
            Operand::Valid | Operand::Every => {
                assert!(!is_unary(op), "{op:?} is unary");
            }
        }
        assert!(
            evidenced(Rule::Intervals, op, policy, rhs),
            "{op:?} {policy:?} {rhs:?} has no written evidence"
        );

        let first = match self.closure_form(Width::ALL[0]) {
            Ok(form) => form,
            Err(atom) => return Closure::Ineligible(atom.clone()),
        };
        let mut forms = [first; Width::COUNT];
        for width in Width::ALL.into_iter().skip(1) {
            if self.analysis(width) != 0 {
                forms[width.index()] = match self.closure_form(width) {
                    Ok(form) => form,
                    Err(atom) => return Closure::Ineligible(atom.clone()),
                };
            }
        }

        let types = Width::ALL.map(|width| self.subject.at(width));
        return analyze(op, rhs, policy, types, forms, work, &self.operands);
    }

    /// Whether `x + 1` is always valid, except for the largest value of the
    /// primitive. That is so if the domain is one range up to that value.
    pub(crate) fn successor_closed(&self) -> bool {
        return self.every_width(|_, ty, form| {
            return form.modulus == 1
                && matches!(&form.pieces[..], [it] if it.hi == ty.max);
        });
    }

    /// Whether `x.signum()` is always valid: 1 must be valid if there are
    /// positive values, and -1 if there are negative ones.
    pub(crate) fn signum_closed(&self) -> bool {
        let zero = Int::NonNegative(0);
        return self.every_width(|_, _, form| {
            let Some((lo, hi)) = form.hull()
            else {
                return true;
            };
            return (lo >= zero || form.contains(Int::Negative(1)))
                && (hi <= zero || form.contains(Int::NonNegative(1)));
        });
    }

    /// The valid values as ranges, or the part of the domain that is the reason
    /// why that's not possible. Only computed once.
    #[testable]
    fn closure_form(
        &self,
        width: Width,
    ) -> Result<&Form, &String> {
        let index = self.analysis(width);
        return self.closure_forms[index]
            .get_or_init(|| {
                let node = &self.per_width[index];
                let ty = self.subject.at(width);
                if let Some(it) = plain_intervals(node, ty) {
                    return Ok(Form::of_intervals(&IntervalSet::new(it)));
                }
                return match self.values(width) {
                    Ok(form) => Ok(form.clone()),
                    Err(_) => Err(blocking_atom(node, ty, &|it| {
                        return self.node_values(it, width).is_ok();
                    })),
                };
            })
            .as_ref();
    }

    /// Whether `holds` is true for every width. `false` if the domain can't be
    /// written as ranges.
    fn every_width(
        &self,
        holds: impl Fn(Width, IntTy, &Form) -> bool,
    ) -> bool {
        return Width::ALL.into_iter().all(|width| {
            if self.analysis(width) != width.index() {
                return true;
            }
            let ty = self.subject.at(width);
            return self
                .closure_form(width)
                .is_ok_and(|it| holds(width, ty, it));
        });
    }

    /// Whether the result always fits into the primitive, valid or not (E13).
    /// Then there is no overflow. A division by zero is not considered here.
    /// Shifts and remainders are never said to fit: a shift fails by its amount,
    /// and `MIN % -1` panics although its result is 0.
    pub(crate) fn fits(
        &self,
        op: IntOp,
        rhs: Operand,
        work: usize,
    ) -> bool {
        return self.every_width(|width, ty, form| {
            if form.pieces.len() > MAX_PIECES {
                return false;
            }
            return self.operands.with(
                width,
                form,
                parts(rhs, work),
                |parts| {
                    // The result before an overflow counts, not the one after
                    // it.
                    let hulls = parts.hulls.get_or_init(|| {
                        let ranges =
                            parts.raw.iter().map(|it| it.hull()).collect();
                        return IntervalSet::new(ranges);
                    });
                    return fits_in(op, rhs, ty, hulls);
                },
            );
        });
    }

    /// Whether a value, such as 0 or `MIN`, is not valid for any width (E14).
    pub(crate) fn excludes_in(
        &self,
        value: impl Fn(IntTy) -> Int,
    ) -> bool {
        return Width::ALL.into_iter().all(|width| {
            return !self.contains(value(self.subject.at(width)), width);
        });
    }
}

/// Does the work of `closure`. It accepts integers of any size. So the tests
/// can try every possible domain for very small ones. `operands` must always be
/// used with the same `types` and `forms`.
#[testable]
fn analyze(
    op: IntOp,
    rhs: Operand,
    policy: OverflowPolicy,
    types: [IntTy; Width::COUNT],
    forms: [&Form; Width::COUNT],
    work: usize,
    operands: &OperandCache,
) -> Closure {
    let analysis = Analysis {
        op,
        rhs,
        policy,
        types,
        forms,
        parts: parts(rhs, work),
        congruent: evidenced(Rule::Congruences, op, policy, rhs),
        known: evidenced(Rule::KnownBits, op, policy, rhs),
    };
    // If two widths have the same type and values, the answer is the same.
    let same = Width::ALL.map(|width| {
        let index = width.index();
        return (0..index).find(|it| {
            let (one, other) = (types[*it], types[index]);
            return one.signed == other.signed
                && one.bits == other.bits
                && std::ptr::eq(forms[*it], forms[index]);
        });
    });
    let mut verdicts =
        Vec::<Result<(), Option<(Int, Int)>>>::with_capacity(Width::COUNT);
    for width in Width::ALL {
        verdicts.push(match same[width.index()] {
            Some(it) => verdicts[it],
            None => analysis.prove(width, operands),
        });
    }
    let failures = Width::ALL
        .into_iter()
        .zip(verdicts)
        .filter_map(|(width, it)| it.err().map(|hull| (width, hull)))
        .collect::<Vec<_>>();
    if failures.is_empty() {
        return Closure::Proven;
    }
    for (width, _) in &failures {
        if same[width.index()].is_some() {
            continue;
        }
        if let Some(refuted) = analysis.refute(*width) {
            return refuted;
        }
    }
    return match failures[0] {
        (width, Some((lo, hi))) => Closure::Unknown { lo, hi, width },
        (_, None) => Closure::TooManyPieces,
    };
}

/// The same as `fits`, for one type and these ranges.
#[testable]
fn fits_in(
    op: IntOp,
    rhs: Operand,
    ty: IntTy,
    domain: &IntervalSet,
) -> bool {
    if is_shift(op) || matches!(op, IntOp::Rem | IntOp::RemEuclid) {
        return false;
    }
    let parts = domain
        .iter()
        .filter_map(|(lo, hi)| Part::new(*lo, *hi, ANY))
        .collect::<Vec<_>>();
    let left = split(&parts);
    let full;
    let right = match rhs {
        Operand::Valid => left.as_slice(),
        Operand::Every => {
            full = split(&[Part::full(ty)]);
            &full
        }
        Operand::ShiftAmount | Operand::Unary => &[],
    };
    let inside = |hull: Option<(Ext, Ext)>| {
        return hull.is_none_or(|(lo, hi)| {
            return Ext::Exact(ty.min) <= lo && hi <= Ext::Exact(ty.max);
        });
    };
    let divisors;
    let right = if divides(op) {
        divisors = without_zero(right);
        &divisors[..]
    }
    else {
        right
    };
    return left.iter().all(|a| match is_unary(op) {
        true => inside(unary(op, ty, a.hull())),
        false => right
            .iter()
            .all(|b| inside(binary(op, ty, a.hull(), b.hull()))),
    });
}

/// The ranges of a domain that is nothing but ranges. `None` otherwise.
pub(crate) fn plain_intervals(
    node: &RNode,
    ty: IntTy,
) -> Option<Vec<(Int, Int)>> {
    return match node {
        RNode::Const(true) => Some(vec![(ty.min, ty.max)]),
        RNode::Const(false) => Some(Vec::new()),
        RNode::Interval { operand, lo, hi } if operand.is_subject() => {
            Some(vec![
                (
                    lo.as_ref().map_or(ty.min, |it| it.value),
                    hi.as_ref().map_or(ty.max, |it| it.value),
                ),
            ])
        }
        RNode::Or(items) => {
            let mut result = Vec::new();
            for item in items {
                result.extend(plain_intervals(item, ty)?);
            }
            Some(result)
        }
        _ => None,
    };
}

/// The part of the domain that can't be written as ranges, as text. If only the
/// whole is the problem, this is all of it.
fn blocking_atom(
    node: &RNode,
    ty: IntTy,
    readable: &impl Fn(&RNode) -> bool,
) -> String {
    let first = |items: &[RNode]| {
        return items
            .iter()
            .find(|it| plain_intervals(it, ty).is_none() && !readable(it))
            .map(|it| blocking_atom(it, ty, readable));
    };
    return match node {
        RNode::Or(items) | RNode::And(items) => {
            first(items).unwrap_or_else(|| render(node))
        }
        _ => render(node),
    };
}

// -----------------------------------------------------------------------------
// Rendering of the blocking atom

/// A range as text. `1.. & !{1}` was simplified to `> 1`, so it is written back
/// like that.
fn render_range(
    lo: &Option<Bound>,
    hi: &Option<Bound>,
) -> String {
    let hi_part = |it: &Bound| {
        let op = if it.inclusive { "..=" } else { ".." };
        return format!("{op}{}", spelled(&it.tokens));
    };
    return match (lo, hi) {
        (Some(lo), Some(hi)) if lo.value == hi.value && lo.inclusive => {
            format!("{{{}}}", spelled(&lo.tokens))
        }
        (Some(lo), hi) => {
            let range = format!(
                "{}{}",
                spelled(&lo.tokens),
                hi.as_ref().map_or(String::from(".."), hi_part)
            );
            match lo.inclusive {
                true => range,
                false => format!("{range} & !{{{}}}", spelled(&lo.tokens)),
            }
        }
        (None, Some(hi)) => hi_part(hi),
        (None, None) => String::from(".."),
    };
}

/// A part as text, in parentheses if needed.
fn render_operand(node: &RNode) -> String {
    let compound = match node {
        RNode::Or(_) | RNode::And(_) => true,
        RNode::Interval { operand, lo, .. } => {
            !operand.is_subject() || lo.as_ref().is_some_and(|it| !it.inclusive)
        }
        RNode::Ne { operand, .. } | RNode::Divisible { operand, .. } => {
            !operand.is_subject()
        }
        _ => false,
    };
    return match compound {
        true => format!("({})", render(node)),
        false => render(node),
    };
}

/// The domain as text. It is close to what you wrote, but not always the same.
fn render(node: &RNode) -> String {
    let image = |operand: &crate::domain::int::Operand, values: String| {
        return match (operand.is_subject(), values.contains(" & ")) {
            (true, _) => values,
            (false, false) => format!("{} in {values}", operand.key.text()),
            (false, true) => format!("{} in ({values})", operand.key.text()),
        };
    };
    let list = |items: &[RNode], separator: &str| {
        let items = items.iter().map(render_operand).collect::<Vec<_>>();
        return items.join(separator);
    };
    return match node {
        RNode::Const(value) => value.to_string(),
        RNode::Or(items) => list(items, " | "),
        RNode::And(items) => list(items, " & "),
        RNode::Not(inner) => format!("!({})", render(inner)),
        RNode::Interval { operand, lo, hi } => {
            image(operand, render_range(lo, hi))
        }
        RNode::Ne {
            operand, tokens, ..
        } => image(operand, format!("!{{{}}}", spelled(tokens))),
        RNode::Divisible {
            operand,
            tokens,
            negated,
            ..
        } => {
            let bang = if *negated { "!" } else { "" };
            image(operand, format!("{bang}mul({})", spelled(tokens)))
        }
        RNode::Predicate { name, .. } => name.to_string(),
    };
}

// =============================================================================
// Parts and congruences

/// What the numbers of a range have in common: `Class` with modulus 4 and
/// residue 1 is 1, 5, 9 and so on. `Exact` is a single number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Congruence {
    Exact(Int),
    Class { modulus: u128, residue: u128 },
}

/// Nothing is known.
const ANY: Congruence = Congruence::Class {
    modulus: 1,
    residue: 0,
};

impl Congruence {
    /// The modulus and one of the numbers. The modulus is 0 for a single
    /// number.
    fn pair(self) -> (u128, Int) {
        return match self {
            Self::Exact(it) => (0, it),
            Self::Class { modulus, residue } => {
                (modulus, Int::NonNegative(residue))
            }
        };
    }

    /// All numbers that differ from `value` by a multiple of `modulus`. `ANY`
    /// if `value` is not known.
    fn of(
        modulus: u128,
        value: Option<Int>,
    ) -> Self {
        let Some(value) = value
        else {
            return ANY;
        };
        if modulus == 0 {
            return Self::Exact(value);
        }
        let residue = value
            .checked_rem_euclid(Int::NonNegative(modulus))
            .expect("a nonzero modulus");
        return Self::Class {
            modulus,
            residue: residue.magnitude(),
        };
    }

    /// For `a + b`, or for `a - b` if `negated` (E17). A multiple of 4 plus a
    /// multiple of 6 is a multiple of 2.
    fn add(
        self,
        that: Self,
        negated: bool,
    ) -> Self {
        let ((m1, x1), (m2, x2)) = (self.pair(), that.pair());
        let value = match negated {
            true => x1.checked_sub(x2),
            false => x1.checked_add(x2),
        };
        return Self::of(gcd(m1, m2), value);
    }

    /// For `a * b` (E18, E19). A multiple of 4 times 3 is a multiple of 12.
    fn mul(
        self,
        that: Self,
    ) -> Self {
        let ((m1, x1), (m2, x2)) = (self.pair(), that.pair());
        let mut modulus = 0;
        for product in [
            m1.checked_mul(m2),
            m1.checked_mul(x2.magnitude()),
            m2.checked_mul(x1.magnitude()),
        ] {
            let Some(product) = product
            else {
                return ANY;
            };
            modulus = gcd(modulus, product);
        }
        return Self::of(modulus, x1.checked_mul(x2));
    }

    /// What is still true after an overflow (E20). For a `u8`, 256 is
    /// subtracted. That is a multiple of 4, but not of 3. So only powers of two
    /// are kept.
    fn wrapped(
        self,
        ty: IntTy,
    ) -> Self {
        return match self {
            Self::Class { modulus, .. }
                if modulus.is_power_of_two()
                    && modulus.trailing_zeros() <= ty.bits =>
            {
                self
            }
            _ => ANY,
        };
    }

    /// What the numbers of both have in common (E27).
    fn join(
        self,
        that: Self,
    ) -> Self {
        let ((m1, x1), (m2, x2)) = (self.pair(), that.pair());
        let apart = x1.checked_sub(x2).expect("type values fit").magnitude();
        let modulus = gcd(gcd(m1, m2), apart);
        return Self::of(modulus, Some(x1));
    }
}

/// One range of numbers, and what they have in common. Both ends are always
/// such numbers (E16).
#[derive(Clone, Copy, Debug)]
struct Part {
    lo: Int,
    hi: Int,
    congruence: Congruence,
}

impl Part {
    /// Whether there are negative and other numbers in it.
    fn crosses_zero(&self) -> bool {
        return self.lo.is_negative() && !self.hi.is_negative();
    }

    /// Moves the ends to the nearest numbers of this kind. `None` if there are
    /// none.
    fn new(
        lo: Int,
        hi: Int,
        congruence: Congruence,
    ) -> Option<Self> {
        let (lo, hi) = match congruence {
            Congruence::Exact(it) => (it.max(lo), it.min(hi)),
            Congruence::Class { modulus, residue } => (
                first_member(lo, residue, modulus)?,
                last_member(hi, residue, modulus),
            ),
        };
        if lo > hi {
            return None;
        }
        let congruence = match lo == hi {
            true => Congruence::Exact(lo),
            false => congruence,
        };
        return Some(Self { lo, hi, congruence });
    }

    /// Every value of the type.
    fn full(ty: IntTy) -> Self {
        return Self::new(ty.min, ty.max, ANY).expect("a type has values");
    }

    /// The two ends.
    fn hull(self) -> (Int, Int) {
        return (self.lo, self.hi);
    }

    /// Whether all of these numbers are valid (E21). First it tries a few of
    /// them, because that is fast. If they are valid, the check for `Within`
    /// friends decides (E11). `target` keeps the ranges in the format that
    /// check needs.
    fn within(
        self,
        form: &Form,
        target: &OnceCell<Vec<IntPiece>>,
        ty: IntTy,
    ) -> bool {
        if !form.contains(self.lo) || !form.contains(self.hi) {
            return false;
        }
        let source_modulus = match self.congruence {
            Congruence::Exact(_) => return true,
            Congruence::Class { modulus, .. } => modulus,
        };
        // Try a few more numbers before the full check.
        let step = Int::NonNegative(source_modulus);
        let middle = self
            .hi
            .checked_sub(self.lo)
            .map(|it| it.magnitude() / 2 / source_modulus * source_modulus)
            .and_then(|it| self.lo.checked_add(Int::NonNegative(it)));
        let probes = [
            self.lo.checked_add(step),
            self.hi.checked_sub(step),
            middle,
        ];
        if probes
            .into_iter()
            .flatten()
            .any(|it| self.lo <= it && it <= self.hi && !form.contains(it))
        {
            return false;
        }
        if form.modulus == 1 {
            let after = form.pieces.partition_point(|it| it.lo <= self.lo);
            let piece = &form.pieces[after - 1];
            if self.hi <= piece.hi {
                return true;
            }
            if source_modulus == 1 {
                return false;
            }
        }
        let piece = IntPiece {
            lo: self.lo.into(),
            hi: self.hi.into(),
            step: source_modulus,
        };
        return matches!(
            int_within::subset(
                &[piece],
                target.get_or_init(|| form.data()),
                ty.min.into(),
                ty.max.into(),
            ),
            int_within::Verdict::Proven
        );
    }

    /// Makes the range smaller, if some bits are known (E26). `None` if nothing
    /// is left.
    fn knowing(
        self,
        bits: Option<KnownBits>,
        ty: IntTy,
    ) -> Option<Self> {
        let Some(bits) = bits
        else {
            return Some(self);
        };
        let (lo, hi, congruence) = bits.bounds(ty);
        let congruence = match self.congruence == ANY {
            true => congruence,
            false => self.congruence,
        };
        return Self::new(self.lo.max(lo), self.hi.min(hi), congruence);
    }
}

/// The ranges of a domain (E16).
fn form_parts(form: &Form) -> Vec<Part> {
    return form
        .pieces
        .iter()
        .filter_map(|it| {
            let congruence = Congruence::Class {
                modulus: form.modulus,
                residue: it.residue,
            };
            return Part::new(it.lo, it.hi, congruence);
        })
        .collect();
}

/// The same, but at most `count` of them. The ones that are closest to each
/// other are merged first (E27). That adds numbers that are not valid, so the
/// proof gets weaker, but not wrong.
fn widened(
    form: &Form,
    count: usize,
) -> Vec<Part> {
    let mut parts = form_parts(form);
    if parts.len() <= count {
        return parts;
    }
    parts.sort_by_key(|it| (it.lo, it.hi));
    let mut gaps = parts
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            let gap = pair[1].lo.checked_sub(pair[0].hi);
            return (gap.expect("type values fit"), index);
        })
        .collect::<Vec<_>>();
    gaps.sort();
    let mut merged = vec![false; parts.len()];
    for (_, index) in &gaps[..parts.len() - count] {
        merged[*index + 1] = true;
    }
    let mut result = Vec::<Part>::with_capacity(count);
    for (part, merged) in parts.into_iter().zip(merged) {
        match (merged, result.last_mut()) {
            (true, Some(last)) => {
                let congruence = last.congruence.join(part.congruence);
                let (lo, hi) = (last.lo.min(part.lo), last.hi.max(part.hi));
                *last =
                    Part::new(lo, hi, congruence).expect("ends are members");
            }
            _ => result.push(part),
        }
    }
    return result;
}

/// The ranges of a domain, prepared once for all operations.
#[derive(Clone, Default)]
pub(crate) struct OperandCache(RefCell<Vec<(Width, usize, Prepared)>>);

impl OperandCache {
    /// Calls `use_parts` with the prepared ranges, at most `limit` of them.
    fn with<T>(
        &self,
        width: Width,
        form: &Form,
        limit: usize,
        use_parts: impl FnOnce(&Prepared) -> T,
    ) -> T {
        let count = limit.min(form.pieces.len());
        let mut entries = self.0.borrow_mut();
        if let Some((_, _, parts)) = entries
            .iter()
            .find(|(at, n, _)| *at == width && *n == count)
        {
            return use_parts(parts);
        }
        let parts = Prepared::new(widened(form, count));
        let result = use_parts(&parts);
        entries.push((width, count, parts));
        return result;
    }
}

/// The ranges in different versions. Each one is only made if an operation
/// needs it.
#[derive(Clone)]
struct Prepared {
    /// As they are in the domain.
    raw: Vec<Part>,
    /// Split at zero (E1). `None` if that changes nothing.
    signed: OnceCell<Option<Vec<Part>>>,
    /// The same without 0 (E3).
    divisors: OnceCell<Vec<Part>>,
    /// Only the ends.
    hulls: OnceCell<IntervalSet>,
    /// Every value of the primitive.
    full: OnceCell<Vec<Part>>,
    /// The same without 0.
    full_divisors: OnceCell<Vec<Part>>,
}

impl Prepared {
    /// No version is made yet.
    fn new(raw: Vec<Part>) -> Self {
        return Self {
            raw,
            signed: OnceCell::new(),
            divisors: OnceCell::new(),
            hulls: OnceCell::new(),
            full: OnceCell::new(),
            full_divisors: OnceCell::new(),
        };
    }

    /// The ranges, split at zero.
    fn split(&self) -> &[Part] {
        let split = self.signed.get_or_init(|| {
            let crosses = self.raw.iter().any(Part::crosses_zero);
            return crosses.then(|| split(&self.raw));
        });
        return split.as_deref().unwrap_or(&self.raw);
    }
}

// =============================================================================
// Known bits

/// Which bits are the same for all numbers of a range: 0 (`zeros`) or 1
/// (`ones`). All others are not known.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct KnownBits {
    zeros: u128,
    ones: u128,
}

impl KnownBits {
    /// The bits that are the same for all numbers of a range (E22). Between 64
    /// and 127, bit 6 is always 1. For multiples of 4, the lowest two bits are
    /// always 0.
    fn of(
        part: Part,
        ty: IntTy,
    ) -> Self {
        let mask = ty.mask();
        let (lo, hi) = (part.lo.pattern() & mask, part.hi.pattern() & mask);
        let free = u128::MAX.checked_shr((lo ^ hi).leading_zeros());
        let mut known = mask & !free.unwrap_or(0);
        let mut ones = lo & known;
        if let Congruence::Class { modulus, residue } = part.congruence {
            let low = match modulus.trailing_zeros() {
                it if it >= ty.bits => mask,
                it => (1u128 << it) - 1,
            };
            known |= low;
            ones |= residue & low;
        }
        return Self {
            zeros: known & !ones,
            ones,
        };
    }

    /// For `a & b` (E23).
    fn and(
        self,
        that: Self,
    ) -> Self {
        return Self {
            zeros: self.zeros | that.zeros,
            ones: self.ones & that.ones,
        };
    }

    /// For `a | b` (E23).
    fn or(
        self,
        that: Self,
    ) -> Self {
        return Self {
            zeros: self.zeros & that.zeros,
            ones: self.ones | that.ones,
        };
    }

    /// For `a ^ b` (E23).
    fn xor(
        self,
        that: Self,
    ) -> Self {
        let known = (self.zeros | self.ones) & (that.zeros | that.ones);
        let ones = (self.ones ^ that.ones) & known;
        return Self {
            zeros: known & !ones,
            ones,
        };
    }

    /// What is known for both.
    fn join(
        self,
        that: Self,
    ) -> Self {
        return Self {
            zeros: self.zeros & that.zeros,
            ones: self.ones & that.ones,
        };
    }

    /// After a shift by `amount` bits (E24). New bits are 0. Only if a negative
    /// number is shifted to the right, they are 1.
    fn shifted(
        self,
        op: IntOp,
        amount: u32,
        ty: IntTy,
    ) -> Self {
        let mask = ty.mask();
        let shift = |it: u128| match shifts_left(op) {
            true => it.checked_shl(amount).unwrap_or(0) & mask,
            false => it.checked_shr(amount).unwrap_or(0),
        };
        let (mut zeros, mut ones) = (shift(self.zeros), shift(self.ones));
        let filled = match shifts_left(op) {
            true => 1u128.checked_shl(amount).unwrap_or(0).wrapping_sub(1),
            false => mask & !mask.checked_shr(amount).unwrap_or(0),
        };
        let sign = 1u128 << (ty.bits - 1);
        match (shifts_left(op) || !ty.signed, self.ones & sign != 0) {
            (true, _) => zeros |= filled & mask,
            (false, true) => ones |= filled,
            (false, false) if self.zeros & sign != 0 => zeros |= filled,
            (false, false) => {}
        }
        return Self { zeros, ones };
    }

    /// The smallest and the largest number with these bits (E26). If the lowest
    /// bits are known, the numbers also have a remainder in common.
    fn bounds(
        self,
        ty: IntTy,
    ) -> (Int, Int, Congruence) {
        let mask = ty.mask();
        let unknown = mask & !(self.zeros | self.ones);
        let sign = 1u128 << (ty.bits - 1);
        let (lo, hi) = match ty.signed && unknown & sign != 0 {
            true => (self.ones | sign, (self.ones | unknown) & !sign),
            false => (self.ones, self.ones | unknown),
        };
        let low = (!unknown).trailing_ones().min(ty.bits);
        let congruence = match low {
            0 => ANY,
            _ if low == ty.bits => Congruence::Exact(ty.wrap(self.ones)),
            _ => Congruence::Class {
                modulus: 1 << low,
                residue: self.ones & ((1 << low) - 1),
            },
        };
        return (ty.wrap(lo), ty.wrap(hi), congruence);
    }
}

/// The range of `x << s` (E25). If nothing overflows, this is a multiplication
/// by a power of two. Otherwise, it can be anything.
fn shl_hull(
    (lo, hi): (Int, Int),
    (min, max): (u32, u32),
    ty: IntTy,
) -> (Int, Int) {
    let scaled = |value: Int, amount: u32| {
        let power = 1u128.checked_shl(amount)?;
        return value.checked_mul(Int::NonNegative(power));
    };
    let ends = match lo.is_negative() {
        false => (scaled(lo, min), scaled(hi, max)),
        true => (scaled(lo, max), scaled(hi, min)),
    };
    return match ends {
        (Some(lo), Some(hi)) if ty.min <= lo && hi <= ty.max => (lo, hi),
        _ => (ty.min, ty.max),
    };
}

// =============================================================================
// Analysis

/// The question, for all widths.
struct Analysis<'a> {
    op: IntOp,
    rhs: Operand,
    policy: OverflowPolicy,
    /// The type for each width.
    types: [IntTy; Width::COUNT],
    /// The valid values for each width.
    forms: [&'a Form; Width::COUNT],
    /// How many ranges an operand may have (E27).
    parts: usize,
    /// Whether `Rule::Congruences` can be used.
    congruent: bool,
    /// Whether `Rule::KnownBits` can be used.
    known: bool,
}

impl Analysis<'_> {
    /// The ranges of the right side. Empty if there is none, and for shifts
    /// (see `amounts`).
    fn rhs_parts<'a>(
        &self,
        ty: IntTy,
        parts: &'a Prepared,
    ) -> &'a [Part] {
        let (rhs, divisors) = match self.rhs {
            Operand::Valid => (parts.split(), &parts.divisors),
            Operand::Every => {
                let full = parts.full.get_or_init(|| {
                    return split(&[Part::full(ty)]);
                });
                (full.as_slice(), &parts.full_divisors)
            }
            Operand::ShiftAmount | Operand::Unary => return &[],
        };
        if divides(self.op) {
            return divisors.get_or_init(|| without_zero(rhs));
        }
        return rhs;
    }

    /// Whether every result is valid for this width. If not, the error is the
    /// range of the results, or `None` if the domain has too many ranges.
    fn prove(
        &self,
        width: Width,
        operands: &OperandCache,
    ) -> Result<(), Option<(Int, Int)>> {
        let ty = self.types[width.index()];
        let form = self.forms[width.index()];
        // If everything is valid, the result is too.
        if form.pieces.is_empty() || form.interval() == Some((ty.min, ty.max)) {
            return Ok(());
        }
        // Too many ranges, for example a long `{…}` (E27).
        if form.pieces.len() > MAX_PIECES {
            return Err(None);
        }
        let results = operands.with(width, form, self.parts, |parts| {
            let rhs = self.rhs_parts(ty, parts);
            return self.results(ty, parts.split(), rhs);
        });
        let target = OnceCell::new();
        if results.iter().all(|it| it.within(form, &target, ty)) {
            return Ok(());
        }
        let lo = results.iter().map(|it| it.lo).min().expect("a result");
        let hi = results.iter().map(|it| it.hi).max().expect("a result");
        return Err(Some((lo, hi)));
    }

    /// The ranges of the results.
    fn results(
        &self,
        ty: IntTy,
        lhs: &[Part],
        rhs: &[Part],
    ) -> Vec<Part> {
        let mut result = Vec::new();

        if is_shift(self.op) {
            let (min, max) = self.amounts(ty);
            for part in lhs {
                let (lo, hi) = part.hull();
                let (lo, hi) = match (shifts_left(self.op), lo.is_negative()) {
                    (true, _) => shl_hull((lo, hi), (min, max), ty),
                    (false, false) => (lo.shr_floor(max), hi.shr_floor(min)),
                    (false, true) => (lo.shr_floor(min), hi.shr_floor(max)),
                };
                let bits = self.known.then(|| {
                    let known = KnownBits::of(*part, ty);
                    return (min..=max)
                        .map(|amount| known.shifted(self.op, amount, ty))
                        .reduce(KnownBits::join)
                        .expect("an amount");
                });
                result.extend(Part::new(lo, hi, ANY).and_then(|it| {
                    return it.knowing(bits, ty);
                }));
            }
            return result;
        }

        for a in lhs {
            if is_unary(self.op) {
                let hull = unary(self.op, ty, a.hull());
                self.settle(ty, hull, ANY, &mut result);
                continue;
            }
            for b in rhs {
                let hull = binary(self.op, ty, a.hull(), b.hull());
                let congruence = self.congruence(a.congruence, b.congruence);
                let start = result.len();
                self.settle(ty, hull, congruence, &mut result);
                let Some(bits) = self.bits(*a, *b, ty)
                else {
                    continue;
                };
                let settled = result.split_off(start);
                result.extend(
                    settled
                        .into_iter()
                        .filter_map(|it| it.knowing(Some(bits), ty)),
                );
            }
        }
        return result;
    }

    /// The bits that are known for the result of `&`, `|` or `^`.
    fn bits(
        &self,
        a: Part,
        b: Part,
        ty: IntTy,
    ) -> Option<KnownBits> {
        if !self.known {
            return None;
        }
        let (a, b) = (KnownBits::of(a, ty), KnownBits::of(b, ty));
        return match self.op {
            IntOp::BitAnd => Some(a.and(b)),
            IntOp::BitOr => Some(a.or(b)),
            IntOp::BitXor => Some(a.xor(b)),
            _ => None,
        };
    }

    /// What the results of `+`, `-` or `*` have in common.
    fn congruence(
        &self,
        a: Congruence,
        b: Congruence,
    ) -> Congruence {
        if !self.congruent {
            return ANY;
        }
        return match self.op {
            IntOp::Add => a.add(b, false),
            IntOp::Sub => a.add(b, true),
            IntOp::Mul => a.mul(b),
            _ => ANY,
        };
    }

    /// By how many bits a shift can move, at least and at most. Larger amounts
    /// panic, are reduced to these, or give the same result as the largest one
    /// (E6).
    fn amounts(
        &self,
        ty: IntTy,
    ) -> (u32, u32) {
        return match unbounded(self.op) {
            true => (0, ty.bits),
            false => (0, ty.bits - 1),
        };
    }

    /// Changes the range of the results as the type does it if they don't fit
    /// (E8, E20).
    fn settle(
        &self,
        ty: IntTy,
        hull: Option<(Ext, Ext)>,
        congruence: Congruence,
        result: &mut Vec<Part>,
    ) {
        let Some((lo, hi)) = hull
        else {
            return;
        };
        let mut push = |lo: Int, hi: Int, congruence: Congruence| {
            result.extend(Part::new(lo, hi, congruence));
        };
        let (min, max) = (Ext::Exact(ty.min), Ext::Exact(ty.max));
        let (inner_lo, inner_hi) = (lo.max(min), hi.min(max));
        let inner = inner_lo <= inner_hi;
        if !overflows(self.op)
            || self.policy == OverflowPolicy::Checked
            || (min <= lo && hi <= max)
        {
            if inner {
                push(inner_lo.exact(), inner_hi.exact(), congruence);
            }
            return;
        }
        if self.policy == OverflowPolicy::Saturating {
            if inner {
                push(inner_lo.exact(), inner_hi.exact(), congruence);
            }
            if hi > max {
                push(ty.max, ty.max, Congruence::Exact(ty.max));
            }
            if lo < min {
                push(ty.min, ty.min, Congruence::Exact(ty.min));
            }
            return;
        }
        // These only overflow for `MIN / -1`, `-MIN` and `abs(MIN)`. The result
        // is then always `MIN`.
        let above = ty.max.successor().map(Ext::Exact);
        if matches!(
            self.op,
            IntOp::Div | IntOp::DivEuclid | IntOp::Neg | IntOp::Abs
        ) && ty.signed
            && min <= lo
            && Some(hi) == above
        {
            if lo <= max {
                push(lo.exact(), ty.max, congruence);
            }
            push(ty.min, ty.min, Congruence::Exact(ty.min));
            return;
        }
        // After an overflow it can be any value, but they may still have
        // something in common (E20).
        push(ty.min, ty.max, congruence.wrapped(ty));
    }

    // -------------------------------------------------------------------------
    // Counterexamples

    /// Values to try: those near 0, near the ends of the type, and near the
    /// ends of the ranges. `neighbors` also adds the ones just outside of the
    /// ranges.
    fn candidates(
        &self,
        width: Width,
        ty: IntTy,
        neighbors: bool,
        admits: impl Fn(Int) -> bool,
    ) -> Vec<Int> {
        let mut values = vec![
            Int::NonNegative(0),
            Int::NonNegative(1),
            Int::NonNegative(2),
            Int::Negative(1),
            Int::Negative(2),
            ty.min,
            ty.max,
        ];
        values.extend(ty.min.successor());
        values.extend(ty.max.predecessor());
        let form = &self.forms[width.index()];
        let step = Int::NonNegative(form.modulus);
        for piece in form.pieces.iter().take(CANDIDATE_PIECES) {
            let (lo, hi) = (piece.lo, piece.hi);
            values.extend([
                lo,
                hi,
            ]);
            values.extend(lo.successor());
            values.extend(hi.predecessor());
            values.extend(lo.checked_add(step));
            values.extend(hi.checked_sub(step));
            if neighbors {
                values.extend(lo.predecessor());
                values.extend(hi.successor());
            }
        }
        values.retain(|it| admits(*it));
        values.sort();
        values.dedup();
        return values;
    }

    /// Looks for operands with a result that is not valid. If possible, one
    /// that works for every width.
    fn refute(
        &self,
        width: Width,
    ) -> Option<Closure> {
        let ty = self.types[width.index()];
        let form = &self.forms[width.index()];
        let member = |it: Int| form.contains(it);
        let lhs = self.candidates(width, ty, false, member);
        let rhs = match self.rhs {
            Operand::Unary => vec![None],
            Operand::ShiftAmount => (0..=ty.bits as u128 + 1)
                .map(|it| Some(Int::NonNegative(it)))
                .collect(),
            Operand::Valid => self
                .candidates(width, ty, false, member)
                .into_iter()
                .map(Some)
                .collect(),
            Operand::Every => self
                .candidates(width, ty, true, |it| ty.contains(it))
                .into_iter()
                .map(Some)
                .collect(),
        };

        let mut first = None;
        for l in &lhs {
            for r in &rhs {
                let Some(result) = eval(self.op, self.policy, ty, *l, *r)
                else {
                    continue;
                };
                if form.contains(result) {
                    continue;
                }
                let all_widths = self.refutes_everywhere(*l, *r, result);
                let refuted = Closure::Refuted {
                    lhs: *l,
                    rhs: *r,
                    result,
                    width,
                    all_widths,
                };
                if all_widths {
                    return Some(refuted);
                }
                first.get_or_insert(refuted);
            }
        }
        return first;
    }

    /// Whether this is an example for every width.
    fn refutes_everywhere(
        &self,
        lhs: Int,
        rhs: Option<Int>,
        result: Int,
    ) -> bool {
        return Width::ALL.into_iter().all(|width| {
            let ty = self.types[width.index()];
            let form = &self.forms[width.index()];
            let rhs_valid = match (self.rhs, rhs) {
                (Operand::Valid, Some(it)) => form.contains(it),
                (Operand::Every, Some(it)) => ty.contains(it),
                (Operand::ShiftAmount, Some(it)) => !it.is_negative(),
                (Operand::Unary, None) => true,
                _ => false,
            };
            return form.contains(lhs)
                && rhs_valid
                && eval(self.op, self.policy, ty, lhs, rhs) == Some(result)
                && !form.contains(result);
        });
    }
}

/// Splits the ranges at zero, so that all numbers of a range have the same sign
/// (E1, E16).
fn split(parts: &[Part]) -> Vec<Part> {
    let mut result = Vec::with_capacity(parts.len() + 1);
    for part in parts {
        match part.crosses_zero() {
            true => {
                let (zero, below) = (Int::NonNegative(0), Int::Negative(1));
                result.extend(Part::new(part.lo, below, part.congruence));
                result.extend(Part::new(zero, part.hi, part.congruence));
            }
            false => result.push(*part),
        }
    }
    return result;
}

/// The ranges without 0 (E3).
fn without_zero(parts: &[Part]) -> Vec<Part> {
    let (zero, one) = (Int::NonNegative(0), Int::NonNegative(1));
    return parts
        .iter()
        .copied()
        .filter_map(|it| match it.lo == zero {
            false => Some(it),
            true => Part::new(one, it.hi, it.congruence),
        })
        .collect();
}

/// The range of the results, if the smallest and the largest one always come
/// from the ends of the operands.
fn corners(
    op: IntOp,
    ty: IntTy,
    (al, ah): (Int, Int),
    (bl, bh): (Int, Int),
) -> Option<(Ext, Ext)> {
    let values = [
        (al, bl),
        (al, bh),
        (ah, bl),
        (ah, bh),
    ]
    .map(|(a, b)| exact(op, ty, a, Some(b)).expect("nonzero divisor"));
    return Some((
        *values.iter().min().expect("four corners"),
        *values.iter().max().expect("four corners"),
    ));
}

/// The range of `a op b`. `None` if there is no result.
fn binary(
    op: IntOp,
    ty: IntTy,
    a: (Int, Int),
    b: (Int, Int),
) -> Option<(Ext, Ext)> {
    return match op {
        // If one side gets larger, the result always moves in the same
        // direction. So only the ends matter (E3).
        IntOp::Add
        | IntOp::Sub
        | IntOp::Mul
        | IntOp::Div
        | IntOp::DivEuclid
        | IntOp::Midpoint => corners(op, ty, a, b),
        IntOp::Rem | IntOp::RemEuclid => rem_hull(op, a, b),
        IntOp::BitAnd => Some(bitand_hull(a, b)),
        IntOp::BitOr => Some(bitor_hull(a, b)),
        IntOp::BitXor => Some(bitxor_hull(a, b)),
        _ => unreachable!("{op:?} is not a binary operation"),
    };
}

/// For `%` and `rem_euclid` (E4).
fn rem_hull(
    op: IntOp,
    (al, ah): (Int, Int),
    (bl, bh): (Int, Int),
) -> Option<(Ext, Ext)> {
    let point = |it: Int| Ext::Exact(it);
    let sum = |it: Option<Int>| point(it.expect("in range of Int"));
    let (a_negative, b_negative) = (al.is_negative(), bl.is_negative());
    let (b_min, b_max) = match b_negative {
        false => (bl.magnitude(), bh.magnitude()),
        true => (bh.magnitude(), bl.magnitude()),
    };
    let b_min_int = Int::NonNegative(b_min);
    let b_max_less = Int::NonNegative(b_max - 1);
    return match (a_negative, op) {
        // If `|a| < |b|`, the remainder is `a` itself.
        (false, _) if ah.magnitude() < b_min => Some((point(al), point(ah))),
        (false, _) => {
            Some((point(Int::NonNegative(0)), point(ah.min(b_max_less))))
        }
        (true, IntOp::Rem) if al.magnitude() < b_min => {
            Some((point(al), point(ah)))
        }
        (true, IntOp::Rem) => Some((
            point(Int::from_sign_magnitude(
                true,
                al.magnitude().min(b_max - 1),
            )),
            point(Int::NonNegative(0)),
        )),
        // If `|a| <= |b|`, the remainder is `a + |b|`.
        (true, _) if al.magnitude() <= b_min => Some((
            sum(al.checked_add(b_min_int)),
            sum(ah.checked_add(Int::NonNegative(b_max))),
        )),
        (true, _) => Some((point(Int::NonNegative(0)), point(b_max_less))),
    };
}

/// For `&` (E5).
fn bitand_hull(
    (al, ah): (Int, Int),
    (bl, bh): (Int, Int),
) -> (Ext, Ext) {
    let point = |it: Int| Ext::Exact(it);
    return match (al.is_negative(), bl.is_negative()) {
        (false, false) => (point(Int::NonNegative(0)), point(ah.min(bh))),
        (false, true) => (point(Int::NonNegative(0)), point(ah)),
        (true, false) => (point(Int::NonNegative(0)), point(bh)),
        // The highest bits are 1 in both, so they stay 1.
        (true, true) => {
            let bits = al
                .bitwise_not()
                .bitlen()
                .max(bl.bitwise_not().bitlen())
                .expect("negated negative values are non-negative");
            (point(Int::Negative(1u128 << bits)), point(ah.min(bh)))
        }
    };
}

/// For `|` (E5).
fn bitor_hull(
    (al, ah): (Int, Int),
    (bl, bh): (Int, Int),
) -> (Ext, Ext) {
    let point = |it: Int| Ext::Exact(it);
    return match (al.is_negative(), bl.is_negative()) {
        (false, false) => (point(al.max(bl)), point(ah.max(bh).mask())),
        (false, true) => (point(bl), point(Int::Negative(1))),
        (true, false) => (point(al), point(Int::Negative(1))),
        (true, true) => (point(al.max(bl)), point(Int::Negative(1))),
    };
}

/// For `^` (E5). If an operand is negative, this uses `a ^ b == !(a ^ !b)`,
/// because `!b` is not negative.
fn bitxor_hull(
    (al, ah): (Int, Int),
    (bl, bh): (Int, Int),
) -> (Ext, Ext) {
    let point = |it: Int| Ext::Exact(it);
    return match (al.is_negative(), bl.is_negative()) {
        (false, false) => {
            (point(Int::NonNegative(0)), point(ah.max(bh).mask()))
        }
        (true, true) => (
            point(Int::NonNegative(0)),
            point(al.bitwise_not().max(bl.bitwise_not()).mask()),
        ),
        (false, true) => (
            point(ah.max(bl.bitwise_not()).mask().bitwise_not()),
            point(Int::Negative(1)),
        ),
        (true, false) => (
            point(bh.max(al.bitwise_not()).mask().bitwise_not()),
            point(Int::Negative(1)),
        ),
    };
}

/// The range of `op a` (E7).
fn unary(
    op: IntOp,
    ty: IntTy,
    (lo, hi): (Int, Int),
) -> Option<(Ext, Ext)> {
    return match op {
        IntOp::Neg => Some((Ext::Exact(hi.negate()), Ext::Exact(lo.negate()))),
        IntOp::Not => Some((
            Ext::Exact(ty.wrap(!hi.pattern())),
            Ext::Exact(ty.wrap(!lo.pattern())),
        )),
        IntOp::Abs => Some(match lo.is_negative() {
            false => (Ext::Exact(lo), Ext::Exact(hi)),
            true => (Ext::Exact(hi.negate()), Ext::Exact(lo.negate())),
        }),
        IntOp::Isqrt => {
            Some((Ext::Exact(lo.isqrt()?), Ext::Exact(hi.isqrt()?)))
        }
        _ => unreachable!("{op:?} is not a unary operation"),
    };
}
