//! Closure proofs: whether every result of an operation on valid operands is
//! valid, decided per pointer width over the domain's exact form.
//!
//! A domain is eligible when, at every width, its values have a form
//! (`domain::within`): its plain intervals on the value are one of modulus
//! 1, and holes, lenses, and periodic atoms such as `mul` are read by
//! sampling. Each piece of the form is an operand part: the members of one
//! residue class in a range, split at zero. Every pair of parts gets a
//! sound result hull (exact corners where the operation is monotone on the
//! pair) and a congruence (where written evidence covers the operation ),
//! the arithmetic policy maps both into the type, and the operation is
//! proven when every result part lies in the exact form, by the subset
//! check `Within` proofs share. A wrong proof lets release builds store an
//! invalid value, so every rule must stay a sound over-approximation;
//! anything else is "not proven". When the proof fails, concrete operands
//! near piece ends are evaluated exactly to find a counterexample.

use std::cell::{
    OnceCell,
    RefCell,
};

use proc_macro2::TokenStream;
use typekin_proof::within::{
    self,
    gcd,
};

use crate::domain::int::{
    Bound,
    Operand,
    RNode,
    ResolvedDomain,
};
use crate::domain::within::{
    Form,
    MAX_PIECES,
    first_member,
    last_member,
};
use crate::zmachinery::zz_values::{
    Int,
    IntTy,
    IntervalSet,
    Width,
};

/// The pieces whose ends supply counterexample candidates.
const CANDIDATE_PIECES: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClosureOp {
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
    /// `overflowing_shr`.
    Shr,
    /// Amounts at or beyond the bit width give 0 (non-negative) or -1
    /// (negative).
    UnboundedShr,
    /// Any shift amount: `<<`, `checked_shl`, `wrapping_shl`, `strict_shl`,
    /// `overflowing_shl`; bits shifted past the width are lost
    Shl,
    /// Amounts at or beyond the bit width give 0.
    UnboundedShl,
    Neg,
    Not,
    Abs,
    Midpoint,
    Isqrt,
}

/// What happens when the exact mathematical result does not fit the type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Policy {
    /// Overflow yields no value (panic or `None`). Also: division/remainder
    /// by zero, signed `MIN / -1` and `MIN % -1`, `isqrt` of a negative,
    /// `abs`/`neg` of MIN, shift amount >= BITS.
    Checked,
    /// Results wrap modulo 2^BITS (`wrapping_*`, and plain operators, which
    /// may wrap in release). Division by zero still yields no value;
    /// `MIN / -1` = MIN, `MIN % -1` = 0; shift amounts are masked.
    Wrapping,
    /// Results clamp to the type range (`saturating_*`). Division by zero
    /// yields no value. Shifts behave as under `Checked`.
    Saturating,
}

/// The right-hand operand's possible values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Rhs {
    /// Another value of the same wrapper: any value in the domain.
    SameDomain,
    /// A raw primitive or friend relation: any value of the subject type.
    Full,
    /// A shift amount (any non-negative amount); only for shifts.
    Shift,
    /// Unary operations (Neg, Not, Abs, Isqrt).
    Unary,
}

