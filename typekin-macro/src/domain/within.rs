//! `Within` proofs: every value a source can hold lies in a target's
//! domain, so the target constructs from it without validation.
//!
//! Each side reduces its validation, per pointer width, to a [`Form`]:
//! residue classes modulo one modulus, each a union of disjoint ranges of
//! members. Forms are built by breakpoints and residue sampling. Every leaf
//! of the resolved domain contributes the values where its truth may change
//! (breakpoints) and the period its truth repeats with; between consecutive
//! breakpoints every leaf, and so the whole domain, is constant on each
//! residue class of the lcm of the periods, and one exact evaluation per
//! segment and class decides it. A form must be exact (a source's holds
//! every valid value, a target's only valid ones), so the differential
//! tests compare forms with `ResolvedDomain::contains` value by value.
//!
//! Primitive sources are checked at expansion, typekin sources during
//! const evaluation, both by `typekin_proof::within`.

use std::borrow::Cow;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::Write as _;
use std::ops::Bound as Limit;

use proc_macro2::{
    Literal,
    Span,
    TokenStream,
};
use typekin_proof::within::{
    self,
    Verdict,
    WITHIN_BUDGET,
};

use crate::domain::closure::plain_intervals;
use crate::domain::int::{
    LensKind,
    Operand,
    RNode,
    ResolvedDomain,
    eval,
    test_holds,
};
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::lib::{
    Named as _,
    ValidationCfg,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::{
    MkErr,
    spelled,
};
use crate::zmachinery::values::{
    FnName,
    Int,
    IntTy,
    IntervalSet,
    N,
    Width,
};

/// Above this modulus a domain has no form: the target-side check walks one
/// progression per residue.
pub(crate) const MAX_MODULUS: u128 = 1024;
/// Above this many evaluations (segments times modulus) a domain has no
/// form, which bounds expansion time.
pub(crate) const MAX_EVALUATIONS: u128 = 65_536;
/// Above this many pieces a domain has no form, which bounds the size of the
/// published constant.
pub(crate) const MAX_PIECES: usize = 256;
/// Above this many values a `refine` set admits outside `domain` at one
/// pointer width, its callbacks are not run on them: the proof constant
/// stays well inside rustc's `long_running_const_eval` budget.
pub(crate) const MAX_ESCAPES: u128 = 65_536;

/// The members `lo, lo + modulus, …, hi` of one residue class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Piece {
    pub(crate) residue: u128,
    pub(crate) lo: Int,
    pub(crate) hi: Int,
}

/// A set of values at one pointer width: `x` is a member iff some piece has
/// `x ≡ residue (mod modulus)` and `lo ≤ x ≤ hi`. Pieces are sorted by
/// `(residue, lo)`, disjoint and not adjacent within a residue, and their
/// ends are members.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Form {
    pub(crate) modulus: u128,
    pub(crate) pieces: Vec<Piece>,
}

/// Why a validation has no form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Opaque {
    /// `valid` callbacks, as written.
    Callbacks(String),
    /// A lens whose results follow no interval or period: `count_ones`.
    Lens(FnName),
    /// `isqrt in mul(d)`.
    IsqrtMultiples,
    /// The lcm of the periods, above `MAX_MODULUS`.
    Modulus(u128),
    /// Segments times modulus, above `MAX_EVALUATIONS`.
    Evaluations(u128),
    /// Pieces after merging, above `MAX_PIECES` (sampling stops there).
    Pieces,
    /// A packed record: its validation (unclaimed bits, then each field's)
    /// is a generated callback.
    Packed,
}

impl Opaque {
    /// `valid` callbacks as written: `is_odd`, `[is_odd, is_small]`.
    pub(crate) fn callbacks(callbacks: &[syn::Path]) -> Self {
        let callbacks = callbacks.iter().map(spelled).collect::<Vec<_>>();
        return Self::Callbacks(match callbacks.as_slice() {
            [callback] => callback.clone(),
            _ => format!("[{}]", callbacks.join(", ")),
        });
    }

