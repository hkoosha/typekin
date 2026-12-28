//! What a domain means for a float type.
//!
//! This works like `int`: check the types, simplify, and write the code. But
//! floats have some special rules:
//!
//! - **NaN** is in no range, no `{…}` and no `mul(…)`. So it is always in their
//!   opposite: `!{0.5}` contains NaN. If NaN is not valid, an `ieee_float` can
//!   have `Eq`, `Ord` and `Hash`.
//! - **Zero** exists twice. `-0.0 == 0.0`, so both are in `0.0..`. Only
//!   `is_sign_negative` and a few others can tell them apart.
//! - **Rounding:** 0.1 doesn't exactly exist as a float. That is fine for a
//!   range, but not for `mul(0.1)`. It would test for multiples of a slightly
//!   different number, so it is an error.
//! - **Methods:** `floor`, `sqrt` and some others are not in stable `core`.
//!   They need `math = std` or `with = nightly`.
//!
//! The macro often needs to know which values are valid, for example the
//! smallest and the largest one. There are too many floats to try them all. But
//! the answer can only change at the numbers in the domain, and at a few
//! special ones such as infinity. So it is enough to test these and their
//! neighbors (`candidates`).

use std::collections::BTreeMap;
use std::num::FpCategory;

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use syn::parse::{
    Parse,
    ParseStream,
};
use typekin_proof::{
    FloatFlags,
    FloatInterval,
};

use crate::domain::syntax::{
    Atom,
    Const,
    ConstKind,
    Domain,
    Lens,
    Node,
    OperandKey,
    Test,
    collapse,
    group_in_order,
    kleene,
    listing,
};
use crate::zmachinery::forward::{
    CORE_FLOAT,
    CoreFwd,
    FLOAT_MATH,
    InDomain,
    domain_functions,
};
use crate::zmachinery::lib::{
    Named,
    assert_in_order,
    parse_choice,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::{
    MkErr,
    spelled,
};
use crate::zmachinery::values::{
    F,
    FnName,
};

// =============================================================================
// Math provider

/// Where methods such as `sqrt` come from (`math = …`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum MathProvider {
    /// Only what stable `core` has.
    #[default]
    Core,

    /// The standard library.
    Std,

    /// `core::f64::math`, which only nightly has. You get it by
    /// `with = nightly`, so it can't be written after `math =`.
    Nightly,
}

impl Named for MathProvider {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Core, "core"),
        (Self::Std, "std"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(MathProvider::TABLE, 0);

impl Parse for MathProvider {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return parse_choice(input);
    }
}

// =============================================================================
// Can NaN be valid?

impl Domain {
    /// Whether NaN can be valid. This doesn't need the type, because the answer
    /// is the same for `f32` and `f64`.
    pub(crate) fn admits_nan_untyped(&self) -> bool {
        return [
            false,
            true,
        ]
        .into_iter()
        .any(|negative| nan_node(&self.root, negative));
    }
}

/// Whether NaN is valid. `negative` is the sign of the NaN, because
/// `is_sign_negative` can see it.
fn nan_node(
    node: &Node,
    negative: bool,
) -> bool {
    return match node {
        Node::Or(items) => items.iter().any(|it| nan_node(it, negative)),
        Node::And(items) => items.iter().all(|it| nan_node(it, negative)),
        Node::Not(inner) => !nan_node(inner, negative),
        Node::Atom(atom) => nan_atom(atom, negative),
    };
}

/// The same for one test. If a method is called first, NaN stays NaN.
fn nan_atom(
    atom: &Atom,
    negative: bool,
) -> bool {
    return match &atom.test {
        Test::Range { .. } => false,
        Test::Point { negated, .. } | Test::Divisible { negated, .. } => {
            *negated
        }
        Test::Predicate => {
            match atom.lens.as_ref().and_then(|it| it.function) {
                Some(FnName::IsNan) => true,
                Some(FnName::IsSignNegative) => negative,
                Some(FnName::IsSignPositive) => !negative,
                _ => false,
            }
        }
    };
}

// =============================================================================
// Typing

/// What a method needs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Provided {
    /// Nothing, it is in stable `core`.
    Core,
    /// `math = std` or `with = nightly`.
    Provider,
}

/// What is tested: the value itself, or the result of a method.
#[derive(Clone)]
struct Operand {
    /// The call. `None` for the value itself.
    call: Option<Call>,
    /// Tests with the same key can be merged.
    key: OperandKey,
}

impl Operand {
    /// Whether the value itself is tested.
    fn is_subject(&self) -> bool {
        return self.key == OperandKey::Subject;
    }
}

/// The call of a method, such as `copysign(1.0)`.
#[derive(Clone)]
struct Call {
    name: Ident,
    function: FnName,
    /// The arguments as you wrote them.
    args: Vec<TokenStream>,
    /// The same as numbers.
    values: Vec<f64>,
    provided: Provided,
}

/// The value itself.
fn subject() -> Operand {
    return Operand {
        call: None,
        key: OperandKey::Subject,
    };
}

/// The entry of a method in the table `rows`, if a domain can use it like this.
fn domain_row(
    rows: &'static [CoreFwd],
    lens: &Lens,
    used: InDomain,
) -> Option<&'static CoreFwd> {
    return CoreFwd::of(rows, lens.function?).filter(|it| it.lens == used);
}

/// Checks a method and its arguments.
fn type_lens(
    lens: &Lens,
    subject: F,
    math: MathProvider,
) -> syn::Result<Operand> {
    let (row, provided) = float_function(lens, subject, math)?;
    let function = row.name;

    lens.check_arity(row.args.len())?;

    let values = float_args(lens, function, subject)?;
    let args = lens
        .args
        .iter()
        .map(|it| it.tokens.clone())
        .collect::<Vec<_>>();
    return Ok(Operand {
        call: Some(Call {
            name: lens.name.clone(),
            function,
            args,
            values,
            provided,
        }),
        key: OperandKey::of(function, &lens.args),
    });
}

/// Finds the method, and where it comes from.
fn float_function(
    lens: &Lens,
    subject: F,
    math: MathProvider,
) -> syn::Result<(&'static CoreFwd, Provided)> {
    let name = lens.name.to_string();
    return if let Some(row) = domain_row(CORE_FLOAT, lens, InDomain::Float) {
        Ok((row, Provided::Core))
    }
    else if let Some(row) = domain_row(FLOAT_MATH, lens, InDomain::Float) {
        if math == MathProvider::Core {
            return lens.name.fail(format!(
                "{name} needs math = std (std) or with = nightly (no_std, \
                nightly core_float_math)"
            ));
        }
        Ok((row, Provided::Provider))
    }
    else if lens.function == Some(FnName::Powi) {
        lens.name.fail(
            "powi is not supported in domains (its rounding depends on the \
            optimizer)",
        )
    }
    else if domain_row(CORE_FLOAT, lens, InDomain::Predicate).is_some() {
        lens.name.fail(format!(
            "{name} is a predicate; use it alone or negated: {name} or !{name}"
        ))
    }
    else {
        lens.name.fail(format!(
            "unknown domain function {name}; available for {}: {}, and with \
            math = std or nightly: {}",
            subject.name(),
            listing(&domain_functions(CORE_FLOAT, false)),
            listing(&domain_functions(FLOAT_MATH, false)),
        ))
    };
}