impl Rhs {
    /// How many parts the domain's operands may have for `work` part pairs
    /// (E27): a same-type right-hand side ranges over the domain too, so
    /// the pairs are its square; any other is one part, or none.
    fn parts(
        self,
        work: usize,
    ) -> usize {
        return match self {
            Self::SameDomain => work.isqrt(),
            Self::Full | Self::Shift | Self::Unary => work,
        }
        .max(1);
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Closure {
    /// Every result of a valid operand is valid, at every pointer width.
    Proven,
    /// The domain's values have no form at some width (`within::Opaque`);
    /// holds the first atom without one, rendered approximately as written
    /// (e.g. `count_ones in {1}`).
    Ineligible(String),
    /// A concrete counterexample: operands in range, result outside the
    /// domain. `all_widths`: the same operands give the same invalid result
    /// at every pointer width.
    Refuted {
        lhs: Int,
        rhs: Option<Int>,
        result: Int,
        width: Width,
        all_widths: bool,
    },
    /// No proof and no counterexample found: results may reach `lo..=hi`.
    Unknown { lo: Int, hi: Int, width: Width },
}

/// What a row of written evidence licenses (ADR 0005, "written evidence").
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Rule {
    /// Result hulls: the interval analysis and the policy (E1-E8, E16,
    /// E21), which every proof needs.
    Intervals,
    /// Result congruences (E17-E20); without, a result part has none.
    Congruences,
    /// Known bits of results (E22-E24, E26); without, a result part's bits
    /// are unknown.
    KnownBits,
}

/// One row of written evidence: the rule, and the combinations of an
/// operation, the policies and the right-hand sides its lemmas cover.
struct Evidence {
    rule: Rule,
    ops: &'static [ClosureOp],
    policies: &'static [Policy],
    rhs: &'static [Rhs],
}

/// The combinations with written evidence. Only these may be proven, and
/// every combination the prover asks is one of them. Each lemma holds
/// under every policy (E8 and E20 map a result through each), so a row
/// lists the operations it covers and their right-hand sides.
const EVIDENCE: &[Evidence] = {
    use ClosureOp::*;
    use Policy::*;
    use Rhs::*;
    use Rule::*;
    const EVERY: &[Policy] = &[
        Checked,
        Wrapping,
        Saturating,
    ];
    const BINARY: &[Rhs] = &[
        SameDomain,
        Full,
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
        // E1, E2, E6, E8, E16, E21: E6 bounds any set of amounts.
        Evidence {
            rule: Intervals,
            ops: &[
                Shr,
                UnboundedShr,
            ],
            policies: EVERY,
            rhs: &[Shift],
        },
        // E1, E2, E6, E8, E16, E21, E25: the left-shift hull.
        Evidence {
            rule: Intervals,
            ops: &[
                Shl,
                UnboundedShl,
            ],
            policies: EVERY,
            rhs: &[Shift],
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
            rhs: &[Shift],
        },
    ]
};

/// Whether written evidence covers `rule` for `op` under `policy` with
/// `rhs`.
pub(crate) fn evidenced(
    rule: Rule,
    op: ClosureOp,
    policy: Policy,
    rhs: Rhs,
) -> bool {
    return EVIDENCE.iter().any(|it| {
        return it.rule == rule
            && it.ops.contains(&op)
            && it.policies.contains(&policy)
            && it.rhs.contains(&rhs);
    });
}

impl ClosureOp {
    fn is_unary(self) -> bool {
        return matches!(self, Self::Neg | Self::Not | Self::Abs | Self::Isqrt);
    }

    pub(crate) fn is_shift(self) -> bool {
        return matches!(
            self,
            Self::Shr | Self::UnboundedShr | Self::Shl | Self::UnboundedShl
        );
    }

    /// Amounts at or beyond the width act as the width itself.
    fn unbounded(self) -> bool {
        return matches!(self, Self::UnboundedShr | Self::UnboundedShl);
    }

    fn shifts_left(self) -> bool {
        return matches!(self, Self::Shl | Self::UnboundedShl);
    }

    /// The divisor must not be zero.
    fn divides(self) -> bool {
        return matches!(
            self,
            Self::Div | Self::Rem | Self::DivEuclid | Self::RemEuclid
        );
    }

    /// The exact result can leave the type's range.
    fn overflows(self) -> bool {
        return matches!(
            self,
            Self::Add
                | Self::Sub
                | Self::Mul
                | Self::Div
                | Self::DivEuclid
                | Self::Neg
                | Self::Abs
        );
    }
}

// =============================================================================
// Exact semantics

/// A result bound: exact, or beyond every `Int` in one direction.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Ext {
    Below,
    Exact(Int),
    Above,
}

impl Ext {
    fn beyond(negative: bool) -> Self {
        return match negative {
            true => Self::Below,
            false => Self::Above,
        };
    }

    /// The bound within `ty`.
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

