//! The valid values of an integer type as a list of ranges.
//!
//! `1..=100 & !{50}` becomes `1..=49` and `51..=100`. The macro needs this list
//! for many things. The most important one is a `Within` friend: is every value
//! of one type also valid for another one? For ranges that is easy to answer.
//!
//! A domain can also repeat, as in `mul(3)`. Then there is a list for each
//! remainder. For `1..=10 & !mul(3)` the values with remainder 1 go from 1 to
//! 10, and those with remainder 2 from 2 to 8.
//!
//! # How it is made
//!
//! Testing all values of a `u64` would take too long. But the answer can only
//! change at a few places. For `1..=100 & !{50}` these are 1, 50, 51 and 101.
//! So it is enough to test one value between each two of them. If the domain
//! repeats, that is one value for each remainder.
//!
//! This doesn't always work. `count_ones in {3}` changes all the time, and a
//! domain that calls your own functions could do anything. Then there is no
//! list, and `Opaque` says why.
//!
//! The proof itself is `int_within` in `typekin-proof`. For primitives the
//! macro runs it. For your own types the compiler does, because only it can see
//! both types.

use std::borrow::Cow;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::Write as _;
use std::ops::Bound as Limit;

use proc_macro2::{
    Literal,
    TokenStream,
};
use typekin_proof::internal::int_within::{
    self,
    Verdict,
};
use typekin_proof::{
    IntPiece,
    IntValue,
};

use crate::domain::int::{
    LensKind,
    Operand,
    RNode,
    ResolvedDomain,
    eval,
    test_holds,
};
use crate::domain::int_closure::plain_intervals;
use crate::domain::syntax::Function;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::lib::{
    Named as _,
    ValidationCfg,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::values::{
    FnName,
    Int,
    IntTy,
    IntervalSet,
    N,
    Width,
};

/// If a domain only repeats after more values than this, it gets no list. There
/// would be too many remainders to check.
pub(crate) const MAX_MODULUS: u128 = 1024;
/// A domain that needs more tests than this gets no list. Otherwise the macro
/// would be slow.
pub(crate) const MAX_EVALUATIONS: u128 = 65_536;
/// A domain with more ranges than this gets no list. Otherwise the generated
/// code would be very long.
pub(crate) const MAX_PIECES: usize = 256;

/// One range: `lo`, `lo + modulus`, and so on, up to `hi`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Piece {
    pub(crate) residue: u128,
    pub(crate) lo: Int,
    pub(crate) hi: Int,
}

/// All valid values for one width. They are sorted by remainder and then by
/// value. The ranges don't overlap or touch, and both ends of a range are valid
/// values themselves.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Form {
    pub(crate) modulus: u128,
    pub(crate) pieces: Vec<Piece>,
}

/// Why there is no list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Opaque {
    /// The domain calls your own functions. This is what you wrote.
    Callbacks(String),
    /// It uses a method whose results follow no simple rule, such as
    /// `count_ones`.
    Lens(FnName),
    /// It uses `isqrt in mul(…)`.
    IsqrtMultiples,
    /// It only repeats after this many values, which is more than
    /// `MAX_MODULUS`.
    Modulus(u128),
    /// It needs this many tests, which is more than `MAX_EVALUATIONS`.
    Evaluations(u128),
    /// It has more ranges than `MAX_PIECES`.
    Pieces,
    /// It is a `packed` type, which is checked by a generated function.
    Packed,
}

impl Opaque {
    /// The reason for a domain with these functions.
    pub(crate) fn callbacks(callbacks: &[Function]) -> Self {
        let callbacks = callbacks
            .iter()
            .map(|it| it.written.as_str())
            .collect::<Vec<_>>();
        return Self::Callbacks(callbacks.join(", "));
    }