/// The arguments as numbers. Stops the build if one of them makes no sense.
fn float_args(
    lens: &Lens,
    function: FnName,
    subject: F,
) -> syn::Result<Vec<f64>> {
    let mut values = Vec::new();
    for arg in &lens.args {
        let value = float_value(arg, subject)?;
        match function {
            FnName::RemEuclid | FnName::DivEuclid => {
                check_divisor(arg, value, subject)?
            }
            FnName::MulAdd if !value.is_finite() => {
                return arg.span.fail("mul_add needs finite constants");
            }
            _ => {}
        }
        values.push(value);
    }
    return Ok(values);
}

/// The number, as it is after rounding to the type. A number that becomes
/// infinity or 0 that way is an error.
fn float_value(
    constant: &Const,
    subject: F,
) -> syn::Result<f64> {
    let value = match &constant.kind {
        ConstKind::Int { .. } | ConstKind::Bound { .. } => {
            return constant
                .span
                .fail("float domains need float literals; write 1.0");
        }
        ConstKind::Float {
            digits,
            suffix,
            negated,
        } => {
            if !suffix.is_empty() && suffix != subject.name() {
                return constant.span.fail(format!(
                    "{suffix} suffix does not match the {} operand",
                    subject.name()
                ));
            }
            let value = parse_in(digits, subject).ok_or_else(|| {
                constant.span.errorful("invalid float constant")
            })?;
            if value.is_infinite() {
                return constant.span.fail(format!(
                    "{} overflows {} to infinity",
                    constant.text(),
                    subject.name()
                ));
            }
            if value == 0.0 && !canonical_decimal(digits).0.is_empty() {
                return constant.span.fail(format!(
                    "{} underflows {} to zero; write 0.0 or a larger \
                    magnitude",
                    constant.text(),
                    subject.name()
                ));
            }
            if *negated { -value } else { value }
        }
        ConstKind::FloatPath {
            ty,
            name,
            consts,
            negated,
        } => {
            if *ty != subject {
                return constant.span.fail(format!(
                    "{}::… does not match the {} operand; write {}::… or a \
                    literal",
                    ty.name(),
                    subject.name(),
                    subject.name()
                ));
            }
            let value = match consts {
                true => const_value(subject, name),
                false => bound_value(subject, name),
            }
            .ok_or_else(|| {
                constant.span.errorful(format!(
                    "unknown {} constant {name}",
                    subject.name()
                ))
            })?;
            if *negated { -value } else { value }
        }
    };
    return Ok(value);
}

/// Reads the digits as an `f32` or `f64`.
fn parse_in(
    digits: &str,
    subject: F,
) -> Option<f64> {
    return match subject {
        F::F032 => digits.parse::<f32>().ok().map(f64::from),
        F::F064 => digits.parse::<f64>().ok(),
    };
}

/// The value of `f64::MAX` and similar constants.
fn bound_value(
    subject: F,
    name: &str,
) -> Option<f64> {
    macro_rules! find {
        ($($name:ident)*) => {
            match (name, subject) {
                $(
                    (stringify!($name), F::F032) => f64::from(f32::$name),
                    (stringify!($name), F::F064) => f64::$name,
                )*
                _ => return None,
            }
        };
    }
    return Some(find!(
        MIN MAX MIN_POSITIVE EPSILON INFINITY NEG_INFINITY
    ));
}

/// The value of `f64::consts::PI` and similar constants.
fn const_value(
    subject: F,
    name: &str,
) -> Option<f64> {
    use core::{
        f32,
        f64,
    };

    macro_rules! find {
        ($($name:ident)*) => {
            match (name, subject) {
                $(
                    (stringify!($name), F::F032) => {
                        f32::consts::$name.into()
                    }
                    (stringify!($name), F::F064) => f64::consts::$name,
                )*
                _ => return None,
            }
        };
    }
    return Some(find!(
        PI TAU E SQRT_2 FRAC_1_SQRT_2 FRAC_PI_2 FRAC_PI_3 FRAC_PI_4 FRAC_PI_6
        FRAC_PI_8 FRAC_1_PI FRAC_2_PI FRAC_2_SQRT_PI LN_2 LN_10 LOG2_E LOG10_E
        LOG2_10 LOG10_2
    ));
}

/// Checks the number in `mul(…)`, `rem_euclid(…)` and `div_euclid(…)`. It must
/// exist exactly as a float (ADR 0002). 0.125 does, but 0.1 doesn't.
fn check_divisor(
    divisor: &Const,
    value: f64,
    subject: F,
) -> syn::Result<()> {
    if value == 0.0 {
        return divisor.span.fail("division by zero");
    }
    if !value.is_finite() {
        return divisor.span.fail("float divisors must be finite");
    }
    if value < 0.0 {
        return divisor.span.fail("negative divisors are not supported");
    }
    if let ConstKind::Float { digits, .. } = &divisor.kind
        && canonical_decimal(digits)
            != canonical_decimal(&format!("{value:.1100}"))
    {
        return divisor.span.fail(format!(
            "{digits} is not exactly representable as {} (it is {}); use a \
            divisor such as 0.125",
            subject.name(),
            exact_decimal(value),
        ));
    }
    return Ok(());
}