    /// Why `ty`'s validation has no form, for diagnostics.
    pub(crate) fn describe(
        &self,
        ty: &str,
    ) -> String {
        return match self {
            Self::Callbacks(callbacks) => format!(
                "{ty} has valid = {callbacks}, which is opaque to subdomain \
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

    /// Why a validation has no form, without the type it belongs to.
    pub(crate) fn cause(&self) -> String {
        return match self {
            Self::Callbacks(callbacks) => {
                format!("`valid = {callbacks}` is opaque")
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
    /// Every value of `subject` at `width`.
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

    /// The union of `intervals`: a form of modulus 1, its intervals the
    /// pieces.
    pub(crate) fn of_intervals(intervals: &IntervalSet) -> Self {
        return Self {
            modulus: 1,
            pieces: intervals
                .iter()
                .map(|&(lo, hi)| Piece { residue: 0, lo, hi })
                .collect(),
        };
    }

    /// The pieces as the shared check takes them, sorted by `lo` and
    /// disjoint. Classes that interleave into a smaller step are joined:
    /// modulo 6, the classes 0, 2 and 4 are the even numbers. Since joined
    /// pieces do not overlap, a proof walks no more progressions than the
    /// classes would take.
    pub(crate) fn data(&self) -> Vec<within::IntPiece> {
        // A value has one class, so no two pieces start alike.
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
            // The values of one class modulo `step` can only be joined if
            // each class of the modulus they fall into has some.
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
            // A single value needs no step.
            let step = if lo == hi { 1 } else { self.modulus };
            return (lo, hi, step);
        }));
        pieces.sort_unstable_by_key(|it| it.0);
        return pieces
            .into_iter()
            .map(|(lo, hi, step)| {
                return within::IntPiece {
                    lo: lo.into(),
                    hi: hi.into(),
                    step,
                };
            })
            .collect();
    }

    /// The end of `lo, lo + step, …` where pieces of `rest` hold exactly
    /// these values: one piece starts at each of the first `modulus / step`,
    /// so that all classes are there, and all end within one period.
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
        // Most candidates lack the last start: look there first.
        let last = end(count - 1)?;
        let (mut least, mut greatest) = (last, last);
        for index in 0..count - 1 {
            let hi = end(index)?;
            (least, greatest) = (least.min(hi), greatest.max(hi));
        }
        let apart = greatest.checked_sub(least)?.magnitude();
        return (apart < self.modulus).then_some(greatest);
    }

    /// The form a source publishes: `proof::IntForm::new(&[..])`.
    pub(crate) fn published(
        &self,
        facet: Option<&Facet>,
    ) -> TokenStream {
        let form = Facet::proof(facet, "IntForm");
        let pieces = self.borrowed(facet);
        return quote! { #form::new(#pieces) };
    }

    /// The pieces a proof checks against, unchecked: `&[..]`.
    pub(crate) fn borrowed(
        &self,
        facet: Option<&Facet>,
    ) -> TokenStream {
        let ty = Facet::proof(facet, "IntPiece");
        let end = |it: within::IntValue| {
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

    /// How many members the form has, saturating.
    pub(crate) fn count(&self) -> u128 {
        return self
            .pieces
            .iter()
            .map(|it| self.members(it))
            .fold(0, u128::saturating_add);
    }

    /// How many members `piece`, one of the form's, has, saturating.
    pub(crate) fn members(
        &self,
        piece: &Piece,
    ) -> u128 {
        let span = piece.hi.checked_sub(piece.lo).expect("type values fit");
        return (span.magnitude() / self.modulus).saturating_add(1);
    }

    /// The least and the greatest member; `None` without members. Pieces
    /// end in members, so the least start and the greatest end are.
    pub(crate) fn hull(&self) -> Option<(Int, Int)> {
        let lo = self.pieces.iter().map(|it| it.lo).min()?;
        let hi = self.pieces.iter().map(|it| it.hi).max()?;
        return Some((lo, hi));
    }

    /// The hull where the members are one interval (a single member
    /// included), which the pieces then fill with exactly `hi - lo + 1`
    /// members; `None` with holes or no member.
    pub(crate) fn interval(&self) -> Option<(Int, Int)> {
        let (lo, hi) = self.hull()?;
        // The members less one, so that a full `u128` range fits.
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

    /// Whether `value` is a member: binary search among the pieces of its
    /// residue, which are sorted by `lo` and disjoint.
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

/// The shared check over two forms, with the target's raw range.
pub(crate) fn subset(
    source: &Form,
    target: &Form,
    (min, max): (Int, Int),
) -> Verdict {
    return within::subset(
        &source.data(),
        &target.data(),
        min.into(),
        max.into(),
    );
}

/// `refine` lies in `domain` at every pointer width (ADR 0006): the shared
/// check over their forms. Fails at `span` (the `refine` expression) with a
/// counterexample outside `domain` (written `domain_text`), or where a form
/// or the check's budget cannot decide it; a message that holds only at
/// some widths names the first.
pub(crate) fn check_refines(
    accepted: &ResolvedDomain,
    api: &ResolvedDomain,
    (span, domain_text): (Span, &str),
) -> syn::Result<()> {
    let verdicts = Width::ALL.map(|width| {
        let (refine, domain) = match (accepted.values(width), api.values(width))
        {
            (Ok(refine), Ok(domain)) => (refine, domain),
            (Err(why), _) | (_, Err(why)) => {
                return Some(format!("{CANNOT_REFINE}{}", why.cause()));
            }
        };
        let bounds = api.subject.bounds_for_pointer_width(width);
        return match subset(refine, domain, bounds) {
            Verdict::Proven => None,
            Verdict::Range(value) | Verdict::Domain(value) => {
                let value = Int::from(value);
                Some(format!(
                    "`refine` is not within `domain`: {value} is outside \
                    `{domain_text}`"
                ))
            }
            Verdict::Budget(steps) => Some(format!(
                "{CANNOT_REFINE}the check needs {steps} steps, above the \
                subdomain proof budget of {WITHIN_BUDGET}"
            )),
        };
    });
    return match first_failure(&verdicts) {
        Some(message) => span.fail(message),
        None => Ok(()),
    };
}

/// The head of a `refine` subset check that cannot run.
const CANNOT_REFINE: &str = "cannot prove `refine` within `domain`: ";

/// The values the `refine` set (`accepted`) admits outside `domain`
/// (`api`) at every pointer width, as forms (ADR 0006): `refine`'s
/// callbacks must reject each, which a constant rustc evaluates checks.
/// `None` where there are none at any width. Fails at `span` (the `refine`
/// set) where they have no form or more than `MAX_ESCAPES` members at some
/// width.
pub(crate) fn refine_escapes(
    accepted: &ResolvedDomain,
    api: &ResolvedDomain,
    span: Span,
) -> syn::Result<Option<[Form; Width::COUNT]>> {
    let outside = ResolvedDomain::new(accepted.subject, |width| {
        let index = width.index();
        return RNode::And(vec![
            accepted.per_width[index].clone(),
            RNode::Not(Box::new(api.per_width[index].clone())),
        ]);
    });
    let forms = Width::ALL.map(|width| outside.values(width));
    let verdicts = forms.each_ref().map(|form| {
        return match form {
            Err(why) => Some(format!("{CANNOT_REFINE}{}", why.cause())),
            Ok(form) if form.count() > MAX_ESCAPES => Some(format!(
                "`refine` admits {} values outside `domain`, above the limit \
                of {MAX_ESCAPES} that its `valid` callbacks are checked on; \
                narrow the `refine` set",
                form.count()
            )),
            Ok(_) => None,
        };
    });
    if let Some(message) = first_failure(&verdicts) {
        return span.fail(message);
    }
    let forms = forms.map(|it| it.expect("every width has a form").clone());
    if forms.iter().all(|it| it.pieces.is_empty()) {
        return Ok(None);
    }
    return Ok(Some(forms));
}

/// The message of the first width whose verdict fails, with that width
/// named where the verdicts differ.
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
    /// The values this validation admits at `width`: every value without
    /// validation, the resolved domain's form without callbacks.
    pub(crate) fn form(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Form, Opaque> {
        return self.form_at(subject, width).map(Cow::into_owned);
    }

    /// `form`, borrowed from the resolved domain where it has one.
    fn form_at(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Cow<'_, Form>, Opaque> {
        if !self.callbacks.is_empty() {
            return Err(Opaque::callbacks(&self.callbacks));
        }
        return match self.resolved() {
            Some(domain) => domain
                .values(width)
                .map(Cow::Borrowed)
                .map_err(Opaque::clone),
            None => Ok(Cow::Owned(Form::full(subject, width))),
        };
    }

    /// `form` of the API domain: what a source publishes, a sound
    /// over-approximation of the values the accepted domain admits.
    pub(crate) fn api_form(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Form, Opaque> {
        return self.api_view().form(subject, width);
    }

    /// The least and the greatest value this validation admits at `width`;
    /// `None` where it admits none.
    pub(crate) fn hull(
        &self,
        subject: N,
        width: Width,
    ) -> Result<Option<(Int, Int)>, Opaque> {
        return Ok(self.form_at(subject, width)?.hull());
    }

    /// The hull `lo..=hi` this validation (the accepted domain) admits at
    /// each pointer width, every raw value without validation; or why it is
    /// not one interval at some width (the first such, named where others
    /// are). `opaque`, a generated validation's own reason, replaces why a
    /// form is missing.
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
    /// The values the domain admits at `width` as a form, or why it has
    /// none; computed once per `analysis`.
    pub(crate) fn values(
        &self,
        width: Width,
    ) -> Result<&Form, &Opaque> {
        let index = self.analysis(width);
        return self.forms[index]
            .get_or_init(|| self.node_values(&self.per_width[index], width))
            .as_ref();
    }

    /// A union of exact intervals, never the hull of a domain with holes.
    /// Pointer-sized bounds may shorten only if the spelling works at
    /// every width.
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

    /// Each top-level conjunct's values at `width` as a form, in
    /// `conjuncts` order: a `typekin` friend skips each one its own form
    /// lies in.
    pub(crate) fn conjunct_values(
        &self,
        width: Width,
    ) -> Vec<Result<Form, Opaque>> {
        return self
            .conjuncts(width)
            .iter()
            .map(|it| self.node_values(it, width))
            .collect();
    }

    /// The values `node`, at `width`, admits. A union of intervals on the
    /// value is its own form (modulus 1, its intervals the pieces), so only
    /// other nodes are sampled.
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
            Some(intervals) => IntervalSet::new(intervals)
                .iter()
                .map(|&(lo, hi)| Piece { residue: 0, lo, hi })
                .collect::<Vec<_>>(),
            None => sample(node, width, (&starts, ty.max), modulus)?,
        };
        if pieces.len() > MAX_PIECES {
            return Err(Opaque::Pieces);
        }
        return Ok(Form { modulus, pieces });
    }

    /// The segment starts at `width`, from the type's minimum, and the
    /// modulus every leaf repeats with inside a segment.
    #[cfg(test)]
    pub(crate) fn segments(
        &self,
        width: Width,
    ) -> Result<(Vec<Int>, u128), Opaque> {
        return self.node_segments(&self.per_width[width.index()], width);
    }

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

/// Where a domain's leaves may change truth at one width, and the period
/// they repeat with in between.
struct Shape {
    breakpoints: BTreeSet<Int>,
    period: u128,
    /// The value type at `width`.
    ty: IntTy,
    width: Width,
}

impl Shape {
    /// A breakpoint; `None` (an overflowing one) lies beyond every value.
    fn at(
        &mut self,
        value: Option<Int>,
    ) {
        if let Some(value) = value {
            self.breakpoints.insert(value);
        }
    }

    fn repeat(
        &mut self,
        period: u128,
    ) -> Result<(), Opaque> {
        if period > MAX_MODULUS {
            return Err(Opaque::Modulus(period));
        }
        let divisor = within::gcd(self.period, period);
        self.period = self.period / divisor * period;
        if self.period > MAX_MODULUS {
            return Err(Opaque::Modulus(self.period));
        }
        return Ok(());
    }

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
        // `is_positive`, `is_negative`.
        self.at(Some(zero));
        self.at(zero.successor());
    }

    /// A comparison on the value or on one lens application.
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

    /// Lenses monotone on each side of a point: `abs`, `abs_diff(a)` (around
    /// `0` and `a`), `div_euclid(k)`, and `isqrt` (non-decreasing). A lens
    /// boundary `c` (where the test changes between `c - 1` and `c`) maps to
    /// the values where the lens reaches `c`.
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
                // `d | floor(x / k)` depends on `x mod k·d`.
                LensKind::DivEuclid => {
                    let divisor = operand
                        .arg(self.width)
                        .magnitude()
                        .saturating_mul(divisor);
                    self.repeat(divisor)
                }
                // `d | |x - a|` iff `x ≡ a (mod d)`.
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
                // `|x - a| >= c` iff `x >= a + c` or `x <= a - c`.
                LensKind::UnsignedAbs | LensKind::AbsDiff => {
                    self.at(center.checked_add(value));
                    self.at(center
                        .checked_sub(value)
                        .and_then(|it| it.checked_add(one)));
                }
                // `x.div_euclid(k) >= c` iff `x >= c * k`.
                LensKind::DivEuclid => {
                    self.at(value.checked_mul(operand.arg(self.width)));
                }
                // `x.isqrt() >= c` iff `x >= c * c`, for `c >= 0`.
                _ => self.at(value.checked_mul(value)),
            }
        }
        return Ok(());
    }

    /// `leading_zeros` and `leading_ones` are constant between the
    /// power-of-two boundaries of the bit pattern: `2^j` and `2^bits - 2^j`.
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

    /// Away from its special value (zero, or all ones), `trailing_zeros(x)`
    /// is `k` iff `x ≡ 2^k (mod 2^(k + 1))`, and `trailing_ones` likewise for
    /// `!x`: when the test agrees on every result from `K + 1` up, the truth
    /// depends on `x mod 2^(K + 1)` alone.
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

/// The pieces of `node` at `width`, whose values end at `max`: one
/// evaluation per segment and residue class decides the class on the
/// segment, and same-class pieces of adjacent segments merge. A merge only
/// extends a class's last piece, so the count never falls: sampling stops
/// once it passes `MAX_PIECES`.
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

/// The values `c` where an interval or `!{c}` test changes between `c - 1`
/// and `c`; `None` (overflowing) ones lie beyond every value. `None` for a
/// `mul(d)` test, whose truth is periodic.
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

/// The divisor of a `mul(d)` test.
fn divisor(node: &RNode) -> u128 {
    let RNode::Divisible { divisor, .. } = node
    else {
        unreachable!("only `mul(d)` tests are periodic");
    };
    return divisor.magnitude();
}

/// The least member of `residue`'s class from `start`; `None` beyond every
/// `Int`.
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

/// The greatest member of `residue`'s class up to `end`.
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