    /// The reason as an error message about the type `ty`.
    pub(crate) fn describe(
        &self,
        ty: &str,
    ) -> String {
        return match self {
            Self::Callbacks(callbacks) => format!(
                "the domain of {ty} calls {callbacks}, opaque to subdomain \
                proofs"
            ),
            Self::Lens(function) => format!(
                "the domain of {ty} uses {}, which is opaque to subdomain \
                proofs",
                function.name()
            ),
            Self::IsqrtMultiples => format!(
                "the domain of {ty} uses isqrt with mul, which is opaque to \
                subdomain proofs"
            ),
            Self::Modulus(modulus) => format!(
                "the domain of {ty} repeats with period {modulus}, above the \
                subdomain proof limit of {MAX_MODULUS}"
            ),
            Self::Evaluations(evaluations) => format!(
                "the domain of {ty} needs {evaluations} evaluations, above \
                the subdomain proof limit of {MAX_EVALUATIONS}"
            ),
            Self::Pieces => format!(
                "the domain of {ty} has more than {MAX_PIECES} pieces, the \
                subdomain proof limit"
            ),
            Self::Packed => format!(
                "{ty} is a packed record, whose validation of unclaimed bits \
                and fields is opaque to subdomain proofs"
            ),
        };
    }

    /// The same without the type.
    pub(crate) fn cause(&self) -> String {
        return match self {
            Self::Callbacks(callbacks) => {
                format!("the domain calls `{callbacks}`")
            }
            Self::Lens(function) => {
                format!("the domain uses `{}`", function.name())
            }
            Self::IsqrtMultiples => {
                "the domain uses `isqrt` with `mul`".to_string()
            }
            Self::Modulus(modulus) => format!(
                "the domain repeats with period {modulus}, above the limit \
                of {MAX_MODULUS}"
            ),
            Self::Evaluations(evaluations) => format!(
                "the domain needs {evaluations} evaluations, above the limit \
                of {MAX_EVALUATIONS}"
            ),
            Self::Pieces => format!(
                "the domain has more than {MAX_PIECES} pieces, the limit"
            ),
            Self::Packed => {
                "a packed record's validation is opaque".to_string()
            }
        };
    }
}

impl Form {
    /// Every value of the type.
    pub(crate) fn full(
        subject: N,
        width: Width,
    ) -> Self {
        let (lo, hi) = subject.bounds_for_pointer_width(width);
        return Self {
            modulus: 1,
            pieces: vec![Piece { residue: 0, lo, hi }],
        };
    }

    /// These ranges, without remainders.
    pub(crate) fn of_intervals(intervals: &IntervalSet) -> Self {
        return Self {
            modulus: 1,
            pieces: intervals
                .iter()
                .map(|&(lo, hi)| Piece { residue: 0, lo, hi })
                .collect(),
        };
    }

    /// The ranges as `typekin-proof` needs them. They are sorted by their
    /// start.
    ///
    /// If possible, several remainders are combined. The even numbers can be
    /// remainders 0, 2 and 4 of 6, but "every second number" is shorter.
    pub(crate) fn data(&self) -> Vec<IntPiece> {
        // No two ranges start at the same value.
        let mut rest = self
            .pieces
            .iter()
            .map(|it| (it.lo, it.hi))
            .collect::<BTreeMap<_, _>>();
        let mut present = vec![false; self.modulus as usize];
        for piece in &self.pieces {
            present[piece.residue as usize] = true;
        }
        let mut pieces = Vec::new();
        for step in 1..self.modulus {
            if !self.modulus.is_multiple_of(step) {
                continue;
            }
            // These can only be combined if all of them are there.
            let whole = (0..step as usize)
                .map(|it| {
                    present[it..].iter().step_by(step as usize).all(|it| *it)
                })
                .collect::<Vec<_>>();
            for piece in &self.pieces {
                if !whole[(piece.residue % step) as usize] {
                    continue;
                }
                let Some(hi) = self.joined(&rest, piece.lo, step)
                else {
                    continue;
                };
                for index in 0..self.modulus / step {
                    let offset = Int::NonNegative(index * step);
                    let lo = piece.lo.checked_add(offset);
                    rest.remove(&lo.expect("a joined start"));
                }
                pieces.push((piece.lo, hi, step));
            }
        }
        pieces.extend(rest.into_iter().map(|(lo, hi)| {
            // A single value has no step.
            let step = if lo == hi { 1 } else { self.modulus };
            return (lo, hi, step);
        }));
        pieces.sort_unstable_by_key(|it| it.0);
        return pieces
            .into_iter()
            .map(|(lo, hi, step)| {
                return IntPiece {
                    lo: lo.into(),
                    hi: hi.into(),
                    step,
                };
            })
            .collect();
    }