/// The digits without zeros at the ends, and where the point is. So `12.50` and
/// `1.25e1` are the same.
fn canonical_decimal(text: &str) -> (String, i64) {
    let text = text.replace('_', "");
    let (mantissa, exponent) = match text.find([
        'e',
        'E',
    ]) {
        Some(index) => (
            &text[..index],
            text[index + 1..].parse::<i64>().unwrap_or_default(),
        ),
        None => (text.as_str(), 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{whole}{fraction}");
    let exponent = exponent + whole.len() as i64;
    let leading = digits.len() - digits.trim_start_matches('0').len();
    let digits = digits.trim_start_matches('0').trim_end_matches('0');
    return (digits.to_owned(), exponent - leading as i64);
}

/// All digits of a float. For 0.1 there are 55 of them.
fn exact_decimal(value: f64) -> String {
    let text = format!("{value:.1100}");
    let text = text.trim_end_matches('0');
    return text.trim_end_matches('.').to_owned();
}

// =============================================================================
// The domain for one type

/// One end of a range.
#[derive(Clone)]
struct Bound {
    value: f64,
    tokens: TokenStream,
    inclusive: bool,
}

/// The domain, after all numbers are known.
#[derive(Clone)]
enum FNode {
    Const(bool),
    Or(Vec<FNode>),
    And(Vec<FNode>),
    Not(Box<FNode>),
    /// A range. Without ends it contains everything but NaN.
    Interval {
        operand: Operand,
        lo: Option<Bound>,
        hi: Option<Bound>,
    },
    Ne {
        operand: Operand,
        value: f64,
        tokens: TokenStream,
    },
    Divisible {
        operand: Operand,
        divisor: f64,
        tokens: TokenStream,
        negated: bool,
    },
    Predicate {
        name: Ident,
        function: FnName,
    },
}

/// A domain for `f32` or `f64`.
#[derive(Clone)]
pub(crate) struct ResolvedFloatDomain {
    subject: F,
    math: MathProvider,
    root: FNode,
}

/// The valid values as ranges, in the format of `typekin-proof`. The flags say
/// whether NaN and the two zeros are valid. The ranges say nothing about them.
#[derive(Debug)]
pub(crate) struct FloatForm {
    pub(crate) intervals: Vec<FloatInterval>,
    pub(crate) flags: FloatFlags,
}

impl Domain {
    /// Makes the domain for this type. It is an error if no value is valid, or
    /// if all are.
    pub(crate) fn resolve_float(
        &self,
        subject: F,
        math: MathProvider,
    ) -> syn::Result<ResolvedFloatDomain> {
        let resolved = ResolvedFloatDomain {
            subject,
            math,
            root: normalize(type_node(&self.root, subject, math)?),
        };
        return match resolved.uniform() {
            Some(false) => self
                .span
                .fail(format!("domain admits no {} value", subject.name())),
            Some(true) => self.span.fail(format!(
                "domain admits every {} value; remove the domain",
                subject.name()
            )),
            None => Ok(resolved),
        };
    }
}

/// Checks the types in the whole domain.
fn type_node(
    node: &Node,
    subject: F,
    math: MathProvider,
) -> syn::Result<FNode> {
    return Ok(match node {
        Node::Or(items) => FNode::Or(
            items
                .iter()
                .map(|it| type_node(it, subject, math))
                .collect::<syn::Result<_>>()?,
        ),
        Node::And(items) => FNode::And(
            items
                .iter()
                .map(|it| type_node(it, subject, math))
                .collect::<syn::Result<_>>()?,
        ),
        Node::Not(inner) => {
            FNode::Not(Box::new(type_node(inner, subject, math)?))
        }
        Node::Atom(atom) => type_atom(atom, subject, math)?,
    });
}

/// Checks the types in one test.
fn type_atom(
    atom: &Atom,
    subject: F,
    math: MathProvider,
) -> syn::Result<FNode> {
    if let Test::Predicate = atom.test {
        let lens = atom.lens.as_ref().expect("predicates have a name");
        return type_predicate(lens, subject);
    }

    let operand = match &atom.lens {
        None => self::subject(),
        Some(lens) => type_lens(lens, subject, math)?,
    };
    let bound = |constant: &Const, inclusive: bool| -> syn::Result<Bound> {
        return Ok(Bound {
            value: float_value(constant, subject)?,
            tokens: constant.tokens.clone(),
            inclusive,
        });
    };

    return Ok(match &atom.test {
        Test::Predicate => unreachable!("handled above"),
        Test::Range { lo, hi, inclusive } => {
            let lo = lo.as_ref().map(|it| bound(it, true)).transpose()?;
            let hi = hi.as_ref().map(|it| bound(it, *inclusive)).transpose()?;
            check_empty_range(atom, &lo, &hi)?;
            clamp(FNode::Interval { operand, lo, hi })
        }
        Test::Point { value, negated } => {
            let it = bound(value, true)?;
            match negated {
                false => clamp(FNode::Interval {
                    operand,
                    lo: Some(it.clone()),
                    hi: Some(it),
                }),
                true => FNode::Ne {
                    operand,
                    value: it.value,
                    tokens: it.tokens,
                },
            }
        }
        Test::Divisible { divisor, negated } => {
            let value = float_value(divisor, subject)?;
            check_divisor(divisor, value, subject)?;
            FNode::Divisible {
                operand,
                divisor: value,
                tokens: divisor.tokens.clone(),
                negated: *negated,
            }
        }
    });
}

/// Checks a test such as `is_finite`.
fn type_predicate(
    lens: &Lens,
    subject: F,
) -> syn::Result<FNode> {
    let Some(row) = domain_row(CORE_FLOAT, lens, InDomain::Predicate)
    else {
        let needs_in = [
            CORE_FLOAT,
            FLOAT_MATH,
        ]
        .into_iter()
        .any(|rows| domain_row(rows, lens, InDomain::Float).is_some());
        if needs_in {
            return Err(lens.needs_in("..=3.0"));
        }
        return lens.name.fail(format!(
            "unknown domain predicate {}; available for {}: {}",
            lens.name,
            subject.name(),
            listing(&domain_functions(CORE_FLOAT, true))
        ));
    };
    lens.check_arity(0)?;
    return Ok(FNode::Predicate {
        name: lens.name.clone(),
        function: row.name,
    });
}

/// Stops the build if a range is empty, such as `2.0..1.0`.
fn check_empty_range(
    atom: &Atom,
    lo: &Option<Bound>,
    hi: &Option<Bound>,
) -> syn::Result<()> {
    if let (Some(lo), Some(hi)) = (lo, hi)
        && (lo.value > hi.value || (lo.value == hi.value && !hi.inclusive))
    {
        return Err(atom.empty_range());
    }
    return Ok(());
}

/// Drops the ends of a range that say nothing, such as `..=f64::INFINITY`. An
/// empty range becomes `false`.
fn clamp(node: FNode) -> FNode {
    let FNode::Interval { operand, lo, hi } = node
    else {
        return node;
    };
    let lo = lo.filter(|it| !(it.value == f64::NEG_INFINITY && it.inclusive));
    let hi = hi.filter(|it| !(it.value == f64::INFINITY && it.inclusive));
    if let (Some(lo), Some(hi)) = (&lo, &hi)
        && (lo.value > hi.value
            || (lo.value == hi.value && !(lo.inclusive && hi.inclusive)))
    {
        return FNode::Const(false);
    }
    return FNode::Interval { operand, lo, hi };
}

// -----------------------------------------------------------------------------
// Simplifying

/// Simplifies the domain.
fn normalize(node: FNode) -> FNode {
    return match node {
        FNode::Or(items) => normalize_or(items),
        FNode::And(items) => normalize_and(items),
        FNode::Not(inner) => match normalize(*inner) {
            FNode::Const(value) => FNode::Const(!value),
            other => FNode::Not(Box::new(other)),
        },
        other => other,
    };
}

/// Simplifies the parts. `a | (b | c)` becomes `a | b | c`, and the same for
/// `&` (if `or` is false).
fn flatten(
    items: Vec<FNode>,
    or: bool,
) -> Vec<FNode> {
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        match (normalize(item), or) {
            (FNode::Or(inner), true) | (FNode::And(inner), false) => {
                result.extend(inner);
            }
            (other, _) => result.push(other),
        }
    }
    return result;
}

/// Which range starts first.
fn cmp_lo(
    left: &Option<Bound>,
    right: &Option<Bound>,
) -> std::cmp::Ordering {
    return match (left, right) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(left), Some(right)) => left
            .value
            .partial_cmp(&right.value)
            .expect("bounds are never NaN")
            .then(right.inclusive.cmp(&left.inclusive)),
    };
}

