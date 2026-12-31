//! What a domain means for an integer type.
//!
//! `syntax` only knows what you wrote. Here the type is known too. The steps
//! are:
//!
//! 1. **Types:** every number and method is checked. `300` is an error for a
//!    `u8`, and so is `abs` for any unsigned type.
//! 2. **Widths:** a `usize` can have 16, 32 or 64 bits. So the domain is made
//!    three times, once for each. `..70_000` allows everything if there are
//!    only 16 bits.
//! 3. **Simplify:** `1..5 | 5..10` becomes `1..10`, and `1.. & !{1}` becomes
//!    `> 1`. The result never compares more often than what you wrote.
//! 4. **Code:** the result is written as Rust, for example
//!    `(it >= 1) & (it < 10)`.
//!
//! The macro can also test a value itself (`eval`). It needs that to find out
//! which values are valid, for example if zero is one of them.

use std::cell::OnceCell;
use std::collections::BTreeMap;

use proc_macro2::{
    Ident,
    Literal,
    TokenStream,
};
use testable::testable;

use crate::domain::int_closure::OperandCache;
use crate::domain::int_form::{
    Form,
    Opaque,
};
use crate::domain::syntax::{
    Atom,
    Const,
    ConstKind,
    Domain,
    Lens,
    MAX,
    MIN,
    Node,
    OperandKey,
    Test,
    collapse,
    group_in_order,
    listing,
};
use crate::machinery::forward::{
    CoreFwd,
    INT_TABLES,
    InDomain,
    Sign,
    domain_functions,
    int_row,
};
use crate::machinery::lib::Named as _;
use crate::machinery::quote::quote;
use crate::machinery::runner::MkErr;
use crate::machinery::values::{
    FnName,
    Int,
    IntTy,
    N,
    Width,
    by_width,
};

/// The value of `u8::MAX` or `u8::MIN`, or of the same with a minus.
fn bound_at(
    ty: N,
    max: bool,
    negated: bool,
    width: Width,
) -> Int {
    let (min, maximum) = ty.bounds_for_pointer_width(width);
    let value = if max { maximum } else { min };
    return if negated { value.negate() } else { value };
}

// =============================================================================
// Typing

/// What is tested: the value itself, or the result of a method.
#[derive(Debug, Clone)]
pub(crate) struct Operand {
    /// The code of the call, such as `.abs_diff(3)`. `None` for the value
    /// itself.
    call: Option<TokenStream>,

    /// Tests with the same key can be merged.
    pub(crate) key: OperandKey,

    /// The type of what is tested.
    ty: N,

    /// The type of the value itself.
    subject: N,

    /// The method. `None` for the value itself.
    lens: Option<LensKind>,

    /// The arguments of the method, for each width.
    args: [Vec<Int>; Width::COUNT],
}

impl Operand {
    /// Whether the value itself is tested.
    pub(crate) fn is_subject(&self) -> bool {
        return self.key == OperandKey::Subject;
    }

    /// The method, or `None` for the value itself.
    pub(crate) fn lens(&self) -> Option<LensKind> {
        return self.lens;
    }

    /// The first argument, such as the 3 of `abs_diff(3)`.
    pub(crate) fn arg(
        &self,
        width: Width,
    ) -> Int {
        return self.args[width.index()][0];
    }
}

/// The methods that can come before `in`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LensKind {
    UnsignedAbs,
    AbsDiff,
    Signum,
    CountOnes,
    CountZeros,
    LeadingZeros,
    TrailingZeros,
    LeadingOnes,
    TrailingOnes,
    RemEuclid,
    DivEuclid,
    Isqrt,
    /// Only for unsigned types. It is replaced by ranges right away
    /// (`ilog2_preimage`), so the later steps never see it.
    Ilog2,
}

impl LensKind {
    /// The method of the primitive.
    pub(crate) fn function(self) -> FnName {
        return match self {
            Self::UnsignedAbs => FnName::UnsignedAbs,
            Self::AbsDiff => FnName::AbsDiff,
            Self::Signum => FnName::Signum,
            Self::CountOnes => FnName::CountOnes,
            Self::CountZeros => FnName::CountZeros,
            Self::LeadingZeros => FnName::LeadingZeros,
            Self::TrailingZeros => FnName::TrailingZeros,
            Self::LeadingOnes => FnName::LeadingOnes,
            Self::TrailingOnes => FnName::TrailingOnes,
            Self::RemEuclid => FnName::RemEuclid,
            Self::DivEuclid => FnName::DivEuclid,
            Self::Isqrt => FnName::Isqrt,
            Self::Ilog2 => FnName::Ilog2,
        };
    }

    /// The type that the method returns.
    fn result(
        self,
        subject: N,
    ) -> N {
        return match self {
            Self::UnsignedAbs | Self::AbsDiff => subject.unsigned(),
            Self::CountOnes
            | Self::CountZeros
            | Self::LeadingZeros
            | Self::TrailingZeros
            | Self::LeadingOnes
            | Self::TrailingOnes
            | Self::Ilog2 => N::U032,
            Self::Signum | Self::RemEuclid | Self::DivEuclid | Self::Isqrt => {
                subject
            }
        };
    }
}

/// The entry of a method in the table of integer methods. `abs` and
/// `unsigned_abs` are the same here.
fn lens_row(lens: &Lens) -> Option<(&'static CoreFwd, LensKind)> {
    let row = int_row(lens.function?)?;
    return match row.lens {
        InDomain::Int(kind) => Some((row, kind)),
        _ => None,
    };
}

/// Methods that a domain only allows for unsigned types, although signed types
/// have them too.
const UNSIGNED_LENSES: [FnName; 2] = [
    FnName::Isqrt,
    FnName::Ilog2,
];

/// Whether a domain can use this method for this type.
fn applies_to(
    row: &CoreFwd,
    subject: N,
) -> bool {
    let signed = subject.is_signed();
    let sign = match row.when.sign {
        Sign::Any => true,
        Sign::Signed => signed,
        Sign::Unsigned => !signed,
    };
    return sign && !(signed && UNSIGNED_LENSES.contains(&row.name));
}