    /// Whether the ranges from `lo` on can be combined into one with a smaller
    /// step. If so, this returns its end. All of them must be there, and they
    /// must end close together.
    fn joined(
        &self,
        rest: &BTreeMap<Int, Int>,
        lo: Int,
        step: u128,
    ) -> Option<Int> {
        let count = self.modulus / step;
        let end = |index| {
            let lo = lo.checked_add(Int::NonNegative(index * step))?;
            return rest.get(&lo).copied();
        };
        // Usually the last one is missing, so look there first.
        let last = end(count - 1)?;
        let (mut least, mut greatest) = (last, last);
        for index in 0..count - 1 {
            let hi = end(index)?;
            (least, greatest) = (least.min(hi), greatest.max(hi));
        }
        let apart = greatest.checked_sub(least)?.magnitude();
        return (apart < self.modulus).then_some(greatest);
    }

    /// The code that the type publishes: `IntForm::new(&[…])`.
    pub(crate) fn published(
        &self,
        facet: Option<&Facet>,
    ) -> TokenStream {
        let form = Facet::proof(facet, "IntForm");
        let pieces = self.borrowed(facet);
        return quote! { #form::new(#pieces) };
    }

    /// The ranges as code: `&[…]`.
    pub(crate) fn borrowed(
        &self,
        facet: Option<&Facet>,
    ) -> TokenStream {
        let ty = Facet::proof(facet, "IntPiece");
        let end = |it: IntValue| {
            let magnitude = Literal::u128_unsuffixed(it.magnitude);
            return match it.negative {
                true => quote! { -#magnitude },
                false => quote! { #magnitude },
            };
        };
        let pieces = self.data().into_iter().map(|it| {
            let (lo, hi) = (end(it.lo), end(it.hi));
            let step = (it.step != 1).then(|| {
                let step = Literal::u128_unsuffixed(it.step);
                return quote! { .with_step(#step) };
            });
            return match Int::from(it.hi) > Int::from_i128(i128::MAX) {
                true => quote! { #ty::gte0(#lo, #hi) #step },
                false => quote! { #ty::new(#lo, #hi) #step },
            };
        });
        return quote! { &[#(#pieces),*] };
    }

    /// The smallest and the largest value. `None` if there are none.
    pub(crate) fn hull(&self) -> Option<(Int, Int)> {
        let lo = self.pieces.iter().map(|it| it.lo).min()?;
        let hi = self.pieces.iter().map(|it| it.hi).max()?;
        return Some((lo, hi));
    }

    /// Whether there are at most `limit` values.
    pub(crate) fn has_at_most(
        &self,
        limit: u128,
    ) -> bool {
        let mut count = 0u128;
        for piece in &self.pieces {
            let gap = piece.hi.checked_sub(piece.lo).expect("type values fit");
            count = count
                .saturating_add(gap.magnitude() / self.modulus)
                .saturating_add(1);
            if count > limit {
                return false;
            }
        }
        return true;
    }

    /// The same as `hull`, but only if there are no gaps. It counts the values
    /// to find out.
    pub(crate) fn interval(&self) -> Option<(Int, Int)> {
        let (lo, hi) = self.hull()?;
        // One less than the number of values. The number of all `u128` values
        // doesn't fit into a `u128`.
        let steps = self
            .pieces
            .iter()
            .try_fold(0u128, |steps, it| {
                let gap = it.hi.checked_sub(it.lo).expect("type values fit");
                return steps.checked_add(gap.magnitude() / self.modulus);
            })?
            .checked_add(self.pieces.len() as u128 - 1)?;
        let span = hi.checked_sub(lo).expect("type values fit").magnitude();
        return (steps == span).then_some((lo, hi));
    }

    /// Whether `value` is in the list.
    pub(crate) fn contains(
        &self,
        value: Int,
    ) -> bool {
        let residue = value
            .checked_rem_euclid(Int::NonNegative(self.modulus))
            .expect("a nonzero modulus")
            .magnitude();
        let after = self
            .pieces
            .partition_point(|it| (it.residue, it.lo) <= (residue, value));
        return after.checked_sub(1).is_some_and(|it| {
            let piece = &self.pieces[it];
            return piece.residue == residue && value <= piece.hi;
        });
    }
}

/// Whether every value of `source` is also in `target`. `min` and `max` are the
/// limits of the primitive.
pub(crate) fn subset(
    source: &Form,
    target: &Form,
    (min, max): (Int, Int),
) -> Verdict {
    return int_within::subset(
        &source.data(),
        &target.data(),
        min.into(),
        max.into(),
    );
}

/// The first error. If it is not the same for every width, the message says
/// which width it is.
fn first_failure(verdicts: &[Option<String>; Width::COUNT]) -> Option<String> {
    let position = verdicts.iter().position(Option::is_some)?;
    let text = verdicts[position].clone().expect("a failing verdict");
    return match verdicts.iter().all(|it| *it == verdicts[position]) {
        true => Some(text),
        false => Some(format!(
            "{text} at {}-bit pointer width",
            Width::ALL[position]
        )),
    };
}

impl ValidationCfg {
    /// The valid values of a type. Without a domain, these are all of them.
    pub(crate) fn form(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Form, Opaque> {
        return self.form_at(subject, width).map(Cow::into_owned);
    }

    /// The same without a copy.
    fn form_at(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Cow<'_, Form>, Opaque> {
        if !self.callbacks.is_empty() {
            return Err(Opaque::callbacks(&self.callbacks));
        }
        return self.set_form(subject, width);
    }

    /// The same, but it ignores your own functions. So some of the values may
    /// not be valid.
    pub(crate) fn set_form(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Cow<'_, Form>, Opaque> {
        return match self.resolved() {
            Some(domain) => domain
                .values(width)
                .map(Cow::Borrowed)
                .map_err(Opaque::clone),
            None => Ok(Cow::Owned(Form::full(subject, width))),
        };
    }

    /// The smallest and the largest valid value. `None` if there are none.
    pub(crate) fn hull(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Option<(Int, Int)>, Opaque> {
        return Ok(self.form_at(subject, width)?.hull());
    }

    /// The smallest and the largest value for each width, if there are no gaps.
    /// Otherwise an error that says why. A type can bring its own reason
    /// (`opaque`).
    pub(crate) fn interval_hulls(
        &self,
        subject: N,
        opaque: Option<&Opaque>,
    ) -> Result<[(Int, Int); Width::COUNT], String> {
        let hulls = Width::ALL.map(|width| {
            let form = self
                .form_at(subject, width)
                .map_err(|it| opaque.unwrap_or(&it).cause())?;
            if form.pieces.is_empty() {
                return Err("the domain admits no value".to_string());
            }
            return form
                .interval()
                .ok_or_else(|| "the domain is not one interval".to_string());
        });
        let verdicts = hulls.each_ref().map(|it| it.as_ref().err().cloned());
        return match first_failure(&verdicts) {
            Some(cause) => Err(cause),
            None => Ok(hulls.map(|it| it.expect("every hull is found"))),
        };
    }
}

impl ResolvedDomain {
    /// The valid values, or why there is no list. They are only computed once.
    pub(crate) fn values(
        &self,
        width: Width,
    ) -> Result<&Form, &Opaque> {
        let index = self.analysis(width);
        return self.forms[index]
            .get_or_init(|| self.node_values(&self.per_width[index], width))
            .as_ref();
    }

    /// The ranges as text, such as `1..=49 | 51..=100`. `None` if they can't be
    /// written like that, or if they are not the same for every width.
    pub(crate) fn interval_text(&self) -> Option<String> {
        let render = |width| {
            let form = self.values(width).ok()?;
            if form.modulus != 1 || form.pieces.is_empty() {
                return None;
            }
            let (min, max) = self.subject.bounds_for_pointer_width(width);
            let mut text = String::new();
            for &Piece { lo, hi, .. } in &form.pieces {
                if !text.is_empty() {
                    text.push_str(" | ");
                }
                match (lo == min, hi == max) {
                    (true, true) => return None,
                    _ if lo == hi => write!(text, "{{{lo}}}"),
                    (true, false) => write!(text, "..={hi}"),
                    (false, true) => write!(text, "{lo}.."),
                    (false, false) => write!(text, "{lo}..={hi}"),
                }
                .unwrap();
            }
            return Some(text);
        };
        let [
            first,
            rest @ ..,
        ] = Width::ALL;
        let text = render(first)?;
        for width in rest {
            if self.analysis(width) != self.analysis(first)
                && render(width)? != text
            {
                return None;
            }
        }
        return Some(text);
    }

    /// Makes the list for a domain. If it only consists of ranges, nothing has
    /// to be tested.
    pub(crate) fn node_values(
        &self,
        node: &RNode,
        width: Width,
    ) -> Result<Form, Opaque> {
        let (starts, modulus) = self.node_segments(node, width)?;
        let evaluations = (starts.len() as u128).saturating_mul(modulus);
        if evaluations > MAX_EVALUATIONS {
            return Err(Opaque::Evaluations(evaluations));
        }
        let ty = self.subject.at(width);
        let pieces = match plain_intervals(node, ty) {
            Some(intervals) => {
                Form::of_intervals(&IntervalSet::new(intervals)).pieces
            }
            None => sample(node, width, (&starts, ty.max), modulus)?,
        };
        if pieces.len() > MAX_PIECES {
            return Err(Opaque::Pieces);
        }
        return Ok(Form { modulus, pieces });
    }

    /// For tests: the places where the answer can change, and after how many
    /// values the domain repeats.
    #[cfg(test)]
    #[testable::testable]
    fn segments(
        &self,
        width: Width,
    ) -> Result<(Vec<Int>, u128), Opaque> {
        return self.node_segments(&self.per_width[width.index()], width);
    }

    /// The places where the answer can change, starting with the smallest value
    /// of the type. Also after how many values the domain repeats.
    fn node_segments(
        &self,
        node: &RNode,
        width: Width,
    ) -> Result<(Vec<Int>, u128), Opaque> {
        let ty = self.subject.at(width);
        let mut shape = Shape {
            breakpoints: BTreeSet::new(),
            period: 1,
            ty,
            width,
        };
        shape.visit(node)?;
        let mut starts = vec![ty.min];
        starts.extend(
            shape
                .breakpoints
                .range((Limit::Excluded(ty.min), Limit::Included(ty.max)))
                .copied(),
        );
        return Ok((starts, shape.period));
    }
}

/// Collects the places where the answer can change (`breakpoints`), and after
/// how many values the domain repeats (`period`).
struct Shape {
    breakpoints: BTreeSet<Int>,
    period: u128,
    /// The value type at `width`.
    ty: IntTy,
    width: Width,
}

impl Shape {
    /// Adds a place. `None` is beyond all values, so it doesn't matter.
    fn at(
        &mut self,
        value: Option<Int>,
    ) {
        if let Some(value) = value {
            self.breakpoints.insert(value);
        }
    }

    /// Adds something that repeats, such as `mul(3)`. `mul(4) & mul(6)` repeats
    /// after 12 values.
    fn repeat(
        &mut self,
        period: u128,
    ) -> Result<(), Opaque> {
        if period > MAX_MODULUS {
            return Err(Opaque::Modulus(period));
        }
        let divisor = int_within::gcd(self.period, period);
        self.period = self.period / divisor * period;
        if self.period > MAX_MODULUS {
            return Err(Opaque::Modulus(self.period));
        }
        return Ok(());
    }

    /// Collects everything from a domain.
    fn visit(
        &mut self,
        node: &RNode,
    ) -> Result<(), Opaque> {
        return match node {
            RNode::Const(_) => Ok(()),
            RNode::Or(items) | RNode::And(items) => {
                items.iter().try_for_each(|it| self.visit(it))
            }
            RNode::Not(inner) => self.visit(inner),
            RNode::Predicate { function, .. } => {
                self.predicate(*function);
                Ok(())
            }
            RNode::Interval { operand, .. }
            | RNode::Ne { operand, .. }
            | RNode::Divisible { operand, .. } => self.leaf(node, operand),
        };
    }

    /// The same for a test such as `is_power_of_two`.
    fn predicate(
        &mut self,
        function: FnName,
    ) {
        let zero = Int::NonNegative(0);
        if function == FnName::IsPowerOfTwo {
            for exponent in 0..self.ty.bits {
                let power = Int::NonNegative(1 << exponent);
                self.at(Some(power));
                self.at(power.successor());
            }
            return;
        }
        // `is_positive` and `is_negative` change around 0.
        self.at(Some(zero));
        self.at(zero.successor());
    }

    /// The same for a range, `{…}` or `mul(…)`.
    fn leaf(
        &mut self,
        node: &RNode,
        operand: &Operand,
    ) -> Result<(), Opaque> {
        let Some(lens) = operand.lens()
        else {
            match boundaries(node) {
                Some(values) => values.into_iter().for_each(|it| self.at(it)),
                None => self.repeat(divisor(node))?,
            }
            return Ok(());
        };
        match lens {
            LensKind::CountOnes | LensKind::CountZeros => {
                return Err(Opaque::Lens(lens.function()));
            }
            LensKind::Signum => {
                let zero = Int::NonNegative(0);
                self.at(Some(zero));
                self.at(zero.successor());
            }
            LensKind::RemEuclid => {
                self.repeat(operand.arg(self.width).magnitude())?;
            }
            LensKind::LeadingZeros | LensKind::LeadingOnes => self.leading(),
            LensKind::TrailingZeros | LensKind::TrailingOnes => {
                self.trailing(lens, node)?;
            }
            LensKind::UnsignedAbs
            | LensKind::AbsDiff
            | LensKind::DivEuclid
            | LensKind::Isqrt => self.monotone(lens, node, operand)?,
            LensKind::Ilog2 => {
                unreachable!("ilog2 folds into value intervals")
            }
        }
        return Ok(());
    }

    /// The same for methods that go only up or only down on each side of one
    /// value. For `abs` that value is 0, for `abs_diff(3)` it is 3. So
    /// `abs_diff(3) in ..=2` changes at 1 and at 6.
    fn monotone(
        &mut self,
        lens: LensKind,
        node: &RNode,
        operand: &Operand,
    ) -> Result<(), Opaque> {
        let one = Int::NonNegative(1);
        let Some(values) = boundaries(node)
        else {
            let divisor = divisor(node);
            return match lens {
                LensKind::Isqrt => Err(Opaque::IsqrtMultiples),
                // `div_euclid(10) in mul(3)` repeats after 30 values.
                LensKind::DivEuclid => {
                    let divisor = operand
                        .arg(self.width)
                        .magnitude()
                        .saturating_mul(divisor);
                    self.repeat(divisor)
                }
                // These repeat like the value itself.
                _ => self.repeat(divisor),
            };
        };
        let center = match lens {
            LensKind::AbsDiff => operand.arg(self.width),
            _ => Int::NonNegative(0),
        };
        self.at(Some(center));
        for value in values.into_iter().flatten() {
            match lens {
                // `abs_diff(a) >= c` is true from `a + c` on, and up to
                // `a - c`.
                LensKind::UnsignedAbs | LensKind::AbsDiff => {
                    self.at(center.checked_add(value));
                    self.at(center
                        .checked_sub(value)
                        .and_then(|it| it.checked_add(one)));
                }
                // `div_euclid(k) >= c` is true from `c * k` on.
                LensKind::DivEuclid => {
                    self.at(value.checked_mul(operand.arg(self.width)));
                }
                // `isqrt() >= c` is true from `c * c` on.
                _ => self.at(value.checked_mul(value)),
            }
        }
        return Ok(());
    }

    /// `leading_zeros` and `leading_ones` only change at powers of two, or at
    /// the same distance from the other end.
    fn leading(&mut self) {
        let ty = self.ty;
        self.at(Some(Int::NonNegative(0)));
        for exponent in 0..ty.bits {
            let low = 1u128 << exponent;
            for pattern in [
                low,
                ty.mask() - (low - 1),
            ] {
                self.at(Some(ty.wrap(pattern)));
            }
        }
    }

    /// `trailing_zeros` repeats: it is 0 for every second value, and 1 for
    /// every fourth. So `trailing_zeros in {1}` repeats after 4 values. Only 0
    /// is special, because it has no bits at all. `trailing_ones` is the same
    /// the other way round.
    fn trailing(
        &mut self,
        lens: LensKind,
        node: &RNode,
    ) -> Result<(), Opaque> {
        let bits = self.ty.bits;
        let special = match (lens, self.ty.signed) {
            (LensKind::TrailingZeros, _) => Int::NonNegative(0),
            (_, true) => Int::Negative(1),
            (_, false) => Int::NonNegative(self.ty.mask()),
        };
        self.at(Some(special));
        self.at(special.successor());
        let holds =
            |it: u32| test_holds(node, Int::NonNegative(u128::from(it)));
        let last_change =
            (0..bits - 1).rev().find(|it| holds(*it) != holds(*it + 1));
        if let Some(last_change) = last_change {
            self.repeat(1 << (last_change + 1))?;
        }
        return Ok(());
    }
}

/// Tests one value between each two places where the answer can change, for
/// each remainder. Ranges that touch are merged. It stops if there are too many
/// (`MAX_PIECES`).
fn sample(
    node: &RNode,
    width: Width,
    (starts, max): (&[Int], Int),
    modulus: u128,
) -> Result<Vec<Piece>, Opaque> {
    let mut classes = vec![Vec::<(Int, Int)>::new(); modulus as usize];
    let mut count = 0_usize;
    for (position, start) in starts.iter().enumerate() {
        let end = match starts.get(position + 1) {
            Some(next) => next.predecessor().expect("a later start"),
            None => max,
        };
        for (class, residue) in classes.iter_mut().zip(0..) {
            let Some(first) =
                first_member(*start, residue, modulus).filter(|it| *it <= end)
            else {
                continue;
            };
            if !eval(node, first, width) {
                continue;
            }
            let last = last_member(end, residue, modulus);
            match class.last_mut() {
                Some(previous)
                    if previous
                        .1
                        .checked_add(Int::NonNegative(modulus))
                        .is_some_and(|it| it == first) =>
                {
                    previous.1 = last;
                }
                _ => {
                    count += 1;
                    if count > MAX_PIECES {
                        return Err(Opaque::Pieces);
                    }
                    class.push((first, last));
                }
            }
        }
    }

    let pieces = classes
        .into_iter()
        .zip(0..)
        .flat_map(|(class, residue)| {
            return class.into_iter().map(move |(lo, hi)| Piece {
                residue,
                lo,
                hi,
            });
        })
        .collect();
    return Ok(pieces);
}

/// Where the answer of a test changes: a range changes at its start and after
/// its end. `None` for `mul(3)`, which repeats instead.
fn boundaries(node: &RNode) -> Option<Vec<Option<Int>>> {
    return match node {
        RNode::Interval { lo, hi, .. } => Some(vec![
            lo.as_ref().map(|it| it.value),
            hi.as_ref().and_then(|it| it.value.successor()),
        ]),
        RNode::Ne { value, .. } => Some(vec![
            Some(*value),
            value.successor(),
        ]),
        _ => None,
    };
}

/// The 3 of `mul(3)`.
fn divisor(node: &RNode) -> u128 {
    let RNode::Divisible { divisor, .. } = node
    else {
        unreachable!("only `mul(d)` tests are periodic");
    };
    return divisor.magnitude();
}

/// The first value from `start` on that has this remainder.
pub(crate) fn first_member(
    start: Int,
    residue: u128,
    modulus: u128,
) -> Option<Int> {
    let offset = Int::NonNegative(residue)
        .checked_sub(start)?
        .checked_rem_euclid(Int::NonNegative(modulus))?;
    return start.checked_add(offset);
}

/// The last value up to `end` that has this remainder.
pub(crate) fn last_member(
    end: Int,
    residue: u128,
    modulus: u128,
) -> Int {
    let offset = end
        .checked_sub(Int::NonNegative(residue))
        .and_then(|it| it.checked_rem_euclid(Int::NonNegative(modulus)))
        .expect("type values minus a residue fit");
    return end.checked_sub(offset).expect("type values fit");
}