/// Ranges with the same key can be merged. `None` if it is not a range.
fn interval_key(node: &FNode) -> Option<&OperandKey> {
    return match node {
        FNode::Interval { operand, .. } => Some(&operand.key),
        _ => None,
    };
}

/// Simplifies parts that are combined by `|`.
fn normalize_or(items: Vec<FNode>) -> FNode {
    let items = flatten(items, true);
    if items.iter().any(|it| matches!(it, FNode::Const(true))) {
        return FNode::Const(true);
    }
    let items = items
        .into_iter()
        .filter(|it| !matches!(it, FNode::Const(false)))
        .collect::<Vec<_>>();

    // Merge the ranges that test the same thing.
    let (order, mut groups) = group_in_order(items, interval_key);

    let mut result = Vec::new();
    for entry in order {
        match entry {
            Err(item) => result.push(item),
            Ok(key) => result.extend(merge_union(groups.remove(&key).unwrap())),
        }
    }

    return collapse(result, FNode::Const(false), FNode::Or);
}

/// A range: what is tested, and its two ends.
type Ends = (Operand, Option<Bound>, Option<Bound>);

/// Takes a range apart.
fn parts(node: FNode) -> Ends {
    let FNode::Interval { operand, lo, hi } = node
    else {
        unreachable!("only intervals are grouped");
    };
    return (operand, lo, hi);
}

/// Merges ranges that overlap or touch: `0.0..1.0 | 1.0..2.0` becomes
/// `0.0..2.0`.
fn merge_union(intervals: Vec<FNode>) -> Vec<FNode> {
    let mut parts = intervals.into_iter().map(parts).collect::<Vec<_>>();
    parts.sort_by(|left, right| cmp_lo(&left.1, &right.1));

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
                lo.value < hi.value
                    || (lo.value == hi.value && (lo.inclusive || hi.inclusive))
            }
        };
        if !connected {
            merged.push(next);
            continue;
        }
        current.2 = match (current.2.take(), next.2) {
            (None, _) | (_, None) => None,
            (Some(left), Some(right)) => Some(
                match right.value > left.value
                    || (right.value == left.value && right.inclusive)
                {
                    true => right,
                    false => left,
                },
            ),
        };
    }

    return merged
        .into_iter()
        .map(|(operand, lo, hi)| clamp(FNode::Interval { operand, lo, hi }))
        .collect();
}

/// Simplifies parts that are combined by `&`.
fn normalize_and(items: Vec<FNode>) -> FNode {
    let items = flatten(items, false);
    if items.iter().any(|it| matches!(it, FNode::Const(false))) {
        return FNode::Const(false);
    }
    let items = items
        .into_iter()
        .filter(|it| !matches!(it, FNode::Const(true)))
        .collect::<Vec<_>>();

    // The same for `&`.
    let (order, groups) = group_in_order(items, interval_key);
    let mut ends = BTreeMap::<OperandKey, Ends>::new();
    for (key, group) in groups {
        let mut group = group.into_iter().map(parts);
        let mut current = group.next().expect("a group has an interval");
        for (_, lo, hi) in group {
            intersect_ends(&mut current, lo, hi);
        }
        ends.insert(key, current);
    }

    exclusive_ends(&order, &mut ends);
    let finite_subject = finite_subject(&ends);

    let mut result = Vec::new();
    for entry in order {
        match entry {
            Err(item) => result.push(item),
            Ok(key) => {
                let (operand, lo, hi) = ends[&key].clone();
                match clamp(FNode::Interval { operand, lo, hi }) {
                    FNode::Const(false) => return FNode::Const(false),
                    other => result.push(other),
                }
            }
        }
    }

    let result = result
        .into_iter()
        .filter(|item| !redundant(item, &ends, finite_subject))
        .collect::<Vec<_>>();

    return collapse(result, FNode::Const(true), FNode::And);
}

/// Makes a range smaller, so that it also fits into a second one.
fn intersect_ends(
    ends: &mut Ends,
    lo: Option<Bound>,
    hi: Option<Bound>,
) {
    ends.1 = match (ends.1.take(), lo) {
        (None, other) | (other, None) => other,
        (Some(left), Some(right)) => Some(
            match right.value > left.value
                || (right.value == left.value && !right.inclusive)
            {
                true => right,
                false => left,
            },
        ),
    };
    ends.2 = match (ends.2.take(), hi) {
        (None, other) | (other, None) => other,
        (Some(left), Some(right)) => Some(
            match right.value < left.value
                || (right.value == left.value && !right.inclusive)
            {
                true => right,
                false => left,
            },
        ),
    };
}

/// Removes the end of a range if `!{…}` excludes exactly that value:
/// `0.0.. & !{0.0}` becomes `> 0.0`.
fn exclusive_ends(
    order: &[Result<OperandKey, FNode>],
    ends: &mut BTreeMap<OperandKey, Ends>,
) {
    for item in order {
        let Err(FNode::Ne { operand, value, .. }) = item
        else {
            continue;
        };
        let Some((_, lo, hi)) = ends.get_mut(&operand.key)
        else {
            continue;
        };
        for end in [
            lo,
            hi,
        ]
        .into_iter()
        .flatten()
        {
            if end.inclusive && end.value == *value {
                end.inclusive = false;
            }
        }
    }
}

/// Whether the value is in a range with two finite ends.
fn finite_subject(ends: &BTreeMap<OperandKey, Ends>) -> bool {
    return ends.get(&OperandKey::Subject).is_some_and(|(_, lo, hi)| {
        return lo.as_ref().is_some_and(|it| it.value.is_finite())
            && hi.as_ref().is_some_and(|it| it.value.is_finite());
    });
}