/// The error for an unknown method. It lists those that exist for this type.
fn unknown_function(
    lens: &Lens,
    subject: N,
) -> syn::Error {
    let available = |predicates: bool| {
        let functions = INT_TABLES
            .iter()
            .flat_map(|table| domain_functions(table.rows(), predicates))
            .filter(|it| {
                return int_row(*it)
                    .is_some_and(|row| applies_to(row, subject));
            })
            .collect::<Vec<_>>();
        return listing(&functions);
    };
    return lens.name.errorful(format!(
        "unknown domain function {}; available for {}: {}, {}",
        lens.name,
        subject.name(),
        available(false),
        available(true)
    ));
}

/// Checks a method and its arguments.
fn type_lens(
    lens: &Lens,
    subject: N,
) -> syn::Result<Operand> {
    let Some((row, kind)) = lens_row(lens)
    else {
        return Err(unknown_function(lens, subject));
    };
    check_sign(lens, row.name, subject)?;

    lens.check_arity(row.args.len())?;

    let args = type_lens_args(lens, subject)?;
    if matches!(kind, LensKind::RemEuclid | LensKind::DivEuclid) {
        check_divisor(&lens.args[0], args[0][0])?;
    }

    let method = Ident::new(kind.function().name(), lens.name.span());
    let arg_tokens = lens.args.iter().map(|it| {
        let tokens = &it.tokens;
        return quote! { (#tokens) };
    });
    let call = quote! { .#method(#(#arg_tokens),*) };

    return Ok(Operand {
        call: Some(call),
        key: OperandKey::of(kind.function(), &lens.args),
        ty: kind.result(subject),
        subject,
        lens: Some(kind),
        args,
    });
}

/// Stops the build if the method doesn't fit the sign of the type.
fn check_sign(
    lens: &Lens,
    function: FnName,
    subject: N,
) -> syn::Result<()> {
    let name = &lens.name;
    let signed = subject.is_signed();
    return match function {
        FnName::Abs if !signed => name.fail(format!(
            "abs on {} is the identity; remove it",
            subject.name()
        )),
        FnName::UnsignedAbs | FnName::Signum if !signed => {
            name.fail(format!("{name} requires a signed operand"))
        }
        function if signed && UNSIGNED_LENSES.contains(&function) => {
            name.fail(format!("{name} requires an unsigned operand"))
        }
        _ => Ok(()),
    };
}

/// The arguments for each width. All of them must fit into the type, whatever
/// the width is.
fn type_lens_args(
    lens: &Lens,
    subject: N,
) -> syn::Result<[Vec<Int>; Width::COUNT]> {
    let mut args: [Vec<Int>; Width::COUNT] = Default::default();
    for arg in &lens.args {
        let values = type_const(arg, subject, None)?;
        let outside = misfits(&values, subject);
        if outside.iter().all(|it| *it) {
            return arg.span.fail(format!(
                "{} does not fit {}",
                arg.text(),
                subject.name()
            ));
        }
        if let Some(position) = outside.iter().position(|it| *it) {
            return arg.span.fail(format!(
                "{} does not fit {}-bit {}",
                arg.text(),
                Width::ALL[position],
                subject.name()
            ));
        }
        for (index, value) in values.into_iter().enumerate() {
            args[index].push(value);
        }
    }
    return Ok(args);
}

/// For each width, whether the value is too large or too small for the type.
fn misfits(
    values: &[Int; Width::COUNT],
    ty: N,
) -> [bool; Width::COUNT] {
    return Width::ALL
        .map(|width| !ty.at(width).contains(values[width.index()]));
}

/// Checks a method that is a test itself, such as `is_power_of_two`.
fn predicate_operand_check(
    lens: &Lens,
    subject: N,
) -> syn::Result<FnName> {
    let name = lens.name.to_string();
    let row = lens.function.and_then(int_row);
    return match row.map(|it| (it.name, it.lens)) {
        Some((FnName::IsPowerOfTwo, _)) if subject.is_signed() => lens
            .name
            .fail("is_power_of_two requires an unsigned operand"),
        Some((FnName::IsPositive | FnName::IsNegative, _))
            if !subject.is_signed() =>
        {
            lens.name.fail(format!("{name} requires a signed operand"))
        }
        Some((function, InDomain::Predicate)) => {
            lens.check_arity(0)?;
            Ok(function)
        }
        Some((_, InDomain::Int(_))) => Err(lens.needs_in("..=3")),
        _ => Err(unknown_function(lens, subject)),
    };
}

/// The value of a number for each width. If it is compared with the result of a
/// method, `lens` is the name of that method, for error messages.
fn type_const(
    constant: &Const,
    ty: N,
    lens: Option<&str>,
) -> syn::Result<[Int; Width::COUNT]> {
    return match &constant.kind {
        ConstKind::Int { value, suffix } => {
            if !suffix.is_empty() && suffix != ty.name() {
                return Err(constant.span.errorful(format!(
                    "{suffix} suffix does not match the {} operand",
                    ty.name()
                )));
            }
            Ok([*value; Width::COUNT])
        }
        ConstKind::Bound {
            ty: bound,
            max,
            negated,
        } => {
            if *bound != ty {
                // The message suggests the same constant with the right type.
                let sign = if *negated { "-" } else { "" };
                let name = if *max { MAX } else { MIN };
                let expected = ty.name();
                let written = format!("{sign}{expected}::{name}");
                return constant.span.fail(match lens {
                    None => format!(
                        "{sign}{}::{name} does not match the {expected} \
                        operand; write {written} or a literal",
                        bound.name()
                    ),
                    Some(lens) => format!(
                        "{lens} yields {expected} here; write {written} or a \
                        literal"
                    ),
                });
            }
            Ok(Width::ALL.map(|width| bound_at(ty, *max, *negated, width)))
        }
        ConstKind::Float { .. } | ConstKind::FloatPath { .. } => constant
            .span
            .fail("integer domains need integer literals; write 1"),
    };
}

/// The same, but it must fit into the type for at least one width. `..70_000`
/// is fine for a `usize`, although it doesn't fit into 16 bits.
fn type_bound(
    constant: &Const,
    ty: N,
    lens: Option<&str>,
) -> syn::Result<[Int; Width::COUNT]> {
    let values = type_const(constant, ty, lens)?;
    if misfits(&values, ty).iter().all(|it| *it) {
        let (text, ty) = (constant.text(), ty.name());
        return constant.span.fail(match lens {
            None => format!("{text} does not fit {ty}"),
            Some(lens) => {
                format!("{text} does not fit {ty}, which {lens} yields here")
            }
        });
    }
    return Ok(values);
}

/// Stops the build for `mul(0)`, `mul(1)` and `mul(-3)`.
fn check_divisor(
    divisor: &Const,
    value: Int,
) -> syn::Result<()> {
    return match value {
        Int::NonNegative(0) => divisor.span.fail("division by zero"),
        Int::NonNegative(1) => {
            divisor.span.fail("every integer is divisible by 1")
        }
        Int::Negative(_) => {
            divisor.span.fail("negative divisors are not supported")
        }
        Int::NonNegative(_) => Ok(()),
    };
}

// =============================================================================
// The domain for one type

/// One end of a range.
#[derive(Clone)]
pub(crate) struct Bound {
    /// The last value that is still in the range. For `> 4` that is 5.
    pub(crate) value: Int,
    pub(crate) tokens: TokenStream,
    /// Whether the code uses `>=` or `<=` with `tokens`. Otherwise, it uses `>`
    /// or `<`.
    pub(crate) inclusive: bool,
}

/// The domain for one width, after all numbers are known.
#[derive(Clone)]
pub(crate) enum RNode {
    Const(bool),
    Or(Vec<RNode>),
    And(Vec<RNode>),
    Not(Box<RNode>),
    Interval {
        operand: Operand,
        lo: Option<Bound>,
        hi: Option<Bound>,
    },
    Ne {
        operand: Operand,
        value: Int,
        tokens: TokenStream,
    },
    Divisible {
        operand: Operand,
        divisor: Int,
        tokens: TokenStream,
        negated: bool,
    },
    Predicate {
        name: Ident,
        function: FnName,
    },
}

/// A domain for a certain type. If the type is not `usize` or `isize`,
/// everything is the same for all three widths, and is only computed once (ADR
/// 0003).
#[derive(Clone)]
pub(crate) struct ResolvedDomain {
    pub(crate) subject: N,
    pub(crate) per_width: [RNode; Width::COUNT],
    /// The valid values as ranges, once somebody asked for them (`values`).
    pub(super) forms: [OnceCell<Result<Form, Opaque>>; Width::COUNT],
    /// The same for the proofs of operators (`closure_form`).
    pub(super) closure_forms: [OnceCell<Result<Form, String>>; Width::COUNT],
    pub(super) operands: OperandCache,
}

impl ResolvedDomain {
    /// `tree` makes the domain for one width.
    fn new(
        subject: N,
        mut tree: impl FnMut(Width) -> RNode,
    ) -> Self {
        let per_width = match subject {
            N::USIZ | N::ISIZ => Width::ALL.map(tree),
            _ => {
                let it = tree(Width::ALL[0]);
                [
                    it.clone(),
                    it.clone(),
                    it,
                ]
            }
        };
        return Self {
            subject,
            per_width,
            forms: Default::default(),
            closure_forms: Default::default(),
            operands: OperandCache::default(),
        };
    }

    /// Whether the size of the type is always the same. That is, any type but
    /// `usize` and `isize`.
    fn fixed_width(&self) -> bool {
        return !matches!(self.subject, N::USIZ | N::ISIZ);
    }

    /// Where to look for the results of this width. For most types that is
    /// always the first one.
    pub(super) fn analysis(
        &self,
        width: Width,
    ) -> usize {
        return match self.fixed_width() {
            true => 0,
            false => width.index(),
        };
    }
}

impl Domain {
    /// Makes the domain for this type. It is an error if no value is valid, or
    /// if all are.
    pub(crate) fn resolve(
        &self,
        subject: N,
    ) -> syn::Result<ResolvedDomain> {
        let typed = type_node(&self.root, subject)?;
        let resolved = ResolvedDomain::new(subject, |width| {
            return normalize(fold(&typed, width), width);
        });

        return match resolved.uniform() {
            Some(true) => self.span.fail(format!(
                "domain admits every {} value; remove the domain",
                subject.name()
            )),
            Some(false) => self
                .span
                .fail(format!("domain admits no {} value", subject.name())),
            None => Ok(resolved),
        };
    }

    /// The domain of a `packed` type with `with = non_zero`: everything but 0.
    pub(crate) fn non_zero_only(subject: N) -> ResolvedDomain {
        return ResolvedDomain::new(subject, |_| ne_zero(subject));
    }
}

impl ResolvedDomain {
    /// `Some(true)` if every value is valid, `Some(false)` if none is. `None`
    /// otherwise, or if it is not known.
    fn uniform(&self) -> Option<bool> {
        let verdicts = Width::ALL.map(|width| self.uniform_at(width));
        let first = verdicts[0]?;
        return verdicts
            .iter()
            .all(|it| *it == Some(first))
            .then_some(first);
    }

    /// The same for one width.
    fn uniform_at(
        &self,
        width: Width,
    ) -> Option<bool> {
        if let RNode::Const(it) = self.per_width[width.index()] {
            return Some(it);
        }
        let form = self.values(width).ok()?;
        if form.pieces.is_empty() {
            return Some(false);
        }
        let full = self.subject.bounds_for_pointer_width(width);
        return (form.interval() == Some(full)).then_some(true);
    }
}

/// The value itself.
fn subject_operand(subject: N) -> Operand {
    return Operand {
        call: None,
        key: OperandKey::Subject,
        ty: subject,
        subject,
        lens: None,
        args: Default::default(),
    };
}

/// The test `!= 0`.
fn ne_zero(subject: N) -> RNode {
    return RNode::Ne {
        operand: subject_operand(subject),
        value: Int::NonNegative(0),
        tokens: quote! { 0 },
    };
}

/// The domain after the types are checked, but with the numbers for all widths.
#[allow(clippy::large_enum_variant)]
enum TNode {
    Or(Vec<TNode>),
    And(Vec<TNode>),
    Not(Box<TNode>),
    Atom(TAtom),
}

/// One test.
struct TAtom {
    operand: Operand,
    test: TTest,
}

/// A number for each width, and how you wrote it.
type Typed = ([Int; Width::COUNT], TokenStream);

/// What the value must be.
enum TTest {
    Range {
        lo: Option<Typed>,
        hi: Option<Typed>,
        inclusive: bool,
    },
    Point {
        values: [Int; Width::COUNT],
        tokens: TokenStream,
        negated: bool,
    },
    Divisible {
        divisor: [Int; Width::COUNT],
        tokens: TokenStream,
        negated: bool,
    },
    Predicate(Ident, FnName),
}

/// Checks the types in the whole domain.
fn type_node(
    node: &Node,
    subject: N,
) -> syn::Result<TNode> {
    return Ok(match node {
        Node::Or(items) => TNode::Or(
            items
                .iter()
                .map(|it| type_node(it, subject))
                .collect::<syn::Result<_>>()?,
        ),
        Node::And(items) => TNode::And(
            items
                .iter()
                .map(|it| type_node(it, subject))
                .collect::<syn::Result<_>>()?,
        ),
        Node::Not(inner) => TNode::Not(Box::new(type_node(inner, subject)?)),
        Node::Atom(atom) => TNode::Atom(type_atom(atom, subject)?),
    });
}

/// Checks the types in one test.
fn type_atom(
    atom: &Atom,
    subject: N,
) -> syn::Result<TAtom> {
    if let Test::Predicate = atom.test {
        let lens = atom.lens.as_ref().expect("predicates have a name");
        return type_predicate(lens, subject);
    }

    let operand = match &atom.lens {
        None => subject_operand(subject),
        Some(lens) => type_lens(lens, subject)?,
    };
    let lens_name = atom.lens.as_ref().map(|it| it.name.to_string());
    let typed = |it: &Const| -> syn::Result<Typed> {
        return Ok((
            type_bound(it, operand.ty, lens_name.as_deref())?,
            it.tokens.clone(),
        ));
    };

    let test = match &atom.test {
        Test::Predicate => unreachable!("handled above"),
        Test::Point { value, negated } => {
            let (values, tokens) = typed(value)?;
            TTest::Point {
                values,
                tokens,
                negated: *negated,
            }
        }
        Test::Divisible { divisor, negated } => {
            let (values, tokens) = typed(divisor)?;
            check_divisor(divisor, values[0])?;
            TTest::Divisible {
                divisor: values,
                tokens,
                negated: *negated,
            }
        }
        Test::Range { lo, hi, inclusive } => {
            let lo = lo.as_ref().map(typed).transpose()?;
            let hi = hi.as_ref().map(typed).transpose()?;
            check_empty_range(atom, &lo, &hi, *inclusive)?;
            TTest::Range {
                lo,
                hi,
                inclusive: *inclusive,
            }
        }
    };

    return Ok(TAtom { operand, test });
}

/// Checks a test such as `is_power_of_two`.
fn type_predicate(
    lens: &Lens,
    subject: N,
) -> syn::Result<TAtom> {
    let function = predicate_operand_check(lens, subject)?;
    return Ok(TAtom {
        operand: subject_operand(subject),
        test: TTest::Predicate(lens.name.clone(), function),
    });
}

/// Stops the build if a range such as `5..5` is empty for every width.
fn check_empty_range(
    atom: &Atom,
    lo: &Option<Typed>,
    hi: &Option<Typed>,
    inclusive: bool,
) -> syn::Result<()> {
    let (Some((lo_values, _)), Some((hi_values, _))) = (lo, hi)
    else {
        return Ok(());
    };
    let empty = lo_values.iter().zip(hi_values).all(|(lo, hi)| {
        return match inclusive {
            true => lo > hi,
            false => lo >= hi,
        };
    });
    if empty {
        return Err(atom.empty_range());
    }
    return Ok(());
}

// -----------------------------------------------------------------------------
// One domain for each width. A number may not fit into a `usize` with 16 bits.
// Then the test is simply true or false there.

/// The domain for one width.
fn fold(
    node: &TNode,
    width: Width,
) -> RNode {
    return match node {
        TNode::Or(items) => {
            RNode::Or(items.iter().map(|it| fold(it, width)).collect())
        }
        TNode::And(items) => {
            RNode::And(items.iter().map(|it| fold(it, width)).collect())
        }
        TNode::Not(inner) => RNode::Not(Box::new(fold(inner, width))),
        TNode::Atom(atom) => fold_atom(atom, width),
    };
}

/// An end of a range that belongs to the range.
fn closed_bound(
    value: Int,
    tokens: &TokenStream,
) -> Bound {
    return Bound {
        value,
        tokens: tokens.clone(),
        inclusive: true,
    };
}

/// One test for one width.
fn fold_atom(
    atom: &TAtom,
    width: Width,
) -> RNode {
    let operand = &atom.operand;
    let index = width.index();
    let folded = match &atom.test {
        TTest::Predicate(name, function) => RNode::Predicate {
            name: name.clone(),
            function: *function,
        },
        TTest::Range { lo, hi, inclusive } => fold_interval(
            operand,
            lo.as_ref()
                .map(|(values, tokens)| closed_bound(values[index], tokens)),
            hi.as_ref().map(|(values, tokens)| {
                let value = values[index];
                return Bound {
                    value: match inclusive {
                        true => value,
                        false => value.predecessor().expect("it fits a type"),
                    },
                    tokens: tokens.clone(),
                    inclusive: *inclusive,
                };
            }),
            width,
        ),
        TTest::Point {
            values,
            tokens,
            negated: false,
        } => fold_interval(
            operand,
            Some(closed_bound(values[index], tokens)),
            Some(closed_bound(values[index], tokens)),
            width,
        ),
        TTest::Point {
            values,
            tokens,
            negated: true,
        } => fold_ne(operand, values[index], tokens, width),
        TTest::Divisible {
            divisor,
            tokens,
            negated,
        } => fold_divisible(operand, divisor[index], tokens, *negated, width),
    };
    if operand.lens != Some(LensKind::Ilog2) {
        return folded;
    }
    let zero = match &atom.test {
        TTest::Point { negated, .. } | TTest::Divisible { negated, .. } => {
            *negated
        }
        TTest::Range { .. } | TTest::Predicate(..) => false,
    };
    return ilog2_preimage(&folded, zero, operand.subject, width);
}

/// Replaces a test of `ilog2` by ranges: `ilog2 in 3..=5` becomes `8..=63`.
/// That is because `ilog2` is 3 for 8 to 15, 4 for 16 to 31, and so on. `zero`
/// says if 0 is valid too.
fn ilog2_preimage(
    test: &RNode,
    zero: bool,
    subject: N,
    width: Width,
) -> RNode {
    let bits = subject.at(width).bits;
    let passes = |k: u32| {
        return match test {
            RNode::Const(it) => *it,
            it => test_holds(it, Int::NonNegative(u128::from(k))),
        };
    };
    let operand = subject_operand(subject);
    let bound = |value: u128| {
        let literal = Literal::u128_unsuffixed(value);
        return closed_bound(Int::NonNegative(value), &quote! { #literal });
    };
    let mut intervals = Vec::new();
    if zero {
        intervals.push(RNode::Interval {
            operand: operand.clone(),
            lo: None,
            hi: Some(bound(0)),
        });
    }
    let mut k = 0;
    while k < bits {
        if !passes(k) {
            k += 1;
            continue;
        }
        let first = k;
        while k < bits && passes(k) {
            k += 1;
        }
        // The last value before `ilog2` becomes `k`.
        let hi = (k < bits).then(|| bound((1u128 << k) - 1));
        intervals.push(RNode::Interval {
            operand: operand.clone(),
            lo: Some(bound(1u128 << first)),
            hi,
        });
    }
    return collapse(intervals, RNode::Const(false), RNode::Or);
}

/// A range for one width.
fn fold_interval(
    operand: &Operand,
    lo: Option<Bound>,
    hi: Option<Bound>,
    width: Width,
) -> RNode {
    return clamp(
        RNode::Interval {
            operand: operand.clone(),
            lo,
            hi,
        },
        width,
    );
}

/// `!{5}` for one width. If the number doesn't fit into the type, the test is
/// always true.
fn fold_ne(
    operand: &Operand,
    value: Int,
    tokens: &TokenStream,
    width: Width,
) -> RNode {
    let (min, max) = operand.ty.bounds_for_pointer_width(width);
    return match value < min || value > max {
        true => RNode::Const(true),
        false => RNode::Ne {
            operand: operand.clone(),
            value,
            tokens: tokens.clone(),
        },
    };
}

/// `mul(3)` for one width.
fn fold_divisible(
    operand: &Operand,
    divisor: Int,
    tokens: &TokenStream,
    negated: bool,
    width: Width,
) -> RNode {
    let (min, max) = operand.ty.bounds_for_pointer_width(width);
    if divisor <= max {
        return RNode::Divisible {
            operand: operand.clone(),
            divisor,
            tokens: tokens.clone(),
            negated,
        };
    }
    let node = beyond_divisor(operand, divisor, min);
    return match negated {
        true => RNode::Not(Box::new(node)),
        false => node,
    };
}

/// `mul(d)`, if `d` is larger than every value. That only happens for `usize`
/// and `isize`, because `d` must fit for at least one width. Then only 0 is a
/// multiple. For `isize` there can be one more: with 16 bits, `-32_768` is a
/// multiple of `32_768`, which is too large itself.
fn beyond_divisor(
    operand: &Operand,
    divisor: Int,
    min: Int,
) -> RNode {
    let zero = RNode::Interval {
        operand: operand.clone(),
        lo: Some(closed_bound(Int::NonNegative(0), &quote! { 0 })),
        hi: Some(closed_bound(Int::NonNegative(0), &quote! { 0 })),
    };
    if min.negate() != divisor {
        return zero;
    }
    let ty = operand.ty;
    let minimum = closed_bound(min, &quote! { #ty::MIN });
    return RNode::Or(vec![
        zero,
        RNode::Interval {
            operand: operand.clone(),
            lo: Some(minimum.clone()),
            hi: Some(minimum),
        },
    ]);
}

/// Drops the ends of a range that say nothing, such as `>= 0` for a `u8`. If
/// the range is empty or contains everything, it becomes `false` or `true`.
fn clamp(
    node: RNode,
    width: Width,
) -> RNode {
    let RNode::Interval { operand, lo, hi } = node
    else {
        return node;
    };
    let (min, max) = operand.ty.bounds_for_pointer_width(width);
    let lo = lo.filter(|it| it.value > min);
    let hi = hi.filter(|it| it.value < max);
    if lo.as_ref().is_some_and(|it| it.value > max)
        || hi.as_ref().is_some_and(|it| it.value < min)
    {
        return RNode::Const(false);
    }
    if let (Some(lo), Some(hi)) = (&lo, &hi)
        && lo.value > hi.value
    {
        return RNode::Const(false);
    }
    if lo.is_none() && hi.is_none() {
        return RNode::Const(true);
    }
    return RNode::Interval { operand, lo, hi };
}

// -----------------------------------------------------------------------------
// Simplifying. It never adds a comparison.

/// Simplifies the domain.
fn normalize(
    node: RNode,
    width: Width,
) -> RNode {
    return match node {
        RNode::Or(items) => normalize_or(items, width),
        RNode::And(items) => normalize_and(items, width),
        RNode::Not(inner) => match normalize(*inner, width) {
            RNode::Const(value) => RNode::Const(!value),
            other => RNode::Not(Box::new(other)),
        },
        other => other,
    };
}

/// Simplifies the parts. `a | (b | c)` becomes `a | b | c`, and the same for
/// `&` (if `or` is false).
fn flatten(
    items: Vec<RNode>,
    width: Width,
    or: bool,
) -> Vec<RNode> {
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        match (normalize(item, width), or) {
            (RNode::Or(inner), true) | (RNode::And(inner), false) => {
                result.extend(inner);
            }
            (other, _) => result.push(other),
        }
    }
    return result;
}

/// Ranges with the same key can be merged. `None` if it is not a range.
fn interval_key(node: &RNode) -> Option<&OperandKey> {
    return match node {
        RNode::Interval { operand, .. } => Some(&operand.key),
        _ => None,
    };
}

/// Simplifies parts that are combined by `|`.
fn normalize_or(
    items: Vec<RNode>,
    width: Width,
) -> RNode {
    let items = flatten(items, width, true);
    if items.iter().any(|it| matches!(it, RNode::Const(true))) {
        return RNode::Const(true);
    }
    let items = items
        .into_iter()
        .filter(|it| !matches!(it, RNode::Const(false)))
        .collect::<Vec<_>>();

    // Merge the ranges that test the same thing.
    let (order, mut groups) = group_in_order(items, interval_key);

    let mut result = Vec::new();
    for entry in order {
        match entry {
            Err(item) => result.push(item),
            Ok(key) => {
                let merged = merge_union(groups.remove(&key).unwrap(), width);
                if merged.iter().any(|it| matches!(it, RNode::Const(true))) {
                    return RNode::Const(true);
                }
                result.extend(merged);
            }
        }
    }

    return collapse(result, RNode::Const(false), RNode::Or);
}

/// A range: what is tested, and its two ends.
type Ends = (Operand, Option<Bound>, Option<Bound>);

/// Takes a range apart.
fn interval_parts(node: RNode) -> Ends {
    let RNode::Interval { operand, lo, hi } = node
    else {
        unreachable!("only intervals are grouped");
    };
    return (operand, lo, hi);
}

/// Merges ranges that overlap or touch: `1..5 | 5..10` becomes `1..10`.
fn merge_union(
    intervals: Vec<RNode>,
    width: Width,
) -> Vec<RNode> {
    let mut parts = intervals
        .into_iter()
        .map(interval_parts)
        .collect::<Vec<_>>();
    parts.sort_by(|left, right| {
        return match (&left.1, &right.1) {
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (Some(_), None) => std::cmp::Ordering::Greater,
            (Some(left), Some(right)) => left.value.cmp(&right.value),
        };
    });

    let mut merged = Vec::<Ends>::new();
    for next in parts {
        let Some(current) = merged.last_mut()
        else {
            merged.push(next);
            continue;
        };
        let connected = match (&current.2, &next.1) {
            (None, _) | (_, None) => true,
            (Some(hi), Some(lo)) => {
                lo.value <= hi.value
                    || hi.value.successor().is_some_and(|it| it == lo.value)
            }
        };
        if !connected {
            merged.push(next);
            continue;
        }
        current.2 = match (current.2.take(), next.2) {
            (None, _) | (_, None) => None,
            (Some(left), Some(right)) => Some(match right.value > left.value {
                true => right,
                false => left,
            }),
        };
    }

    return merged
        .into_iter()
        .map(|(operand, lo, hi)| {
            clamp(RNode::Interval { operand, lo, hi }, width)
        })
        .collect();
}

/// Simplifies parts that are combined by `&`.
fn normalize_and(
    items: Vec<RNode>,
    width: Width,
) -> RNode {
    let items = flatten(items, width, false);
    if items.iter().any(|it| matches!(it, RNode::Const(false))) {
        return RNode::Const(false);
    }
    let items = items
        .into_iter()
        .filter(|it| !matches!(it, RNode::Const(true)))
        .collect::<Vec<_>>();

    // The same for `&`.
    let (mut order, groups) = group_in_order(items, interval_key);
    let mut ends = BTreeMap::<OperandKey, Ends>::new();
    for (key, group) in groups {
        let mut parts = group.into_iter().map(interval_parts);
        let mut current = parts.next().expect("a group has an interval");
        for (_, lo, hi) in parts {
            intersect_ends(&mut current, lo, hi);
        }
        ends.insert(key, current);
    }

    if exclude_ends(&mut order, &mut ends).is_none() {
        return RNode::Const(false);
    }

    let mut result = Vec::new();
    for entry in order {
        match entry {
            Err(item) => result.push(item),
            Ok(key) => {
                let (operand, lo, hi) = ends[&key].clone();
                match clamp(RNode::Interval { operand, lo, hi }, width) {
                    RNode::Const(false) => return RNode::Const(false),
                    RNode::Const(true) => {}
                    other => result.push(other),
                }
            }
        }
    }

    let result = result
        .into_iter()
        .filter(|item| !redundant_ne(item, &ends))
        .collect::<Vec<_>>();

    return collapse(result, RNode::Const(true), RNode::And);
}

/// Makes a range smaller, so that it also fits into a second one:
/// `1..10 & 5..20` becomes `5..10`.
fn intersect_ends(
    ends: &mut Ends,
    lo: Option<Bound>,
    hi: Option<Bound>,
) {
    ends.1 = match (ends.1.take(), lo) {
        (None, other) | (other, None) => other,
        (Some(left), Some(right)) => Some(match right.value > left.value {
            true => right,
            false => left,
        }),
    };
    ends.2 = match (ends.2.take(), hi) {
        (None, other) | (other, None) => other,
        (Some(left), Some(right)) => Some(match right.value < left.value {
            true => right,
            false => left,
        }),
    };
}

/// Moves the end of a range if `!{…}` excludes exactly that value: `1.. & !{1}`
/// becomes `> 1`. Returns `None` if nothing is left.
fn exclude_ends(
    order: &mut Vec<Result<OperandKey, RNode>>,
    ends: &mut BTreeMap<OperandKey, Ends>,
) -> Option<()> {
    while let Some(position) = order.iter().position(|entry| {
        let Err(RNode::Ne { operand, value, .. }) = entry
        else {
            return false;
        };
        return ends.get(&operand.key).is_some_and(|(_, lo, hi)| {
            return lo.as_ref().is_some_and(|it| it.value == *value)
                || hi.as_ref().is_some_and(|it| it.value == *value);
        });
    }) {
        let Err(RNode::Ne {
            operand,
            value,
            tokens,
        }) = order.remove(position)
        else {
            unreachable!("the position holds a `!{{c}}`");
        };
        let (_, lo, hi) = ends
            .get_mut(&operand.key)
            .expect("the operand has an interval");
        if lo.as_ref().is_some_and(|it| it.value == value) {
            *lo = Some(Bound {
                value: value.successor()?,
                tokens,
                inclusive: false,
            });
        }
        else {
            *hi = Some(Bound {
                value: value.predecessor()?,
                tokens,
                inclusive: false,
            });
        }
    }
    return Some(());
}

/// Whether `!{…}` says nothing new, because the value is not in the range
/// anyway: `1..5 & !{9}`.
fn redundant_ne(
    item: &RNode,
    ends: &BTreeMap<OperandKey, Ends>,
) -> bool {
    let RNode::Ne { operand, value, .. } = item
    else {
        return false;
    };
    return ends.get(&operand.key).is_some_and(|(_, lo, hi)| {
        lo.as_ref().is_some_and(|lo| *value < lo.value)
            || hi.as_ref().is_some_and(|hi| *value > hi.value)
    });
}

// -----------------------------------------------------------------------------
// Testing values in the macro itself

/// What the method returns for `value`. For the value itself, that is `value`.
#[testable]
fn lens_value(
    operand: &Operand,
    value: Int,
    width: Width,
) -> Int {
    let Some(kind) = operand.lens
    else {
        return value;
    };
    return match kind {
        LensKind::UnsignedAbs => Int::NonNegative(value.magnitude()),
        LensKind::AbsDiff => {
            Int::NonNegative(match (value, operand.arg(width)) {
                (Int::NonNegative(a), Int::NonNegative(b))
                | (Int::Negative(a), Int::Negative(b)) => a.abs_diff(b),
                (Int::NonNegative(a), Int::Negative(b))
                | (Int::Negative(a), Int::NonNegative(b)) => a + b,
            })
        }
        LensKind::Signum => match value {
            Int::NonNegative(0) => Int::NonNegative(0),
            Int::NonNegative(_) => Int::NonNegative(1),
            Int::Negative(_) => Int::Negative(1),
        },
        // The divisor is at least 2 (`check_divisor`), so this can't overflow.
        LensKind::RemEuclid => value
            .checked_rem_euclid(operand.arg(width))
            .expect("a nonzero divisor"),
        LensKind::DivEuclid => value
            .checked_div_euclid(operand.arg(width))
            .expect("a nonzero divisor"),
        LensKind::Isqrt => value.isqrt().expect("isqrt takes unsigned values"),
        LensKind::Ilog2 => unreachable!("ilog2 folds into value intervals"),
        LensKind::CountOnes
        | LensKind::CountZeros
        | LensKind::LeadingZeros
        | LensKind::TrailingZeros
        | LensKind::LeadingOnes
        | LensKind::TrailingOnes => Int::NonNegative(u128::from(bit_count(
            kind,
            value,
            operand.subject.at(width),
        ))),
    };
}

/// The result of a method that counts bits.
fn bit_count(
    kind: LensKind,
    value: Int,
    ty: IntTy,
) -> u32 {
    let bits = ty.bits;
    let ones = value.pattern() & ty.mask();
    let zeros = !ones & ty.mask();
    let leading = |it: u128| bits - (u128::BITS - it.leading_zeros());
    let trailing = |it: u128| {
        return match it {
            0 => bits,
            it => it.trailing_zeros(),
        };
    };
    return match kind {
        LensKind::CountOnes => ones.count_ones(),
        LensKind::CountZeros => zeros.count_ones(),
        LensKind::LeadingZeros => leading(ones),
        LensKind::LeadingOnes => leading(zeros),
        LensKind::TrailingZeros => trailing(ones),
        LensKind::TrailingOnes => trailing(zeros),
        _ => unreachable!("{kind:?} does not count bits"),
    };
}

/// Whether a test is true for `it`, which is the value or the result of a
/// method.
pub(crate) fn test_holds(
    node: &RNode,
    it: Int,
) -> bool {
    return match node {
        RNode::Interval { lo, hi, .. } => {
            lo.as_ref().is_none_or(|lo| it >= lo.value)
                && hi.as_ref().is_none_or(|hi| it <= hi.value)
        }
        RNode::Ne { value, .. } => it != *value,
        RNode::Divisible {
            divisor, negated, ..
        } => it.magnitude().is_multiple_of(divisor.magnitude()) != *negated,
        _ => unreachable!("only comparisons test an operand value"),
    };
}

/// The same for a test such as `is_power_of_two`.
fn predicate_holds(
    function: FnName,
    value: Int,
) -> bool {
    return match function {
        FnName::IsPowerOfTwo => {
            matches!(value, Int::NonNegative(it) if it.is_power_of_two())
        }
        FnName::IsPositive => matches!(value, Int::NonNegative(it) if it > 0),
        FnName::IsNegative => value.is_negative(),
        _ => unreachable!("{function:?} is not a domain predicate"),
    };
}

/// Whether `value` is valid.
pub(crate) fn eval(
    node: &RNode,
    value: Int,
    width: Width,
) -> bool {
    return match node {
        RNode::Const(it) => *it,
        RNode::Or(items) => items.iter().any(|it| eval(it, value, width)),
        RNode::And(items) => items.iter().all(|it| eval(it, value, width)),
        RNode::Not(inner) => !eval(inner, value, width),
        RNode::Interval { operand, .. }
        | RNode::Ne { operand, .. }
        | RNode::Divisible { operand, .. } => {
            test_holds(node, lens_value(operand, value, width))
        }
        RNode::Predicate { function, .. } => predicate_holds(*function, value),
    };
}

impl ResolvedDomain {
    /// Whether `value` is valid.
    pub(crate) fn contains(
        &self,
        value: Int,
        width: Width,
    ) -> bool {
        return eval(&self.per_width[width.index()], value, width);
    }

    /// Whether `-x` is valid for every valid `x`. It only looks at each test by
    /// itself. So `true` is certain, but `false` can also mean that it didn't
    /// find out.
    pub(crate) fn neg_closed(&self) -> bool {
        return self.per_width.iter().all(symmetric);
    }

    /// The same for `x.abs()`.
    pub(crate) fn abs_closed(&self) -> bool {
        return self.per_width.iter().all(abs_closed);
    }

    /// The code that tests `value`. If it is not the same for every width,
    /// each one gets its own `cfg`.
    pub(crate) fn emit(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        let condition =
            |width: Width| emit(&self.per_width[width.index()], value);
        if self.fixed_width() {
            return condition(Width::ALL[0]);
        }
        let emitted = by_width(Width::ALL.map(condition));
        if let [(_, condition)] = &emitted[..] {
            return condition.clone();
        }

        let variants = emitted.into_iter().map(|(cfg, condition)| {
            return quote! {
                #cfg
                let __typekin_domain_valid = #condition;
            };
        });
        return quote! {
            {
                #(#variants)*
                __typekin_domain_valid
            }
        };
    }
}

/// Whether every test gives the same answer for `x` and `-x`.
fn symmetric(node: &RNode) -> bool {
    return match node {
        RNode::Const(_) => true,
        RNode::Or(items) | RNode::And(items) => items.iter().all(symmetric),
        RNode::Not(inner) => symmetric(inner),
        RNode::Interval { operand, .. }
        | RNode::Ne { operand, .. }
        | RNode::Divisible { operand, .. }
            if operand.lens == Some(LensKind::UnsignedAbs) =>
        {
            true
        }
        RNode::Interval { operand, lo, hi } if operand.is_subject() => {
            match (lo, hi) {
                (None, None) => true,
                (Some(lo), Some(hi)) => lo.value == hi.value.negate(),
                _ => false,
            }
        }
        RNode::Ne { operand, value, .. } if operand.is_subject() => {
            *value == Int::NonNegative(0)
        }
        RNode::Divisible { operand, .. } => operand.is_subject(),
        _ => false,
    };
}

/// Whether every test that is true for `x` is also true for `x.abs()`.
fn abs_closed(node: &RNode) -> bool {
    if symmetric(node) {
        return true;
    }
    return match node {
        RNode::Or(items) | RNode::And(items) => items.iter().all(abs_closed),
        RNode::Interval {
            operand,
            lo: Some(lo),
            ..
        } if operand.is_subject() => matches!(lo.value, Int::NonNegative(_)),
        RNode::Predicate { function, .. } => {
            matches!(function, FnName::IsPositive | FnName::IsPowerOfTwo)
        }
        _ => false,
    };
}

/// The code of what is tested: the value, or the call of a method.
fn subject_tokens(
    operand: &Operand,
    value: &TokenStream,
) -> TokenStream {
    return match &operand.call {
        None => quote! { #value },
        Some(call) => quote! { (#value)#call },
    };
}

/// The code of a part. It gets parentheses if it is a list.
fn emit_operand(
    node: &RNode,
    value: &TokenStream,
) -> TokenStream {
    let it = emit(node, value);
    return match node {
        RNode::Or(_) | RNode::And(_) => quote! { (#it) },
        _ => it,
    };
}

/// The code of the domain for one width.
fn emit(
    node: &RNode,
    value: &TokenStream,
) -> TokenStream {
    return match node {
        RNode::Const(true) => quote! { true },
        RNode::Const(false) => quote! { false },
        RNode::Or(items) => {
            let items = items.iter().map(|it| emit_operand(it, value));
            quote! { #(#items)||* }
        }
        RNode::And(items) => {
            let items = items.iter().map(|it| emit_operand(it, value));
            quote! { #(#items)&&* }
        }
        RNode::Not(inner) => {
            let inner = emit_operand(inner, value);
            quote! { (!#inner) }
        }
        RNode::Interval { operand, lo, hi } => {
            let it = subject_tokens(operand, value);
            if let (Some(lo), Some(hi)) = (lo, hi)
                && lo.value == hi.value
                && (lo.inclusive || hi.inclusive)
            {
                let tokens = match lo.inclusive {
                    true => &lo.tokens,
                    false => &hi.tokens,
                };
                return quote! { (#it == (#tokens)) };
            }
            let lo = lo.as_ref().map(|lo| {
                let tokens = &lo.tokens;
                let op = match lo.inclusive {
                    true => quote! { >= },
                    false => quote! { > },
                };
                quote! { (#it #op (#tokens)) }
            });
            let hi = hi.as_ref().map(|hi| {
                let tokens = &hi.tokens;
                let op = match hi.inclusive {
                    true => quote! { <= },
                    false => quote! { < },
                };
                quote! { (#it #op (#tokens)) }
            });
            // `&` instead of `&&`: the compiler then turns both comparisons
            // into a single one. With `&&` it can keep both.
            match (lo, hi) {
                (Some(lo), Some(hi)) => quote! { (#lo & #hi) },
                (Some(it), None) | (None, Some(it)) => it,
                (None, None) => quote! { true },
            }
        }
        RNode::Ne {
            operand, tokens, ..
        } => {
            let it = subject_tokens(operand, value);
            quote! { (#it != (#tokens)) }
        }
        RNode::Divisible {
            operand,
            tokens,
            negated,
            ..
        } => {
            let it = subject_tokens(operand, value);
            match negated {
                false => quote! { ((#it % (#tokens)) == 0) },
                true => quote! { ((#it % (#tokens)) != 0) },
            }
        }
        RNode::Predicate { name, .. } => quote! { ((#value).#name()) },
    };
}