    fn exact(self) -> Int {
        let Self::Exact(it) = self
        else {
            unreachable!("bound clamped to the type");
        };
        return it;
    }
}

/// The mathematical result of a non-shift operation, before the policy;
/// `None` when the operation has no value (zero divisor, `isqrt` of a
/// negative).
fn exact(
    op: ClosureOp,
    ty: IntTy,
    lhs: Int,
    rhs: Option<Int>,
) -> Option<Ext> {
    let right = || rhs.expect("binary operation has a right-hand operand");
    return match op {
        ClosureOp::Add => Some(match lhs.checked_add(right()) {
            Some(it) => Ext::Exact(it),
            None => Ext::beyond(lhs.is_negative()),
        }),
        ClosureOp::Sub => Some(match lhs.checked_sub(right()) {
            Some(it) => Ext::Exact(it),
            None => Ext::beyond(lhs.is_negative()),
        }),
        ClosureOp::Mul => Some(match lhs.checked_mul(right()) {
            Some(it) => Ext::Exact(it),
            None => Ext::beyond(lhs.is_negative() != right().is_negative()),
        }),
        ClosureOp::Div => lhs.checked_div(right()).map(Ext::Exact),
        ClosureOp::Rem => lhs.checked_rem(right()).map(Ext::Exact),
        ClosureOp::DivEuclid => lhs.checked_div_euclid(right()).map(Ext::Exact),
        ClosureOp::RemEuclid => lhs.checked_rem_euclid(right()).map(Ext::Exact),
        ClosureOp::BitAnd => {
            Some(Ext::Exact(ty.wrap(lhs.pattern() & right().pattern())))
        }
        ClosureOp::BitOr => {
            Some(Ext::Exact(ty.wrap(lhs.pattern() | right().pattern())))
        }
        ClosureOp::BitXor => {
            Some(Ext::Exact(ty.wrap(lhs.pattern() ^ right().pattern())))
        }
        ClosureOp::Neg => Some(Ext::Exact(lhs.negate())),
        ClosureOp::Not => Some(Ext::Exact(ty.wrap(!lhs.pattern()))),
        ClosureOp::Abs => Some(Ext::Exact(Int::NonNegative(lhs.magnitude()))),
        // Signed rounds towards zero, unsigned down; never overflows.
        ClosureOp::Midpoint => Some(Ext::Exact(match ty.signed {
            true => Int::from_i128(lhs.to_i128().midpoint(right().to_i128())),
            false => {
                Int::NonNegative(lhs.magnitude().midpoint(right().magnitude()))
            }
        })),
        ClosureOp::Isqrt => lhs.isqrt().map(Ext::Exact),
        ClosureOp::Shr
        | ClosureOp::UnboundedShr
        | ClosureOp::Shl
        | ClosureOp::UnboundedShl => {
            unreachable!("shifts are evaluated by `shift`")
        }
    };
}

fn shift(
    op: ClosureOp,
    policy: Policy,
    ty: IntTy,
    lhs: Int,
    amount: Int,
) -> Option<Int> {
    let bits = Int::NonNegative(ty.bits as u128);
    let in_range = !amount.is_negative() && amount < bits;
    let amount = match (op.unbounded(), policy) {
        (false, Policy::Wrapping) => amount
            .checked_rem_euclid(bits)
            .expect("nonzero width")
            .magnitude() as u32,
        (false, _) => match in_range {
            true => amount.magnitude() as u32,
            false => return None,
        },
        // A negative amount converted to `u32` is at least the width.
        (true, _) => match in_range {
            true => amount.magnitude() as u32,
            false => ty.bits,
        },
    };
    return Some(match op.shifts_left() {
        true => ty.wrap(lhs.pattern().checked_shl(amount).unwrap_or(0)),
        false => lhs.shr_floor(amount),
    });
}

/// Exact semantics of one operation on concrete operands of the type `ty`;
/// `None` when the operation yields no value (panic or `None`). `rhs` is
/// `None` for unary operations and the amount for shifts.
pub(crate) fn eval(
    op: ClosureOp,
    policy: Policy,
    ty: IntTy,
    lhs: Int,
    rhs: Option<Int>,
) -> Option<Int> {
    if op.is_shift() {
        return shift(op, policy, ty, lhs, rhs.expect("shift amount"));
    }
    if policy == Policy::Wrapping {
        let (left, right) = (lhs.pattern(), rhs.map(Int::pattern));
        let wrapped = match op {
            ClosureOp::Add => right.map(|it| left.wrapping_add(it)),
            ClosureOp::Sub => right.map(|it| left.wrapping_sub(it)),
            ClosureOp::Mul => right.map(|it| left.wrapping_mul(it)),
            _ => None,
        };
        if let Some(it) = wrapped {
            return Some(ty.wrap(it));
        }
    }

    let value = exact(op, ty, lhs, rhs)?;
    if policy == Policy::Checked
        && matches!(op, ClosureOp::Rem | ClosureOp::RemEuclid)
        && ty.signed
        && lhs == ty.min
        && rhs == Some(Int::Negative(1))
    {
        return None;
    }
    return match policy {
        Policy::Checked => match value {
            Ext::Exact(it) if ty.contains(it) => Some(it),
            _ => None,
        },
        Policy::Wrapping => Some(ty.wrap(value.exact().pattern())),
        Policy::Saturating => Some(value.clamped(ty)),
    };
}

// =============================================================================
// Eligibility

impl ResolvedDomain {
    /// Every result of `op` on valid operands is valid at every width, a
    /// counterexample, or neither, with at most `work` operand part pairs
    /// at each width (operands over it are widened, E27). Every combination
    /// the prover asks has written evidence (`EVIDENCE`; a unit test checks
    /// the reachable ones).
    pub(crate) fn closure(
        &self,
        op: ClosureOp,
        rhs: Rhs,
        policy: Policy,
        work: usize,
    ) -> Closure {
        match rhs {
            Rhs::Unary => assert!(op.is_unary(), "{op:?} is binary"),
            Rhs::Shift => assert!(op.is_shift(), "{op:?} is not a shift"),
            Rhs::SameDomain | Rhs::Full => {
                assert!(!op.is_unary(), "{op:?} is unary");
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

    /// Every valid value below the type's maximum has a valid successor at
    /// every width: the domain is one interval up to the maximum there.
    pub(crate) fn successor_closed(&self) -> bool {
        return self.every_width(|_, ty, form| {
            return form.modulus == 1
                && matches!(&form.pieces[..], [it] if it.hi == ty.max);
        });
    }

    /// Every valid value's `signum` is valid at every width: the domain
    /// holds `-1` where it has a negative value and `1` where it has a
    /// positive one (`0`'s is itself).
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

    /// The domain's values at `width` as closure proofs read them: its
    /// plain intervals on the value as a form of modulus 1, else its exact
    /// form (E15, E16), else the first atom without a form. Computed once
    /// per `analysis`.
    pub(crate) fn closure_form(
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

    /// At every width, the domain has a form that `holds` accepts with the
    /// width's type.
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

    /// Every exact result of `op` on valid operands (`rhs`) lies in the
    /// type at every width (E13): `op` cannot overflow, so its wrapping form
    /// computes it exactly. A zero divisor yields nothing here; the caller
    /// excludes it. The hulls of the operand parts, widened to `work`
    /// (E27), hold every valid value.
    pub(crate) fn fits(
        &self,
        op: ClosureOp,
        rhs: Rhs,
        work: usize,
    ) -> bool {
        return self.every_width(|width, ty, form| {
            if form.pieces.len() > MAX_PIECES {
                return false;
            }
            return self.operands.with(width, form, rhs.parts(work), |parts| {
                // E13 uses the interval hulls, not closure of wrapped values.
                let hulls = parts.hulls.get_or_init(|| {
                    let ranges = parts.raw.iter().map(|it| it.hull()).collect();
                    return IntervalSet::new(ranges);
                });
                return fits_in(op, rhs, ty, hulls);
            });
        });
    }

    /// The domain rejects, at every width, the value `value` gives for that
    /// width's type (0, `MIN`, -1), by exact membership (E14).
    pub(crate) fn excludes_in(
        &self,
        value: impl Fn(IntTy) -> Int,
    ) -> bool {
        return Width::ALL.into_iter().all(|width| {
            return !self.contains(value(self.subject.at(width)), width);
        });
    }
}

/// The analysis behind `ResolvedDomain::closure`, on the domain's exact
/// form `forms` at each pointer width, whose types are `types`, with at
/// most `work` operand part pairs: the operation is proven, refuted, or
/// unknown. Any width of type works, so typekin's own tests verify the
/// prover once on every domain of types narrower than `u8` (ADR 0005); the
/// caller has checked the evidence.
/// `operands` belongs to these same forms and types across all queries.
pub(crate) fn analyze(
    op: ClosureOp,
    rhs: Rhs,
    policy: Policy,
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
        parts: rhs.parts(work),
        congruent: evidenced(Rule::Congruences, op, policy, rhs),
        known: evidenced(Rule::KnownBits, op, policy, rhs),
    };
    // A width with the type and the form of an earlier one (every width of
    // a fixed-width type) has its verdict and its counterexamples.
    let same = Width::ALL.map(|width| {
        let index = width.index();
        return (0..index).find(|it| {
            let (one, other) = (types[*it], types[index]);
            return one.signed == other.signed
                && one.bits == other.bits
                && std::ptr::eq(forms[*it], forms[index]);
        });
    });
    let mut verdicts = Vec::<Result<(), (Int, Int)>>::with_capacity(3);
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
    let (width, (lo, hi)) = failures[0];
    return Closure::Unknown { lo, hi, width };
}

/// Every exact result of `op` on operands of `domain` (`rhs`) lies in `ty`
/// (E13); a zero divisor yields nothing here, which the caller excludes.
pub(crate) fn fits_in(
    op: ClosureOp,
    rhs: Rhs,
    ty: IntTy,
    domain: &IntervalSet,
) -> bool {
    let parts = domain
        .iter()
        .filter_map(|(lo, hi)| Part::new(*lo, *hi, ANY))
        .collect::<Vec<_>>();
    let left = split(&parts);
    let full;
    let right = match rhs {
        Rhs::SameDomain => left.as_slice(),
        Rhs::Full => {
            full = split(&[Part::full(ty)]);
            &full
        }
        Rhs::Shift | Rhs::Unary => &[],
    };
    let inside = |hull: Option<(Ext, Ext)>| {
        return hull.is_none_or(|(lo, hi)| {
            return Ext::Exact(ty.min) <= lo && hi <= Ext::Exact(ty.max);
        });
    };
    let divisors;
    let right = if op.divides() {
        divisors = without_zero(right);
        &divisors[..]
    }
    else {
        right
    };
    return left.iter().all(|a| match op.is_unary() {
        true => inside(unary(op, ty, a.hull())),
        false => right
            .iter()
            .all(|b| inside(binary(op, ty, a.hull(), b.hull()))),
    });
}

/// `node` as inclusive intervals on a value of `ty`, in any order; `None`
/// where some atom is not one.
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

/// The first atom of `node`, which `plain_intervals` rejects, that has no
/// form (`readable`): an `&&` of plain intervals is one atom, and a list
/// whose items each have one but which together have none is its own.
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

fn text(tokens: &TokenStream) -> String {
    let text = tokens.to_string().replace(" :: ", "::");
    return match text.strip_prefix("- ") {
        Some(rest) => format!("-{rest}"),
        None => text,
    };
}

/// `lo..hi` as written; a lower end that `!{c}` made exclusive (N8) adds
/// `& !{c}`.
fn render_range(
    lo: &Option<Bound>,
    hi: &Option<Bound>,
) -> String {
    let hi_part = |it: &Bound| {
        let op = if it.inclusive { "..=" } else { ".." };
        return format!("{op}{}", text(&it.tokens));
    };
    return match (lo, hi) {
        (Some(lo), Some(hi)) if lo.value == hi.value && lo.inclusive => {
            format!("{{{}}}", text(&lo.tokens))
        }
        (Some(lo), hi) => {
            let range = format!(
                "{}{}",
                text(&lo.tokens),
                hi.as_ref().map_or(String::from(".."), hi_part)
            );
            match lo.inclusive {
                true => range,
                false => format!("{range} & !{{{}}}", text(&lo.tokens)),
            }
        }
        (None, Some(hi)) => hi_part(hi),
        (None, None) => String::from(".."),
    };
}

/// Lists parenthesize what would otherwise mix `|` and `&` or follow an
/// image: nested lists, images, and ranges rendered with `& !{c}`.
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

/// A resolved node, approximately as written.
fn render(node: &RNode) -> String {
    let image = |operand: &Operand, values: String| {
        return match (operand.is_subject(), values.contains(" & ")) {
            (true, _) => values,
            (false, false) => format!("{} in {values}", operand.key.text()),
            (false, true) => format!("{} in ({values})", operand.key.text()),
        };
    };
    return match node {
        RNode::Const(value) => value.to_string(),
        RNode::Or(items) => items
            .iter()
            .map(render_operand)
            .collect::<Vec<_>>()
            .join(" | "),
        RNode::And(items) => items
            .iter()
            .map(render_operand)
            .collect::<Vec<_>>()
            .join(" & "),
        RNode::Not(inner) => format!("!({})", render(inner)),
        RNode::Interval { operand, lo, hi } => {
            image(operand, render_range(lo, hi))
        }
        RNode::Ne {
            operand, tokens, ..
        } => image(operand, format!("!{{{}}}", text(tokens))),
        RNode::Divisible {
            operand,
            tokens,
            negated,
            ..
        } => {
            let bang = if *negated { "!" } else { "" };
            image(operand, format!("{bang}mul({})", text(tokens)))
        }
        RNode::Predicate { name, .. } => name.to_string(),
    };
}

// =============================================================================
// Parts and congruences

/// What every value of a part leaves modulo a modulus (E17-E20): `Exact`
/// for a part of one value (modulus 0 in the lemmas), and a modulus of 1
/// (`ANY`) says nothing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Congruence {
    Exact(Int),
    Class { modulus: u128, residue: u128 },
}

const ANY: Congruence = Congruence::Class {
    modulus: 1,
    residue: 0,
};

impl Congruence {
    /// The modulus and a member: modulus 0 for an exact value.
    fn pair(self) -> (u128, Int) {
        return match self {
            Self::Exact(it) => (0, it),
            Self::Class { modulus, residue } => {
                (modulus, Int::NonNegative(residue))
            }
        };
    }

    /// `x ≡ value (mod modulus)`, `x = value` for modulus 0; `ANY` where
    /// `value` overflowed `Int`.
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

    /// E17: `a + b` and `a - b` modulo `gcd(m₁, m₂)`.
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

    /// E18: `a · b` modulo `gcd(m₁m₂, m₁x₂, m₂x₁)` for members `x₁`, `x₂`;
    /// for an exact `b = k` (E19) that is `m₁·|k|`. `ANY` where a product
    /// overflows.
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

    /// E20: wrapping subtracts multiples of `2^bits`, which keep a class
    /// whose modulus divides `2^bits` (a power of two up to it).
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

    /// E27: one congruence of two parts' values, `gcd(m₁, m₂, x₁ - x₂)`
    /// for members `x₁`, `x₂`: both classes lie in it.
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

/// The members of a congruence in `lo..=hi` (E16), whose ends are
/// members; an exact congruence has `lo = hi`.
#[derive(Clone, Copy, Debug)]
struct Part {
    lo: Int,
    hi: Int,
    congruence: Congruence,
}

impl Part {
    fn crosses_zero(&self) -> bool {
        return self.lo.is_negative() && !self.hi.is_negative();
    }

    /// The members of `congruence` in `lo..=hi`, the ends tightened to
    /// members; one member makes it exact. `None` without members.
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

    /// Every value of `ty`.
    fn full(ty: IntTy) -> Self {
        return Self::new(ty.min, ty.max, ANY).expect("a type has values");
    }

    fn hull(self) -> (Int, Int) {
        return (self.lo, self.hi);
    }

    /// E21: every member lies in the target `form` of `ty`: ends that are
    /// no members refute it, a plain range inside one piece of a form of
    /// modulus 1 holds it, and otherwise the subset check of `Within` proofs
    /// (E11) decides, on the target's pieces as it takes them (`target`).
    fn within(
        self,
        form: &Form,
        target: &OnceCell<Vec<within::Piece>>,
        ty: IntTy,
    ) -> bool {
        if !form.contains(self.lo) || !form.contains(self.hi) {
            return false;
        }
        let (source_modulus, residue) = match self.congruence {
            Congruence::Exact(_) => return true,
            Congruence::Class { modulus, residue } => (modulus, residue),
        };
        // Members inside the part that are no members of the form refute
        // it before the walk.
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
        let value = |it: Int| (it.is_negative(), it.magnitude());
        let piece = [
            (
                residue,
                self.lo.is_negative(),
                self.lo.magnitude(),
                self.hi.is_negative(),
                self.hi.magnitude(),
            ),
        ];
        return matches!(
            within::subset(
                (source_modulus, &piece),
                (form.modulus, target.get_or_init(|| form.data())),
                value(ty.min),
                value(ty.max),
            ),
            within::Verdict::Proven
        );
    }

    /// The part narrowed to the values `bits` allows (E26): their hull,
    /// and their class where the part has none.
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

/// The pieces of `form` as parts (E16).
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

/// E27: the pieces of `form` as at most `count` parts, merged across the
/// nearest gaps (overlapping pieces of different residues first, ties from
/// the lowest): each merged part is the hull of its pieces in their joined
/// congruence, so it holds every member of each.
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

/// One resolved domain owns this cache. Widths sharing a form and type
/// use the first width's entry. Budgets that do not widen share it too.
#[derive(Clone, Default)]
pub(crate) struct OperandCache(RefCell<Vec<(Width, usize, Prepared)>>);

impl OperandCache {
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

/// Shifts read the original hulls. Other operations split at zero (E1),
/// and only division and remainder exclude zero from the right (E3).
#[derive(Clone)]
struct Prepared {
    raw: Vec<Part>,
    signed: OnceCell<Option<Vec<Part>>>,
    divisors: OnceCell<Vec<Part>>,
    hulls: OnceCell<IntervalSet>,
    full: OnceCell<Vec<Part>>,
    full_divisors: OnceCell<Vec<Part>>,
}

impl Prepared {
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

/// The bits every value of a part has in common, in the two's-complement
/// pattern of its type (E22-E24, E26): `zeros` clear, `ones` set; a bit in
/// neither is unknown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct KnownBits {
    zeros: u128,
    ones: u128,
}

impl KnownBits {
    /// E22: the bits a sign-homogeneous part fixes. Its patterns are
    /// ordered as its values, so every one agrees with both ends above the
    /// highest bit where they differ; and a class whose modulus `2^t`
    /// divides fixes the low `t` bits to its residue's.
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
            let low = (1u128 << modulus.trailing_zeros().min(ty.bits - 1)) - 1;
            let low = match modulus.trailing_zeros() >= ty.bits {
                true => mask,
                false => low,
            };
            known |= low;
            ones |= residue & low;
        }
        return Self {
            zeros: known & !ones,
            ones,
        };
    }

    /// E23: a bit of `a & b` is set where both are, clear where either is.
    fn and(
        self,
        that: Self,
    ) -> Self {
        return Self {
            zeros: self.zeros | that.zeros,
            ones: self.ones & that.ones,
        };
    }

    /// E23: a bit of `a | b` is set where either is, clear where both are.
    fn or(
        self,
        that: Self,
    ) -> Self {
        return Self {
            zeros: self.zeros & that.zeros,
            ones: self.ones | that.ones,
        };
    }

    /// E23: a bit of `a ^ b` is known where both are.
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

    /// What two sets of values both fix (E24: over every amount).
    fn join(
        self,
        that: Self,
    ) -> Self {
        return Self {
            zeros: self.zeros & that.zeros,
            ones: self.ones & that.ones,
        };
    }

    /// E24: the bits after a shift by `amount`, at most the width. A right
    /// shift of a signed type fills with the sign bit, of an unsigned one
    /// with zeros; a left shift fills the low bits with zeros and loses
    /// the high ones.
    fn shifted(
        self,
        op: ClosureOp,
        amount: u32,
        ty: IntTy,
    ) -> Self {
        let mask = ty.mask();
        let shift = |it: u128| match op.shifts_left() {
            true => it.checked_shl(amount).unwrap_or(0) & mask,
            false => it.checked_shr(amount).unwrap_or(0),
        };
        let (mut zeros, mut ones) = (shift(self.zeros), shift(self.ones));
        let filled = match op.shifts_left() {
            true => 1u128.checked_shl(amount).unwrap_or(0).wrapping_sub(1),
            false => mask & !mask.checked_shr(amount).unwrap_or(0),
        };
        let sign = 1u128 << (ty.bits - 1);
        match (op.shifts_left() || !ty.signed, self.ones & sign != 0) {
            (true, _) => zeros |= filled & mask,
            (false, true) => ones |= filled,
            (false, false) if self.zeros & sign != 0 => zeros |= filled,
            (false, false) => {}
        }
        return Self { zeros, ones };
    }

    /// E26: the values with these bits: their hull (a known sign bit
    /// orders the patterns as the values; an unknown one puts the negative
    /// half first), and their class modulo `2^t` for the `t` lowest bits,
    /// all known.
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

/// E25: `x << s` on a sign-homogeneous part `lo..=hi` over the amounts
/// `min..=max`: where every `x · 2^s` lies in the type, no bit is lost and
/// the shift is that product, monotone in `x` and, by the sign, in `s`;
/// otherwise any value of the type.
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

struct Analysis<'a> {
    op: ClosureOp,
    rhs: Rhs,
    policy: Policy,
    /// The subject's type at each pointer width.
    types: [IntTy; Width::COUNT],
    /// The domain's exact form per pointer width: the operands' values and
    /// the target of the results.
    forms: [&'a Form; Width::COUNT],
    /// The most parts an operand of the domain may have (E27).
    parts: usize,
    /// Written evidence covers the congruence rules (`Rule::Congruences`).
    congruent: bool,
    /// Written evidence covers the known-bits rules (`Rule::KnownBits`).
    known: bool,
}

impl Analysis<'_> {
    /// Shifts take unsplit amounts; other binary operations borrow the
    /// same sign-split parts as the left operand or the whole primitive.
    fn rhs_parts<'a>(
        &self,
        ty: IntTy,
        parts: &'a Prepared,
    ) -> &'a [Part] {
        let (rhs, divisors) = match self.rhs {
            Rhs::SameDomain if self.op.is_shift() => return &parts.raw,
            Rhs::SameDomain => (parts.split(), &parts.divisors),
            Rhs::Full => {
                let full = parts.full.get_or_init(|| {
                    return split(&[Part::full(ty)]);
                });
                (full.as_slice(), &parts.full_divisors)
            }
            Rhs::Shift => {
                return &[
                    Part {
                        lo: Int::NonNegative(0),
                        hi: Int::NonNegative(u128::MAX),
                        congruence: ANY,
                    },
                ];
            }
            Rhs::Unary => return &[],
        };
        if self.op.divides() {
            return divisors.get_or_init(|| without_zero(rhs));
        }
        return rhs;
    }

    /// `Ok` when every result at this width is valid; otherwise the hull of
    /// the possible results.
    fn prove(
        &self,
        width: Width,
        operands: &OperandCache,
    ) -> Result<(), (Int, Int)> {
        let ty = self.types[width.index()];
        let form = self.forms[width.index()];
        // Every operation yields a value of the type, if any.
        if form.pieces.is_empty() || form.interval() == Some((ty.min, ty.max)) {
            return Ok(());
        }
        // Above the pieces a form may have, no proof: such a domain is a
        // roster or many intervals written out (E27).
        if form.pieces.len() > MAX_PIECES {
            return Err((ty.min, ty.max));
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
        return Err((lo, hi));
    }

    /// The result parts within the type, one or more per operand pair.
    fn results(
        &self,
        ty: IntTy,
        lhs: &[Part],
        rhs: &[Part],
    ) -> Vec<Part> {
        let mut result = Vec::new();

        if self.op.is_shift() {
            let amounts =
                IntervalSet::new(rhs.iter().map(|it| it.hull()).collect());
            let Some((min, max)) = self.amounts(ty, &amounts)
            else {
                return result;
            };
            for part in lhs {
                let (lo, hi) = part.hull();
                let (lo, hi) = match (self.op.shifts_left(), lo.is_negative()) {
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
            if self.op.is_unary() {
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

    /// The known bits of `a op b` for a bit operation where written
    /// evidence covers them (E22, E23), else none.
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
            ClosureOp::BitAnd => Some(a.and(b)),
            ClosureOp::BitOr => Some(a.or(b)),
            ClosureOp::BitXor => Some(a.xor(b)),
            _ => None,
        };
    }

    /// The congruence of `a op b` where written evidence covers it, else
    /// none.
    fn congruence(
        &self,
        a: Congruence,
        b: Congruence,
    ) -> Congruence {
        if !self.congruent {
            return ANY;
        }
        return match self.op {
            ClosureOp::Add => a.add(b, false),
            ClosureOp::Sub => a.add(b, true),
            ClosureOp::Mul => a.mul(b),
            _ => ANY,
        };
    }

    /// Effective shift amounts `min..=max`; `None` when no amount yields a
    /// value.
    fn amounts(
        &self,
        ty: IntTy,
        rhs: &IntervalSet,
    ) -> Option<(u32, u32)> {
        let bits = Int::NonNegative(ty.bits as u128);
        let last = Int::NonNegative(ty.bits as u128 - 1);
        let in_range = |(lo, hi): &(Int, Int)| {
            return !lo.is_negative() && *hi <= last;
        };
        let small = |it: Int| it.magnitude() as u32;
        let ranges = match (self.op.unbounded(), self.policy) {
            // Masked: any amount below the width unless all are already.
            (false, Policy::Wrapping) => match rhs.iter().all(in_range) {
                true => rhs.to_vec(),
                false => vec![(Int::NonNegative(0), last)],
            },
            (false, _) => rhs
                .iter()
                .map(|(lo, hi)| {
                    ((*lo).max(Int::NonNegative(0)), (*hi).min(last))
                })
                .filter(|(lo, hi)| lo <= hi)
                .collect(),
            // Amounts at or beyond the width, and negative ones, act as the
            // width itself.
            (true, _) => rhs
                .iter()
                .flat_map(|(lo, hi)| {
                    let mut parts = Vec::with_capacity(2);
                    if lo.is_negative() {
                        parts.push((bits, bits));
                    }
                    if !hi.is_negative() {
                        parts.push((
                            (*lo).max(Int::NonNegative(0)).min(bits),
                            (*hi).min(bits),
                        ));
                    }
                    return parts;
                })
                .collect(),
        };
        let min = ranges.iter().map(|it| it.0).min()?;
        let max = ranges.iter().map(|it| it.1).max()?;
        return Some((small(min), small(max)));
    }

    /// Applies the policy to a raw hull and its congruence (E8, E20).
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
        if !self.op.overflows()
            || self.policy == Policy::Checked
            || (min <= lo && hi <= max)
        {
            if inner {
                push(inner_lo.exact(), inner_hi.exact(), congruence);
            }
            return;
        }
        if self.policy == Policy::Saturating {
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
        // Signed `MIN / -1`, `-MIN`, and `abs(MIN)` are exactly MAX + 1 and
        // wrap to MIN; nothing else of these operations overflows.
        let above = ty.max.successor().map(Ext::Exact);
        if matches!(
            self.op,
            ClosureOp::Div
                | ClosureOp::DivEuclid
                | ClosureOp::Neg
                | ClosureOp::Abs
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
        // Wrapped: any value of the type, in the wrapped class (E20).
        push(ty.min, ty.max, congruence.wrapped(ty));
    }

    // -------------------------------------------------------------------------
    // Counterexamples

    /// Values near the type's ends and zero, and near the ends of the
    /// domain's pieces (`neighbors`: also just outside them), that
    /// `admits` accepts.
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

    fn refute(
        &self,
        width: Width,
    ) -> Option<Closure> {
        let ty = self.types[width.index()];
        let form = &self.forms[width.index()];
        let member = |it: Int| form.contains(it);
        let lhs = self.candidates(width, ty, false, member);
        let rhs = match self.rhs {
            Rhs::Unary => vec![None],
            Rhs::Shift => (0..=ty.bits as u128 + 1)
                .map(|it| Some(Int::NonNegative(it)))
                .collect(),
            Rhs::SameDomain => self
                .candidates(width, ty, false, member)
                .into_iter()
                .map(Some)
                .collect(),
            Rhs::Full => self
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
                (Rhs::SameDomain, Some(it)) => form.contains(it),
                (Rhs::Full, Some(it)) => ty.contains(it),
                (Rhs::Shift, Some(it)) => !it.is_negative(),
                (Rhs::Unary, None) => true,
                _ => false,
            };
            return form.contains(lhs)
                && rhs_valid
                && eval(self.op, self.policy, ty, lhs, rhs) == Some(result)
                && !form.contains(result);
        });
    }
}

/// Splits parts at zero so every part has one sign (E1, E16).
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

/// A divisor's sign-split parts without zero, which yields nothing (E3).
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

/// Exact results at the corners of a sign-split pair.
fn corners(
    op: ClosureOp,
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

/// Raw result hull of a binary operation on a sign-split pair; `None` when
/// the pair yields no value.
fn binary(
    op: ClosureOp,
    ty: IntTy,
    a: (Int, Int),
    b: (Int, Int),
) -> Option<(Ext, Ext)> {
    return match op {
        // Monotone in each operand (bilinear for `*`): corners are exact.
        ClosureOp::Add
        | ClosureOp::Sub
        | ClosureOp::Mul
        | ClosureOp::Div
        | ClosureOp::DivEuclid
        | ClosureOp::Midpoint => corners(op, ty, a, b),
        ClosureOp::Rem | ClosureOp::RemEuclid => rem_hull(op, a, b),
        ClosureOp::BitAnd => Some(bitand_hull(a, b)),
        ClosureOp::BitOr => Some(bitor_hull(a, b)),
        ClosureOp::BitXor => Some(bitxor_hull(a, b)),
        _ => unreachable!("{op:?} is not a binary operation"),
    };
}

fn rem_hull(
    op: ClosureOp,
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
        // |a| < |b|: the remainder is `a` itself.
        (false, _) if ah.magnitude() < b_min => Some((point(al), point(ah))),
        (false, _) => {
            Some((point(Int::NonNegative(0)), point(ah.min(b_max_less))))
        }
        (true, ClosureOp::Rem) if al.magnitude() < b_min => {
            Some((point(al), point(ah)))
        }
        (true, ClosureOp::Rem) => Some((
            point(Int::from_sign_magnitude(
                true,
                al.magnitude().min(b_max - 1),
            )),
            point(Int::NonNegative(0)),
        )),
        // |a| <= |b|: the remainder is `a + |b|`.
        (true, _) if al.magnitude() <= b_min => Some((
            sum(al.checked_add(b_min_int)),
            sum(ah.checked_add(Int::NonNegative(b_max))),
        )),
        (true, _) => Some((point(Int::NonNegative(0)), point(b_max_less))),
    };
}

fn bitand_hull(
    (al, ah): (Int, Int),
    (bl, bh): (Int, Int),
) -> (Ext, Ext) {
    let point = |it: Int| Ext::Exact(it);
    return match (al.is_negative(), bl.is_negative()) {
        (false, false) => (point(Int::NonNegative(0)), point(ah.min(bh))),
        (false, true) => (point(Int::NonNegative(0)), point(ah)),
        (true, false) => (point(Int::NonNegative(0)), point(bh)),
        // Bits above both lower bounds' ones stay set.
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

/// `a ^ b = !(a ^ !b)`, and `!x` of a negative is non-negative.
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

/// Raw result hull of a unary operation on a sign-split interval.
fn unary(
    op: ClosureOp,
    ty: IntTy,
    (lo, hi): (Int, Int),
) -> Option<(Ext, Ext)> {
    return match op {
        ClosureOp::Neg => {
            Some((Ext::Exact(hi.negate()), Ext::Exact(lo.negate())))
        }
        ClosureOp::Not => Some((
            Ext::Exact(ty.wrap(!hi.pattern())),
            Ext::Exact(ty.wrap(!lo.pattern())),
        )),
        ClosureOp::Abs => Some(match lo.is_negative() {
            false => (Ext::Exact(lo), Ext::Exact(hi)),
            true => (Ext::Exact(hi.negate()), Ext::Exact(lo.negate())),
        }),
        ClosureOp::Isqrt => {
            Some((Ext::Exact(lo.isqrt()?), Ext::Exact(hi.isqrt()?)))
        }
        _ => unreachable!("{op:?} is not a unary operation"),
    };
}