/// Whether a test says nothing new, because a range already excludes these
/// values. An example is `0.0..1.0 & is_finite`.
fn redundant(
    item: &FNode,
    ends: &BTreeMap<OperandKey, Ends>,
    finite_subject: bool,
) -> bool {
    return match item {
        // `!{…}` for a value that is not in the range anyway.
        FNode::Ne { operand, value, .. } => {
            ends.get(&operand.key).is_some_and(|(_, lo, hi)| {
                lo.as_ref().is_some_and(|lo| {
                    *value < lo.value || (*value == lo.value && !lo.inclusive)
                }) || hi.as_ref().is_some_and(|hi| {
                    *value > hi.value || (*value == hi.value && !hi.inclusive)
                })
            })
        }
        // Everything in a range with finite ends is finite.
        FNode::Predicate {
            function: FnName::IsFinite,
            ..
        } => finite_subject,
        _ => false,
    };
}

// -----------------------------------------------------------------------------
// Testing values in the macro itself

/// Calls the method, with the precision of the type. An `f32` rounds
/// differently than an `f64`. If the macro used the wrong one, it could think
/// that a value is valid when it is not.
fn apply(
    call: &Call,
    value: f64,
    subject: F,
) -> f64 {
    macro_rules! apply {
        ($float:ident) => {{
            let value = value as $float;
            let arg = |index: usize| call.values[index] as $float;
            let result = match call.function {
                FnName::Abs => value.abs(),
                FnName::Signum => value.signum(),
                FnName::Copysign => value.copysign(arg(0)),
                FnName::Recip => value.recip(),
                FnName::ToDegrees => value.to_degrees(),
                FnName::ToRadians => value.to_radians(),
                FnName::Floor => value.floor(),
                FnName::Ceil => value.ceil(),
                FnName::Round => value.round(),
                FnName::RoundTiesEven => value.round_ties_even(),
                FnName::Trunc => value.trunc(),
                FnName::Fract => value.fract(),
                FnName::MulAdd => value.mul_add(arg(0), arg(1)),
                FnName::Sqrt => value.sqrt(),
                FnName::Cbrt => value.cbrt(),
                FnName::RemEuclid => value.rem_euclid(arg(0)),
                FnName::DivEuclid => value.div_euclid(arg(0)),
                _ => unreachable!("no domain uses {}", call.function.name()),
            };
            f64::from(result)
        }};
    }
    return match subject {
        F::F032 => apply!(f32),
        F::F064 => apply!(f64),
    };
}

/// What is tested: `value` itself, or the result of the method.
fn operand_value(
    operand: &Operand,
    value: f64,
    subject: F,
) -> f64 {
    return match &operand.call {
        None => value,
        Some(call) => apply(call, value, subject),
    };
}

/// Whether `value` is valid. An `f32` is passed as an `f64`, which can hold it
/// exactly.
fn eval(
    node: &FNode,
    value: f64,
    subject: F,
) -> bool {
    return match node {
        FNode::Const(it) => *it,
        FNode::Or(items) => items.iter().any(|it| eval(it, value, subject)),
        FNode::And(items) => items.iter().all(|it| eval(it, value, subject)),
        FNode::Not(inner) => !eval(inner, value, subject),
        FNode::Interval { operand, lo, hi } => {
            let it = operand_value(operand, value, subject);
            !it.is_nan()
                && lo.as_ref().is_none_or(|lo| match lo.inclusive {
                    true => it >= lo.value,
                    false => it > lo.value,
                })
                && hi.as_ref().is_none_or(|hi| match hi.inclusive {
                    true => it <= hi.value,
                    false => it < hi.value,
                })
        }
        FNode::Ne {
            operand,
            value: other,
            ..
        } => operand_value(operand, value, subject) != *other,
        FNode::Divisible {
            operand,
            divisor,
            negated,
            ..
        } => {
            (operand_value(operand, value, subject) % divisor == 0.0)
                != *negated
        }
        FNode::Predicate { function, .. } => {
            predicate(*function, Class::of(value, subject).witness())
        }
    };
}

/// The answer of a method such as `is_nan`.
fn predicate(
    function: FnName,
    value: f64,
) -> bool {
    return match function {
        FnName::IsNan => value.is_nan(),
        FnName::IsFinite => value.is_finite(),
        FnName::IsInfinite => value.is_infinite(),
        FnName::IsNormal => value.is_normal(),
        FnName::IsSubnormal => value.is_subnormal(),
        FnName::IsSignPositive => value.is_sign_positive(),
        FnName::IsSignNegative => value.is_sign_negative(),
        _ => unreachable!("{} is not a float query", function.name()),
    };
}

/// The next float above or below `value`.
fn step(
    value: f64,
    subject: F,
    up: bool,
) -> f64 {
    return match (subject, up) {
        (F::F032, true) => f64::from((value as f32).next_up()),
        (F::F032, false) => f64::from((value as f32).next_down()),
        (F::F064, true) => value.next_up(),
        (F::F064, false) => value.next_down(),
    };
}

/// Collects the numbers where the answer can change. If a method or `mul` is
/// used, they are not known. Then the error says why.
fn breakpoints_of(
    node: &FNode,
    breakpoints: &mut Vec<f64>,
) -> Result<(), String> {
    let on_value = |operand: &Operand| {
        return match &operand.call {
            None => Ok(()),
            Some(call) => {
                Err(format!("the domain uses `{}`", call.function.name()))
            }
        };
    };
    match node {
        FNode::Const(_) | FNode::Predicate { .. } => {}
        FNode::Or(items) | FNode::And(items) => {
            for item in items {
                breakpoints_of(item, breakpoints)?;
            }
        }
        FNode::Not(inner) => breakpoints_of(inner, breakpoints)?,
        FNode::Interval { operand, lo, hi } => {
            on_value(operand)?;
            breakpoints.extend(lo.iter().chain(hi).map(|it| it.value));
        }
        FNode::Ne { operand, value, .. } => {
            on_value(operand)?;
            breakpoints.push(*value);
        }
        FNode::Divisible { .. } => {
            return Err("the domain uses `mul`".to_string());
        }
    }
    return Ok(());
}

/// The ranges of a domain that is nothing but ranges. `None` otherwise. An end
/// that is `None` is open.
fn value_intervals(
    node: &FNode
) -> Option<Vec<(Option<&Bound>, Option<&Bound>)>> {
    return match node {
        FNode::Const(true) => Some(vec![(None, None)]),
        FNode::Const(false) => Some(Vec::new()),
        FNode::Interval { operand, lo, hi } if operand.call.is_none() => {
            Some(vec![(lo.as_ref(), hi.as_ref())])
        }
        FNode::Or(items) => {
            let mut result = Vec::new();
            for item in items {
                result.extend(value_intervals(item)?);
            }
            Some(result)
        }
        _ => None,
    };
}

impl ResolvedFloatDomain {
    /// The ranges as text, such as `0.0..=0.5 | 1.0..`. `None` if they can't be
    /// written like that.
    pub(crate) fn interval_text(&self) -> Option<String> {
        let mut text = String::new();
        for (lo, hi) in value_intervals(&self.root)? {
            if !text.is_empty() {
                text.push_str(" | ");
            }
            if lo.is_none() && hi.is_none() {
                return Some("!is_nan".to_string());
            }
            if let Some(lo) = lo {
                if !lo.inclusive {
                    return None;
                }
                text.push_str(&spelled(&lo.tokens));
            }
            text.push_str("..");
            if let Some(hi) = hi {
                if hi.inclusive {
                    text.push('=');
                }
                text.push_str(&spelled(&hi.tokens));
            }
        }
        return (!text.is_empty()).then_some(text);
    }

    /// Whether `value` is valid.
    pub(crate) fn contains(
        &self,
        value: f64,
    ) -> bool {
        return eval(&self.root, value, self.subject);
    }

    /// Values that are enough to test: all numbers where the answer can change,
    /// both with plus and minus, and their neighbors. Between two of these the
    /// answer is always the same.
    fn candidates(
        &self,
        node: &FNode,
    ) -> Result<Vec<f64>, String> {
        let limit = |name| bound_value(self.subject, name).expect("a limit");
        let (max, min_positive) = (limit("MAX"), limit("MIN_POSITIVE"));
        let mut breakpoints = vec![
            0.0,
            min_positive,
            max,
            f64::INFINITY,
        ];
        breakpoints_of(node, &mut breakpoints)?;
        return Ok(breakpoints
            .iter()
            .flat_map(|&it| {
                [
                    it,
                    -it,
                ]
            })
            .flat_map(|it| {
                return [
                    it,
                    step(it, self.subject, true),
                    step(it, self.subject, false),
                ];
            })
            .collect());
    }

    /// The same in order, and each only once. `-0.0` and `0.0` are both kept.
    fn sorted_candidates(
        &self,
        node: &FNode,
    ) -> Result<Vec<f64>, String> {
        let mut candidates = self.candidates(node)?;
        candidates.sort_unstable_by(f64::total_cmp);
        // `==` would drop one of the zeros.
        candidates.dedup_by(|a, b| a.to_bits() == b.to_bits());
        return Ok(candidates);
    }

    /// `Some(true)` if every value is valid, `Some(false)` if none is. `None`
    /// otherwise, or if it is not known.
    fn uniform(&self) -> Option<bool> {
        if let FNode::Const(it) = self.root {
            return Some(it);
        }
        let candidates = self.candidates(&self.root).ok()?;
        let mut verdicts = candidates
            .into_iter()
            .chain([
                f64::NAN,
                -f64::NAN,
            ])
            .map(|it| self.contains(it));
        let first = verdicts.next().expect("a candidate");
        return verdicts.all(|it| it == first).then_some(first);
    }

    /// All candidates, and whether they are valid. If the domain only has
    /// ranges, this is faster than testing each one.
    fn members(&self) -> Result<Vec<(f64, bool)>, String> {
        let candidates = self.sorted_candidates(&self.root)?;
        let Some(intervals) = value_intervals(&self.root)
        else {
            return Ok(candidates
                .into_iter()
                .map(|it| (it, self.contains(it)))
                .collect());
        };
        // The candidates are sorted, so each range covers some of them in a
        // row. NaN is not one of them, and both zeros are in the same ranges.
        let mut covers = vec![0isize; candidates.len() + 1];
        for (lo, hi) in intervals {
            let start = candidates.partition_point(|&it| {
                return lo.is_some_and(|lo| match lo.inclusive {
                    true => it < lo.value,
                    false => it <= lo.value,
                });
            });
            let end = candidates.partition_point(|&it| {
                return hi.is_none_or(|hi| match hi.inclusive {
                    true => it <= hi.value,
                    false => it < hi.value,
                });
            });
            if start < end {
                covers[start] += 1;
                covers[end] -= 1;
            }
        }
        let mut covered = 0;
        return Ok(candidates
            .into_iter()
            .zip(covers)
            .map(|(it, change)| {
                covered += change;
                return (it, covered > 0);
            })
            .collect());
    }

    /// The valid values as ranges, or why that's not possible.
    pub(crate) fn form(&self) -> Result<FloatForm, String> {
        return self.form_of(&self.root);
    }

    /// The same for a part of the domain.
    fn form_of(
        &self,
        node: &FNode,
    ) -> Result<FloatForm, String> {
        let passes = |value| eval(node, value, self.subject);
        let nan = passes(f64::NAN);
        if nan != passes(-f64::NAN) {
            // There is only one flag for NaN, and its sign can change when an
            // `f32` becomes an `f64`.
            return Err("the domain distinguishes NaNs by sign".to_string());
        }

        let bits = |value: f64| match self.subject {
            F::F032 => u64::from((value as f32).to_bits()),
            F::F064 => value.to_bits(),
        };
        let mut intervals = Vec::new();
        if let Some(ranges) = value_intervals(node) {
            // These are already sorted and merged. Move each end to the last
            // value that is still valid. If nothing is left, drop the range.
            for (lo, hi) in ranges {
                let (lo, left) = lo.map_or((f64::NEG_INFINITY, true), |it| {
                    (it.value, it.inclusive)
                });
                let (hi, right) = hi.map_or((f64::INFINITY, true), |it| {
                    (it.value, it.inclusive)
                });
                let first = if left {
                    lo
                }
                else {
                    step(lo, self.subject, true)
                };
                let last = if right {
                    hi
                }
                else {
                    step(hi, self.subject, false)
                };
                if first <= last
                    && (left || lo < first)
                    && (right || last < hi)
                    && (first != 0.0 || last != 0.0)
                {
                    intervals.push(FloatInterval {
                        lo: bits(first),
                        hi: bits(last),
                    });
                }
            }
        }
        else {
            // The answer only changes between two candidates that are
            // neighbors. So everything between two valid ones in a row is valid
            // too. The zeros are not included, because they have their own
            // flags.
            let mut run = None;
            for value in self.sorted_candidates(node)? {
                if value == 0.0 {
                    continue;
                }
                if passes(value) {
                    let end = bits(value);
                    run.get_or_insert(FloatInterval { lo: end, hi: end }).hi =
                        end;
                }
                else {
                    intervals.extend(run.take());
                }
            }
            intervals.extend(run);
        }
        return Ok(FloatForm {
            intervals,
            flags: FloatFlags {
                nan,
                neg_zero: passes(-0.0),
                pos_zero: passes(0.0),
            },
        });
    }

    /// The smallest and the largest valid number, or why they are not known. If
    /// both zeros are valid, this uses `0.0`.
    pub(crate) fn extremes(&self) -> Result<(f64, f64), String> {
        return self.extremes_of(&self.members()?);
    }

    /// The same for these candidates.
    fn extremes_of(
        &self,
        members: &[(f64, bool)],
    ) -> Result<(f64, f64), String> {
        let mut found = members.iter().filter(|(_, member)| *member);
        let least = found.next().map(|(it, _)| *it);
        let greatest = found.next_back().map(|(it, _)| *it).or(least);
        let (Some(least), Some(greatest)) = (least, greatest)
        else {
            return Err("the domain admits only NaN".to_string());
        };
        let positive_zero = |it: f64| {
            return match it == 0.0 && self.contains(0.0) {
                true => 0.0,
                false => it,
            };
        };
        return Ok((positive_zero(least), positive_zero(greatest)));
    }

    /// The same as `extremes`, but only if there are no gaps and NaN is not
    /// valid. Then a number outside can be moved to the nearest end
    /// (`make_clamped`).
    pub(crate) fn interval(&self) -> Option<(f64, f64)> {
        if self.admits_nan() {
            return None;
        }
        let members = self.members().ok()?;
        let (least, greatest) = self.extremes_of(&members).ok()?;
        return members
            .iter()
            .filter(|(it, _)| least <= *it && *it <= greatest)
            .all(|(_, member)| *member)
            .then_some((least, greatest));
    }

    /// Whether NaN is valid.
    pub(crate) fn admits_nan(&self) -> bool {
        return self.contains(f64::NAN) || self.contains(-f64::NAN);
    }

    /// Whether `0.0` is valid, or `-0.0` (`negative`). It also says yes if that
    /// is not known. The macro can't be sure what a method of `math` returns on
    /// the machine where your code runs.
    pub(crate) fn admits_zero(
        &self,
        negative: bool,
    ) -> bool {
        let class = Class {
            negative,
            category: FpCategory::Zero,
        };
        let zero = class.witness();
        return class.span_verdict(&self.root, (zero, zero), self.subject)
            != Some(false);
    }

    /// Whether `min`, `max` and `clamp` always return a valid value. They
    /// return one of their operands. Only the sign of a NaN can change.
    pub(crate) fn select_closed(&self) -> bool {
        return self.contains(f64::NAN) == self.contains(-f64::NAN);
    }

    /// Whether `-x` is valid for every valid `x`. `false` can also mean that it
    /// didn't find out.
    pub(crate) fn neg_closed(&self) -> bool {
        return symmetric(&self.root);
    }

    /// The same for `x.abs()`.
    pub(crate) fn abs_closed(&self) -> bool {
        return abs_closed(&self.root);
    }

    /// The same for `x.signum()`. The result is 1.0 or -1.0, or NaN with any
    /// sign.
    pub(crate) fn signum_closed(&self) -> bool {
        return Class::all()
            .filter(|class| {
                class.verdict(&self.root, self.subject) != Some(false)
            })
            .all(|class| match (class.category, class.negative) {
                (FpCategory::Nan, _) => {
                    self.contains(f64::NAN) && self.contains(-f64::NAN)
                }
                (_, true) => self.contains(-1.0),
                (_, false) => self.contains(1.0),
            });
    }

    /// The answer of a method such as `is_nan`, if it is the same for every
    /// valid value.
    pub(crate) fn query(
        &self,
        function: FnName,
    ) -> Option<bool> {
        let mut answers = Class::all()
            .filter(|class| {
                class.verdict(&self.root, self.subject) != Some(false)
            })
            .map(|class| predicate(function, class.witness()));
        let first = answers.next()?;
        return answers.all(|it| it == first).then_some(first);
    }

    /// The code that tests `value`.
    pub(crate) fn emit(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        return emit(&self.root, value, self.subject, self.math);
    }
}

/// Whether the method returns the same for `x` and `-x`.
fn sign_blind(operand: &Operand) -> bool {
    return operand.call.as_ref().is_some_and(|it| {
        matches!(it.function, FnName::Abs | FnName::Copysign)
    });
}

/// Whether every test gives the same answer for `x` and `-x`.
fn symmetric(node: &FNode) -> bool {
    return match node {
        FNode::Const(_) => true,
        FNode::Or(items) | FNode::And(items) => items.iter().all(symmetric),
        FNode::Not(inner) => symmetric(inner),
        FNode::Interval { operand, .. }
        | FNode::Ne { operand, .. }
        | FNode::Divisible { operand, .. }
            if sign_blind(operand) =>
        {
            true
        }
        FNode::Interval { operand, lo, hi } if operand.is_subject() => {
            match (lo, hi) {
                (None, None) => true,
                (Some(lo), Some(hi)) => {
                    lo.value == -hi.value && lo.inclusive == hi.inclusive
                }
                _ => false,
            }
        }
        FNode::Ne { operand, value, .. } if operand.is_subject() => {
            *value == 0.0
        }
        // `%` keeps the sign of the value, and `-0.0 == 0.0`.
        FNode::Divisible { operand, .. } => operand.is_subject(),
        FNode::Predicate { function, .. } => {
            !matches!(function, FnName::IsSignPositive | FnName::IsSignNegative)
        }
        _ => false,
    };
}

/// Whether every test that is true for `x` is also true for `x.abs()`.
fn abs_closed(node: &FNode) -> bool {
    if symmetric(node) {
        return true;
    }
    return match node {
        FNode::Or(items) | FNode::And(items) => items.iter().all(abs_closed),
        // For these values, `x.abs() == x`.
        FNode::Interval {
            operand,
            lo: Some(lo),
            ..
        } if operand.is_subject() => lo.value >= 0.0,
        FNode::Predicate { function, .. } => {
            *function == FnName::IsSignPositive
        }
        _ => false,
    };
}

// -----------------------------------------------------------------------------
// Kinds of floats

/// A kind of float: its sign, and whether it is NaN, infinite, zero, subnormal
/// or normal. Methods such as `is_nan` return the same for all floats of one
/// kind.
#[derive(Clone, Copy)]
struct Class {
    negative: bool,
    category: FpCategory,
}

impl Class {
    /// All ten of them.
    fn all() -> impl Iterator<Item = Self> {
        return [
            FpCategory::Nan,
            FpCategory::Infinite,
            FpCategory::Zero,
            FpCategory::Subnormal,
            FpCategory::Normal,
        ]
        .into_iter()
        .flat_map(|category| {
            return [
                false,
                true,
            ]
            .map(|negative| Self { negative, category });
        });
    }

    /// The kind of `value`. The type matters, because a subnormal `f32` is a
    /// normal `f64`.
    fn of(
        value: f64,
        subject: F,
    ) -> Self {
        let category = match subject {
            F::F032 => (value as f32).classify(),
            F::F064 => value.classify(),
        };
        return Self {
            negative: value.is_sign_negative(),
            category,
        };
    }

    /// A float of this kind. For NaN, infinity and zero, there is no other that
    /// could give a different answer. For the other two it is only an example.
    fn witness(self) -> f64 {
        let it = match self.category {
            FpCategory::Nan => f64::NAN,
            FpCategory::Infinite => f64::INFINITY,
            FpCategory::Zero => 0.0,
            FpCategory::Subnormal => f64::from_bits(1),
            FpCategory::Normal => 1.0,
        };
        return if self.negative { -it } else { it };
    }

    /// The smallest and the largest float of this kind. `None` for NaN,
    /// infinity and zero, which need no range.
    fn span(
        self,
        subject: F,
    ) -> Option<(f64, f64)> {
        let (first, last) = match (self.category, subject) {
            (FpCategory::Subnormal, F::F032) => (
                f64::from(0.0_f32.next_up()),
                f64::from(f32::MIN_POSITIVE.next_down()),
            ),
            (FpCategory::Subnormal, F::F064) => {
                (0.0_f64.next_up(), f64::MIN_POSITIVE.next_down())
            }
            (FpCategory::Normal, F::F032) => {
                (f64::from(f32::MIN_POSITIVE), f64::from(f32::MAX))
            }
            (FpCategory::Normal, F::F064) => (f64::MIN_POSITIVE, f64::MAX),
            _ => return None,
        };
        return Some(match self.negative {
            true => (-last, -first),
            false => (first, last),
        });
    }

    /// Whether all floats of this kind are valid (`Some(true)`), or none
    /// (`Some(false)`). `None` if only some are, or if it is not known.
    fn verdict(
        self,
        node: &FNode,
        subject: F,
    ) -> Option<bool> {
        return match self.span(subject) {
            None => Some(eval(node, self.witness(), subject)),
            Some((first, last)) => {
                self.span_verdict(node, (first, last), subject)
            }
        };
    }

    /// The same for all floats from `first` to `last`, which must be of this
    /// kind.
    fn span_verdict(
        self,
        node: &FNode,
        (first, last): (f64, f64),
        subject: F,
    ) -> Option<bool> {
        let verdict =
            |it: &FNode| self.span_verdict(it, (first, last), subject);
        return match node {
            FNode::Const(it) => Some(*it),
            FNode::Or(items) => kleene(items.iter().map(verdict), true),
            FNode::And(items) => kleene(items.iter().map(verdict), false),
            FNode::Not(inner) => verdict(inner).map(|it| !it),
            FNode::Interval { operand, .. }
            | FNode::Ne { operand, .. }
            | FNode::Divisible { operand, .. }
                if self.category == FpCategory::Zero
                    && operand
                        .call
                        .as_ref()
                        .is_none_or(|call| call.provided == Provided::Core) =>
            {
                Some(eval(node, first, subject))
            }
            FNode::Interval { operand, lo, hi } if operand.is_subject() => {
                let below = hi.as_ref().is_some_and(|hi| {
                    hi.value < first || (hi.value == first && !hi.inclusive)
                });
                let above = lo.as_ref().is_some_and(|lo| {
                    lo.value > last || (lo.value == last && !lo.inclusive)
                });
                if below || above {
                    Some(false)
                }
                // If both ends are in the range, so is everything between them.
                else if eval(node, first, subject)
                    && eval(node, last, subject)
                {
                    Some(true)
                }
                else {
                    None
                }
            }
            FNode::Ne { operand, value, .. } if operand.is_subject() => {
                (*value < first || *value > last).then_some(true)
            }
            FNode::Predicate { function, .. } => {
                Some(predicate(*function, self.witness()))
            }
            _ => None,
        };
    }
}

/// The code of what is tested: the value, or the call of a method.
fn operand_tokens(
    operand: &Operand,
    value: &TokenStream,
    subject: F,
    math: MathProvider,
) -> TokenStream {
    let Some(call) = &operand.call
    else {
        return quote! { #value };
    };
    let name = &call.name;
    let args = call.args.iter().map(|it| quote! { (#it) });
    return match (call.provided, math) {
        (Provided::Provider, MathProvider::Nightly) => {
            let ty = format_ident!("{}", subject.name());
            quote! { ::core::#ty::math::#name(#value #(, #args)*) }
        }
        _ => quote! { (#value).#name(#(#args),*) },
    };
}

/// The code of a part. It gets parentheses if it is a list.
fn emit_operand(
    node: &FNode,
    value: &TokenStream,
    subject: F,
    math: MathProvider,
) -> TokenStream {
    let it = emit(node, value, subject, math);
    return match node {
        FNode::Or(_) | FNode::And(_) => quote! { (#it) },
        _ => it,
    };
}

/// The code of the domain.
fn emit(
    node: &FNode,
    value: &TokenStream,
    subject: F,
    math: MathProvider,
) -> TokenStream {
    return match node {
        FNode::Const(true) => quote! { true },
        FNode::Const(false) => quote! { false },
        FNode::Or(items) => {
            let items = items
                .iter()
                .map(|it| emit_operand(it, value, subject, math));
            quote! { #(#items)||* }
        }
        FNode::And(items) => {
            let items = items
                .iter()
                .map(|it| emit_operand(it, value, subject, math));
            quote! { #(#items)&&* }
        }
        FNode::Not(inner) => {
            let inner = emit_operand(inner, value, subject, math);
            quote! { (!#inner) }
        }
        FNode::Interval { operand, lo, hi } => {
            let it = operand_tokens(operand, value, subject, math);
            if let (Some(lo), Some(hi)) = (lo, hi)
                && lo.value == hi.value
                && lo.inclusive
                && hi.inclusive
            {
                let tokens = &lo.tokens;
                return quote! { (#it == (#tokens)) };
            }
            let lo = lo.as_ref().map(|lo| {
                let tokens = &lo.tokens;
                match lo.inclusive {
                    true => quote! { (#it >= (#tokens)) },
                    false => quote! { (#it > (#tokens)) },
                }
            });
            let hi = hi.as_ref().map(|hi| {
                let tokens = &hi.tokens;
                match hi.inclusive {
                    true => quote! { (#it <= (#tokens)) },
                    false => quote! { (#it < (#tokens)) },
                }
            });
            match (lo, hi) {
                (Some(lo), Some(hi)) => quote! { (#lo && #hi) },
                (Some(it), None) | (None, Some(it)) => it,
                (None, None) => quote! { (!(#it).is_nan()) },
            }
        }
        FNode::Ne {
            operand, tokens, ..
        } => {
            let it = operand_tokens(operand, value, subject, math);
            quote! { (#it != (#tokens)) }
        }
        FNode::Divisible {
            operand,
            tokens,
            negated,
            ..
        } => {
            let it = operand_tokens(operand, value, subject, math);
            match negated {
                false => quote! { ((#it % (#tokens)) == 0.0) },
                true => quote! { ((#it % (#tokens)) != 0.0) },
            }
        }
        FNode::Predicate { name, .. } => quote! { ((#value).#name()) },
    };
}
