use std::sync::LazyLock;

use crate::fx_compile_pass::LITERAL_PROVIDER_CRATE;
use crate::*;

/// Depends on `literal_provider`, a sibling fixture directory; `facet` for the
/// cases of `facet` targets.
pub(crate) const REJECTED: Fixture = Fixture {
    name: "rejected",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    features: &["facet_std"],
    dependencies: r#"literal_provider = { path = "../literal_provider" }"#,
};

pub(crate) static CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    LazyLock::force(&LITERAL_PROVIDER_CRATE);
    return check(
        &REJECTED,
        &rejections(&[
            &ABSENT_EXTREME,
            &HIDDEN_TUPLE_CONSTRUCTION,
            &HIDDEN_FIELD_ACCESS,
            &HIDDEN_FN_LOCAL_VALIDATOR,
            &FORBIDDEN_DEFAULT_UNSAFE,
            &FORBIDDEN_PROVEN_UNSAFE,
            &FORBIDDEN_BITFLAG_UNSAFE,
            &FORBIDDEN_TEXT_UNSAFE,
            &FORBIDDEN_PACKED_UNSAFE,
            &BITFLAG_VARIANT_OUTSIDE_DOMAIN,
            &BITFLAG_NON_CONST_CALLBACK,
            &BITFLAG_PRIVATE_VALUE,
            &FRIEND_DIRECTION,
            &LOSSY_INTEGRAL_FRIEND,
            &FLOAT_FRIEND_OF_INTEGRAL,
            &FRIENDS_VALUE_WITHOUT_INTO,
            &NON_COPY_REL_FRIEND,
            &NON_COPY_GENERIC_REL_FRIEND,
            &LIFETIME_ESCAPE,
            &LITERAL_SAME_NAMED_TYPE,
            &LITERAL_PATH_OF_ANOTHER_TYPE,
            &LITERAL_EXPORT_OF_ONE_MACRO,
            &LITERAL_OUTER_GENERICS,
            &LITERAL_OUTSIDE_DOMAIN,
            &LITERAL_FLOAT_OUTSIDE_DOMAIN,
            &LITERAL_FAILING_CALLBACK,
            &LITERAL_TOKENS_UNQUOTED,
            &LITERAL_NOUN,
            &TEXT_LITERAL_CONSTRAINT,
            &TEXT_LITERAL_DOMAIN,
            &TEXT_LITERAL_CALLBACK,
            &TEXT_LITERAL_NON_CONST_CALLBACK,
            &INTEGRAL_NON_CONST_CALLBACK,
            &STATIC_TEXT_NON_CONST_CALLBACK,
            &NONE_VALIDATION_NOT_CONST,
            &NONE_BIT_COUNT_NOT_CONST,
            &FUNNEL_SHIFT_NOT_CONST,
            &SQRT_DOMAIN_NOT_CONST,
            &WITHIN_OUTSIDE_DOMAIN,
            &WITHIN_REFINED_SOURCE,
            &WITHIN_OUTSIDE_RAW_RANGE,
            &WITHIN_FAILING_CALLBACK,
            &WITHIN_OPAQUE_SOURCE,
            &WITHIN_OVER_BUDGET,
            &WITHIN_VIA_OUTSIDE_DOMAIN,
            &TYPEKIN_FRIEND_UNPUBLISHED,
            &TYPEKIN_FRIEND_LOSSY,
            &TYPEKIN_TEXT_FRIEND_OWNED_SOURCE,
            &WITHIN_OTHER_CRATE,
            &BARE_DEPENDENCY_PATH,
            &WITHIN_POINTER_WIDTH,
            &WITHIN_OF_UNDER_CHECKED,
            &WITHIN_GENERIC_TARGET_CHECKED,
            &WITHIN_UNVOUCHED_UNDER_CHECKED,
            &WITHIN_SOURCE_WITHOUT_DOMAIN,
            &FOREIGN_DOMAIN,
            &FORBIDDEN_VOUCH,
            &FLOAT_AS_INTEGER,
            &FLOAT_NARROWING,
            &INTEGER_INEXACT,
            &FLOAT_OUTSIDE,
            &IMPLIED_INEXACT,
            &REFINE_CALLBACK_OUTSIDE_DOMAIN,
            &REFINE_NON_CONST_CALLBACK,
            &PROVE_ENUMERATION_REFUTED,
            &PROVE_ENUMERATION_FORWARD,
            &RESCALE_HOLEY_SOURCE,
            &RESCALE_POINT_SOURCE,
            &RESCALE_GRANTS_NO_MAKE,
            &RESCALE_GENERIC_TARGET_CHECKED,
            &FACET_WITHIN_OUTSIDE_DOMAIN,
            &FACET_WITHIN_OPAQUE_SOURCE,
            &FACET_WITHIN_OVER_BUDGET,
            &FACET_RESCALE_HOLEY_SOURCE,
            &PACKED_FIELD_TOO_WIDE,
            &PACKED_SIGNED_FIELD_TOO_WIDE,
            &PACKED_NON_ZERO_UNPROVEN,
            &PACKED_UNVOUCHED_ZERO,
            &PACKED_NON_CONST_FIELD,
            &PACKED_PACKED_FIELD_TOO_WIDE,
            &PACKED_PLAIN_ENUM_FIELD,
            &PACKED_FLOAT_BACKED_FIELD,
            &PACKED_ALIASED_PRIMITIVE_FIELD,
        ]),
    );
});

/// Built, not checked: constants used only by generic code are evaluated
/// where it is instantiated (a generic target's proofs of friends that
/// mention its parameters). `facet` for the cases of `facet` targets.
pub(crate) const REJECTED_BUILT: Fixture = Fixture {
    name: "rejected_built",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    features: &["facet"],
    dependencies: "",
};

pub(crate) static BUILT: LazyLock<Checked> = LazyLock::new(|| {
    return compile(
        &REJECTED_BUILT,
        &rejections(&[
            &WITHIN_GENERIC_TARGET,
            &REFINE_GENERIC,
            &PROVE_ENUMERATION_GENERIC,
            &RESCALE_GENERIC_TARGET,
            &FACET_WITHIN_GENERIC_TARGET,
            &FACET_RESCALE_GENERIC_TARGET,
        ]),
    );
});

pub(crate) const ABSENT_EXTREME: Rejection = Rejection {
    name: "absent_extreme_fails_const_unwrap",
    expected: "called `Option::unwrap()` on a `None` value",
    source: r#"
use typekin::proof::IntKin;

#[typekin::integral(domain = count_ones in {3})]
struct Sparse(u16);

const _: Sparse = Sparse::DOMAIN.min().unwrap();
"#,
};

// -------------------------------------------------------------------------
// Hiding

pub(crate) const HIDDEN_TUPLE_CONSTRUCTION: Rejection = Rejection {
    name: "hidden_type_rejects_tuple_construction_in_defining_module",
    expected: "cannot initialize a tuple struct which contains private fields",
    source: r#"
#[typekin::integral(konst = none)]
pub struct Port(u16);

pub fn forge() -> Port {
    return Port(5);
}
"#,
};

pub(crate) const HIDDEN_FIELD_ACCESS: Rejection = Rejection {
    name: "hidden_type_rejects_field_access_in_defining_module",
    expected: "field `0` of struct `hidden_type_rejects_field_access_in_defining_module::__port::Port` is private",
    source: r#"
#[typekin::integral(konst = none)]
pub struct Port(u16);

pub fn peek(port: Port) -> u16 {
    return port.0;
}
"#,
};

pub(crate) const HIDDEN_FN_LOCAL_VALIDATOR: Rejection = Rejection {
    name: "hidden_type_cannot_see_fn_local_validator",
    expected: "cannot find function `is_valid` in module `super`",
    source: r#"
pub fn local() {
    const fn is_valid(raw: u8) -> bool { raw != 0 }

    #[typekin::integral(konst = none, domain = self::is_valid(_))]
    struct Local(u8);
}
"#,
};

// -------------------------------------------------------------------------
// Generated `unsafe`: reported at the type's name (ADR 0011)

pub(crate) const SWITCH_REJECTIONS: Fixture = Fixture {
    name: "unsafe_switch_rejections",
    toolchain: Toolchain::Stable,
    target: None,
    header: "",
    features: &["facet"],
    dependencies: "",
};

pub(crate) const SWITCH_PATTERN: Rejection = Rejection {
    name: "switch_rejects_pattern",
    expected: "needs `unsafe_code = allow`, but TYPEKIN_NO_UNSAFE=1",
    source: "
#[typekin::integral(
    domain = 1..=100,
    storage = pattern,
    with = nightly,
    unsafe_code = allow,
)]
pub struct Level(u8);
",
};

pub(crate) const SWITCH_AS_REF: Rejection = Rejection {
    name: "switch_rejects_nonzero_as_ref",
    expected: "needs `unsafe_code = allow`, but TYPEKIN_NO_UNSAFE=1",
    source: "
#[typekin::integral(
    domain = 1..,
    with = as_ref,
    unsafe_code = allow,
)]
pub struct Count(u32);
",
};

pub(crate) static SWITCH_ERRORS: LazyLock<Checked> = LazyLock::new(|| {
    return check_with_env(
        &SWITCH_REJECTIONS,
        &rejections(&[
            &SWITCH_PATTERN,
            &SWITCH_AS_REF,
        ]),
        &[("TYPEKIN_NO_UNSAFE", Some("1"))],
    );
});

/// Enum storage built by `transmute` (U5).
pub(crate) const FORBIDDEN_DEFAULT_UNSAFE: Rejection = Rejection {
    name: "forbidden_unsafe_code_rejects_default_unsafe",
    expected: "of an `unsafe`",
    source: r#"
#![forbid(unsafe_code)]

#[typekin::integral(domain = 1..=100)]
pub struct Level(u8);
"#,
};

/// The hull assumed on reads (U1) and proven arithmetic (U3).
pub(crate) const FORBIDDEN_PROVEN_UNSAFE: Rejection = Rejection {
    name: "forbidden_unsafe_code_rejects_proven_unsafe",
    expected: "of an `unsafe`",
    source: r#"
#![forbid(unsafe_code)]

#[typekin::sequential(domain = 1..=1000)]
pub struct Score(i32);
"#,
};

/// A bitflag value type on enum storage (U5).
pub(crate) const FORBIDDEN_BITFLAG_UNSAFE: Rejection = Rejection {
    name: "forbidden_unsafe_code_rejects_bitflag_unsafe",
    expected: "of an `unsafe`",
    source: r#"
#![forbid(unsafe_code)]

#[typekin::bitflag(repr = u8, integral = [domain = 0..=7, storage = enum])]
pub enum Flag {
    A,
    B,
    C,
}
"#,
};

/// A text type vouching for its published domain by minting its voucher.
pub(crate) const FORBIDDEN_TEXT_UNSAFE: Rejection = Rejection {
    name: "forbidden_unsafe_code_rejects_text_vouching",
    expected: "usage of an `unsafe` block",
    source: r#"
#![forbid(unsafe_code)]

#[typekin::text(len = 1..=8)]
pub struct Name(String);
"#,
};

/// A packed record vouching for its published domain by minting its voucher.
pub(crate) const FORBIDDEN_PACKED_UNSAFE: Rejection = Rejection {
    name: "forbidden_unsafe_code_rejects_packed_vouching",
    expected: "usage of an `unsafe` block",
    source: r#"
#![forbid(unsafe_code)]

#[typekin::packed(repr = u16)]
pub struct Header {
    #[bits(0..8)]
    pub data: u8,
}
"#,
};

// -------------------------------------------------------------------------
// Bitflags

/// A `const _` evaluates each variant's constant on the value type.
pub(crate) const BITFLAG_VARIANT_OUTSIDE_DOMAIN: Rejection = Rejection {
    name: "bitflag_rejects_a_variant_outside_the_nested_domain",
    expected: "FlagValue: value not in 0..=3",
    source: r#"
#[typekin::bitflag(repr = u8, integral = [domain = 0..=3])]
pub enum Flag {
    A = 1,
    B = 2,
    C = 4,
}
"#,
};

/// Named values must validate even when the public constructors run at runtime.
pub(crate) const BITFLAG_NON_CONST_CALLBACK: Rejection = Rejection {
    name: "bitflag_needs_a_const_callback_even_under_none",
    expected: "even_at_runtime` in constant",
    source: r#"
fn even_at_runtime(bits: u8) -> bool {
    return bits % 2 == 0;
}

#[typekin::bitflag(repr = u8, konst = none, integral = [domain = self::even_at_runtime(_)])]
pub enum Flag {
    Read = 2,
    Write = 4,
}
"#,
};

/// The value type takes the enum's visibility.
pub(crate) const BITFLAG_PRIVATE_VALUE: Rejection = Rejection {
    name: "bitflag_value_type_of_a_private_enum_is_private",
    expected: "struct import `FlagValue` is private",
    source: r#"
mod flags {
    #[typekin::bitflag(repr = u8)]
    enum Flag {
        A = 1,
    }
}

pub fn raw() -> u8 {
    return flags::FlagValue::A.raw();
}
"#,
};

// -------------------------------------------------------------------------
// Friends

/// The generated token limits `of` to the target's own grants.
pub(crate) const FRIEND_DIRECTION: Rejection = Rejection {
    name: "friend_construction_cannot_change_direction",
    expected: "the trait bound `Mark<Outbound>: Grant<(__mark::_::Token, Mark<Inbound>)>` is not satisfied",
    source: r#"
#[typekin::integral(
    overlay = [circular, point],
    tree = Lane {
        Inbound,
        Outbound,
    },
    produce = Self::into_gap(_) -> Gap<L>,
    friend = Self::gap_raw(Gap<L>) -> Math,
)]
struct Mark<L: Lane>(u32);

#[typekin::delta]
struct Gap<L: Lane>(i32);

impl<L: Lane> Mark<L> {
    fn into_gap(raw: u32) -> Gap<L> {
        return Gap::make(raw as i32);
    }

    const fn gap_raw(gap: Gap<L>) -> u32 {
        return gap.raw() as u32;
    }
}

fn forbidden() {
    let inbound = Mark::<Inbound>::make(1);
    let _ = Mark::<Outbound>::of(inbound);
}
"#,
};

/// `u64 -> f64` can round, so the integral newtype has no `Into<f64>`.
pub(crate) const LOSSY_INTEGRAL_FRIEND: Rejection = Rejection {
    name: "float_rejects_a_lossy_integral_newtype_friend",
    expected: "the trait `From<float_rejects_a_lossy_integral_newtype_friend::__count::Count>` is not implemented for `f64`",
    source: r#"
#[typekin::integral]
pub struct Count(u64);

#[typekin::float(friend = _(Count) -> Make)]
pub struct Meters(f64);
"#,
};

/// Floats never convert to integers implicitly.
pub(crate) const FLOAT_FRIEND_OF_INTEGRAL: Rejection = Rejection {
    name: "integral_rejects_a_float_newtype_friend",
    expected: "the trait `From<integral_rejects_a_float_newtype_friend::__meters::Meters>` is not implemented for `u64`",
    source: r#"
#[typekin::float]
pub struct Meters(f64);

#[typekin::integral(friend = _(Meters) -> Make)]
pub struct Count(u64);
"#,
};

/// A standalone `friends` relation converts into `value` with `Into`: a
/// pair without it is reported at `value`.
pub(crate) const FRIENDS_VALUE_WITHOUT_INTO: Rejection = Rejection {
    name: "friends_reports_a_value_without_into_at_the_key",
    expected: "the trait bound `u16: From<u32>` is not satisfied",
    source: r#"
#[typekin::friends(
    relation = u32,
    value = u16,
    scope = gauge_protocol,
)]
pub struct Gauge(u16);

impl Gauge {
    pub fn of_parts(reading: u16) -> Self {
        return Self(reading);
    }
}
"#,
};

/// Comparisons take a `Rel` friend by value from a reference: the impl for
/// each friend bounds it on `Copy`, which a friend without `Copy` fails
/// (ADR 0020).
pub(crate) const NON_COPY_REL_FRIEND: Rejection = Rejection {
    name: "integral_rejects_a_non_copy_rel_friend",
    expected: "the trait bound `integral_rejects_a_non_copy_rel_friend::Source: Copy` is not satisfied",
    source: r#"
pub struct Source(pub u16);

pub const fn source_raw(source: Source) -> u16 {
    return source.0;
}

#[typekin::integral(friend = source_raw(Source) -> Rel)]
pub struct Score(u16);
"#,
};

/// A `Rel` friend's `Copy` is asserted at its declaration, so a friend
/// without it fails even where no `==` uses it: on a generic typekin type, the
/// comparison impls' `Copy` bound alone would wait for a use.
pub(crate) const NON_COPY_GENERIC_REL_FRIEND: Rejection = Rejection {
    name: "integral_rejects_a_generic_non_copy_rel_friend",
    expected: "Source<T>: Copy` is not satisfied",
    source: r#"
pub struct Source<T>(pub u16, pub ::core::marker::PhantomData<T>);

pub const fn source_raw<T>(source: Source<T>) -> u16 {
    return source.0;
}

#[typekin::integral(friend = source_raw(Source<T>) -> Rel)]
pub struct Score<T>(u16);
"#,
};

// -------------------------------------------------------------------------
// Generic markers

pub(crate) const LIFETIME_ESCAPE: Rejection = Rejection {
    name: "lifetime_markers_cannot_escape_their_borrow",
    expected: "cannot return value referencing local variable `owner`",
    source: r#"
#[typekin::integral]
struct Borrowed<'a>(u32);

fn tied_to<'a>(_: &'a str) -> Borrowed<'a> {
    return Borrowed::make(1);
}

fn forbidden() -> Borrowed<'static> {
    let owner = String::from("local");
    return tied_to(&owner);
}
"#,
};

/// Negative control for the generated `SeqPoint<D>` caller impls: a bare
/// `D` in the gate would let another crate implement `Rhs<TheirMarker>`
/// for `Other<TheirMarker>`, overlapping the caller's subtraction (E0119).
pub(crate) const BARE_MARKER_OPERAND: Rejection = Rejection {
    name: "bare_marker_gate_conflicts_with_caller_subtraction",
    expected: "conflicting implementations of trait",
    source: r#"
use core::{marker::PhantomData, ops::Sub};
pub trait Direction {}
pub struct SeqPoint<D: Direction>(u32, PhantomData<D>);
pub struct Other<D: Direction>(u32, PhantomData<D>);
trait Rhs<D> { fn raw(self) -> u32; }
impl<D: Direction> Rhs<D> for u32 {
    fn raw(self) -> u32 { self }
}
impl<D: Direction, R: Rhs<D>> Sub<R> for SeqPoint<D> {
    type Output = Self;
    fn sub(self, rhs: R) -> Self { Self(self.0 - rhs.raw(), PhantomData) }
}
impl<D: Direction> Sub<Other<D>> for SeqPoint<D> {
    type Output = i64;
    fn sub(self, rhs: Other<D>) -> i64 { i64::from(self.0) - i64::from(rhs.0) }
}
"#,
};

pub(crate) static COHERENCE: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &Fixture {
            name: "bare_marker_coherence",
            toolchain: Toolchain::Nightly,
            target: None,
            header: "",
            features: &["facet"],
            dependencies: "",
        },
        &rejections(&[&BARE_MARKER_OPERAND]),
    );
});

// -------------------------------------------------------------------------
// Literal macros

pub(crate) const LITERAL_SAME_NAMED_TYPE: Rejection = Rejection {
    name: "literal_rejects_a_same_named_type_at_the_call_site",
    expected: "assertion failed",
    source: r#"
pub mod net {
    #[typekin::integral(domain = 1..)]
    pub struct Port(u16);
}

#[typekin::integral(domain = 1.., without = lit_macro)]
pub struct Port(u16);

pub fn wrong() -> Port {
    return net::port!(443);
}
"#,
};

pub(crate) const LITERAL_PATH_OF_ANOTHER_TYPE: Rejection = Rejection {
    name: "lit_path_must_name_the_annotated_type",
    expected: "mismatched types",
    source: r#"
pub mod net {
    #[typekin::integral(
        domain = 1..,
        lit_path = crate::lit_path_must_name_the_annotated_type::Port,
    )]
    pub struct Port(u16);
}

pub struct Port(u16);
"#,
};

pub(crate) const LITERAL_EXPORT_OF_ONE_MACRO: Rejection = Rejection {
    name: "literal_export_of_one_macro_needs_lit_path",
    expected: "already exports its literal macro",
    source: r#"
macro_rules! port_module {
    ($module:ident) => {
        pub mod $module {
            #[typekin::integral(domain = 1..)]
            pub struct Port(u16);
        }
    };
}

port_module!(first);
port_module!(second);
"#,
};

pub(crate) const LITERAL_OUTER_GENERICS: Rejection = Rejection {
    name: "literal_item_form_rejects_outer_generic_parameters",
    expected: "can't use generic parameters from outer item",
    source: r#"
#[typekin::integral(domain = 1..)]
pub struct Tagged<D>(u32);

pub fn unused<D>() -> Tagged<D> {
    return tagged!([D]: 5);
}
"#,
};

pub(crate) const LITERAL_OUTSIDE_DOMAIN: Rejection = Rejection {
    name: "literal_rejects_a_value_outside_the_domain",
    expected: "Port: literal not in 1..=1023: 0",
    source: r#"
#[typekin::integral(domain = 1..=1023)]
pub struct Port(u16);

pub fn unused() -> Port {
    return port!(0);
}
"#,
};

pub(crate) const LITERAL_FLOAT_OUTSIDE_DOMAIN: Rejection = Rejection {
    name: "literal_rejects_a_float_outside_the_domain",
    expected: "Unit: literal not in 0.0..=1.0: 1.5",
    source: r#"
#[typekin::float(domain = 0.0..=1.0)]
pub struct Unit(f64);

pub fn unused() -> Unit {
    return unit!(1.5);
}
"#,
};

pub(crate) const LITERAL_FAILING_CALLBACK: Rejection = Rejection {
    name: "literal_rejects_a_value_failing_a_valid_callback",
    expected: "Even: literal rejected by is_even: 3",
    source: r#"
const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

#[typekin::integral(domain = self::is_even(_))]
pub struct Even(u8);

pub const THREE: Even = even!(3);
"#,
};

/// The whole message: typekin's static part, then the tokens as written,
/// with no quote or backtick around them.
pub(crate) const LITERAL_TOKENS_UNQUOTED: Rejection = Rejection {
    name: "literal_error_appends_the_tokens_unquoted",
    expected: "panicked: Hex: literal not in 1..=255: 0x0",
    source: r#"
#[typekin::integral(domain = 1..=255)]
pub struct Hex(u8);

pub const ZERO: Hex = hex!(0x0);
"#,
};

pub(crate) const LITERAL_NOUN: Rejection = Rejection {
    name: "literal_error_uses_the_noun",
    expected: "panicked: retry limit: literal not in 1..=10: 50",
    source: r#"
#[typekin::integral(domain = 1..=10, noun = "retry limit")]
pub struct RetryLimit(u8);

pub const FIFTY: RetryLimit = retry_limit!(50);
"#,
};

/// `cargo check` evaluates the `const _` item of the plain form.
pub(crate) const TEXT_LITERAL_CONSTRAINT: Rejection = Rejection {
    name: "text_literal_rejects_a_text_failing_a_constraint",
    expected: r#"panicked: ChipName: literal rejected by len, chars: "SMC""#,
    source: r#"
#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub struct ChipName(String);

pub fn unused() -> ChipName {
    return chip_name!("SMC");
}
"#,
};

pub(crate) const TEXT_LITERAL_DOMAIN: Rejection = Rejection {
    name: "text_literal_rejects_a_text_outside_the_domain",
    expected: r#"panicked: Proto: literal not in {"tcp", "udp"}: "icmp""#,
    source: r#"
#[typekin::text(domain = {"tcp", "udp"})]
pub struct Proto(String);

pub fn unused() -> Proto {
    return proto!("icmp");
}
"#,
};

pub(crate) const TEXT_LITERAL_CALLBACK: Rejection = Rejection {
    name: "text_literal_rejects_a_text_failing_a_valid_callback",
    expected: r#"panicked: EvenText: literal rejected by even_len: "abc""#,
    source: r#"
const fn even_len(value: &str) -> bool {
    return value.len() % 2 == 0;
}

#[typekin::text(domain = self::even_len(_), with = lit_macro)]
pub struct EvenText(String);

pub fn unused() -> EvenText {
    return even_text!("abc");
}
"#,
};

/// Typekin cannot see whether a callback is `const`: rustc reports it.
pub(crate) const TEXT_LITERAL_NON_CONST_CALLBACK: Rejection = Rejection {
    name: "text_literal_needs_a_const_callback",
    expected: "is_short_at_runtime` in constant functions",
    source: r#"
fn is_short_at_runtime(value: &str) -> bool {
    return value.len() < 4;
}

#[typekin::text(domain = self::is_short_at_runtime(_), with = lit_macro)]
pub struct Short(String);
"#,
};

// -------------------------------------------------------------------------
// Constness

pub(crate) const INTEGRAL_NON_CONST_CALLBACK: Rejection = Rejection {
    name: "pinned_validation_rejects_a_runtime_callback",
    expected: "even_at_runtime` in constant functions",
    source: r#"
fn even_at_runtime(value: u32) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(konst = stable_1_97, domain = self::even_at_runtime(_))]
pub struct Even(u32);
"#,
};

pub(crate) const STATIC_TEXT_NON_CONST_CALLBACK: Rejection = Rejection {
    name: "default_static_text_rejects_a_runtime_callback",
    expected: "short_at_runtime` in constant functions",
    source: r#"
fn short_at_runtime(value: &str) -> bool {
    return value.len() < 10;
}

#[typekin::text(domain = self::short_at_runtime(_))]
pub struct Short(&'static str);
"#,
};

pub(crate) const NONE_VALIDATION_NOT_CONST: Rejection = Rejection {
    name: "none_disables_constant_validation",
    expected: "try_make` in constants",
    source: r#"
#[typekin::integral(konst = none, domain = 1..)]
pub struct Positive(u32);

pub const ONE: Result<Positive, u32> = Positive::try_make(1);
"#,
};

pub(crate) const NONE_BIT_COUNT_NOT_CONST: Rejection = Rejection {
    name: "none_disables_constant_bit_counts_with_a_runtime_callback",
    expected: "bit_width` in constant functions",
    source: r#"
fn even_at_runtime(value: u32) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(konst = none, domain = self::even_at_runtime(_), without = external)]
pub struct Even(u32);

pub const fn width(value: Even) -> u32 {
    return value.bit_width();
}
"#,
};

pub(crate) const FUNNEL_SHIFT_NOT_CONST: Rejection = Rejection {
    name: "with_nightly_alone_does_not_make_funnel_shifts_const",
    expected: "funnel_shl` in constants",
    source: r#"
#[typekin::integral(with = nightly, without = external)]
pub struct Word(u32);

pub const SHIFT: Word = Word::make(1).funnel_shl(Word::make(2), 4);
"#,
};

pub(crate) const SQRT_DOMAIN_NOT_CONST: Rejection = Rejection {
    name: "float_domain_sqrt_is_not_const",
    expected: "cannot call non-const method `std::f64::<impl f64>::sqrt` in constant functions",
    source: r#"
#[typekin::float(
    konst = stable_1_97,
    math = std,
    domain = sqrt in ..=2.0,
)]
pub struct Root(f64);
"#,
};

// -------------------------------------------------------------------------
// Within

pub(crate) const WITHIN_OUTSIDE_DOMAIN: Rejection = Rejection {
    name: "within_refutes_a_value_outside_the_domain",
    expected: "Byte not within Positive: value not in 1..: 0",
    source: r#"
#[typekin::integral(domain = ..=255)]
pub struct Byte(u16);

#[typekin::integral(domain = 1.., friend = _(Byte) -> Within)]
pub struct Positive(u16);
"#,
};

/// A source publishes its API domain (`domain`), not its accepted one
/// (`refine`): a target between the two is refuted.
pub(crate) const WITHIN_REFINED_SOURCE: Rejection = Rejection {
    name: "within_refutes_a_target_narrower_than_the_api_domain",
    expected: "Load not within Normal: value not in ..=800: 801",
    source: r#"
#[typekin::integral(domain = ..=1000, refine = ..=600)]
pub struct Load(u16);

#[typekin::integral(domain = ..=800, friend = _(Load) -> Within)]
pub struct Normal(u16);
"#,
};

pub(crate) const WITHIN_OUTSIDE_RAW_RANGE: Rejection = Rejection {
    name: "within_refutes_a_value_outside_the_raw_range",
    expected: "Word not within Small: value outside u8: 256",
    source: r#"
#[typekin::integral]
pub struct Word(u16);

#[typekin::integral(friend = _(Word) -> Within)]
pub struct Small(u8);
"#,
};

/// The source's table captures its callback; the target's own validation
/// runs at every value it admits.
pub(crate) const WITHIN_FAILING_CALLBACK: Rejection = Rejection {
    name: "within_table_refutes_a_failing_callback",
    expected: "Odd not within NotSeven: value rejected by not_seven: 7",
    source: r#"
const fn is_odd(raw: i8) -> bool {
    return raw % 2 != 0;
}

#[typekin::integral(domain = -50..=50 & self::is_odd(_))]
pub struct Odd(i8);

const fn not_seven(raw: i16) -> bool {
    return raw != 7;
}

#[typekin::integral(
    konst = stable_1_97,
    domain = self::not_seven(_),
    friend = _(Odd) -> Within,
)]
pub struct NotSeven(i16);
"#,
};

pub(crate) const WITHIN_OPAQUE_SOURCE: Rejection = Rejection {
    name: "within_reports_an_opaque_source",
    expected: "cannot prove Wide within Narrow: the domain of Wide uses count_ones, which is opaque to subdomain proofs",
    source: r#"
#[typekin::integral(domain = count_ones in {3})]
pub struct Wide(u64);

#[typekin::integral(friend = _(Wide) -> Within)]
pub struct Narrow(u64);
"#,
};

pub(crate) const WITHIN_OVER_BUDGET: Rejection = Rejection {
    name: "within_reports_a_check_over_budget",
    expected: "cannot prove Big within Spread: steps above the subdomain proof budget of 65536: 101909",
    source: r#"
#[typekin::integral(domain = mul(997))]
pub struct Big(u64);

#[typekin::integral(
    domain = rem_euclid(1009) in ..100,
    friend = _(Big) -> Within,
)]
pub struct Spread(u64);
"#,
};

/// A `via` friend is proven through its `via` type: a `via` type wider
/// than the target fails with the proof's counterexample.
pub(crate) const WITHIN_VIA_OUTSIDE_DOMAIN: Rejection = Rejection {
    name: "within_via_refutes_a_value_outside_the_domain",
    expected: "Reading via Byte not within Positive: value not in 1..: 0",
    source: r#"
pub struct Reading(pub u8);

#[typekin::integral(domain = ..=255)]
pub struct Byte(u16);

impl From<Reading> for Byte {
    fn from(it: Reading) -> Byte {
        return Byte::try_make(u16::from(it.0)).unwrap();
    }
}

#[typekin::integral(domain = 1.., friend = _(Reading) via Byte -> Within)]
pub struct Positive(u16);
"#,
};

/// A `raw()` method alone supplies no evidence of the source's domain.
pub(crate) const TYPEKIN_FRIEND_UNPUBLISHED: Rejection = Rejection {
    name: "typekin_friend_needs_the_source_constants",
    expected: "IntKin",
    source: r#"
pub struct Plain(u8);

impl Plain {
    pub fn raw(self) -> u8 {
        return self.0;
    }
}

#[typekin::integral(domain = ..=255, friend = typekin _(Plain) -> Make)]
pub struct Byte(u16);
"#,
};

/// A `typekin` friend that compares must convert exactly: a source value
/// outside the target's raw type fails its implied-check constant.
pub(crate) const TYPEKIN_FRIEND_LOSSY: Rejection = Rejection {
    name: "typekin_friend_rel_rejects_a_wider_source",
    expected: "Wide -> Narrow is lossy: value outside u8: 256",
    source: r#"
#[typekin::integral(domain = ..=300)]
pub struct Wide(u16);

#[typekin::integral(
    domain = ..=100,
    friend = typekin _(Wide) -> [Make, Rel],
)]
pub struct Narrow(u8);
"#,
};

/// A `&'static str` text cannot borrow an owned source for `'static`; its
/// owner check fails the `typekin` friend (ADR 0031).
pub(crate) const TYPEKIN_TEXT_FRIEND_OWNED_SOURCE: Rejection = Rejection {
    name: "typekin_text_friend_rejects_an_owned_source_of_a_static_target",
    expected: "Label: cannot borrow a `String` source for `'static`: Draft",
    source: r#"
#[typekin::text(domain = {"a", "b"})]
pub struct Draft(String);

#[typekin::text(domain = {"a", "b", "c"}, friend = typekin _(Draft) -> Make)]
pub struct Label(&'static str);
"#,
};

pub(crate) const WITHIN_OTHER_CRATE: Rejection = Rejection {
    name: "within_refutes_a_source_from_another_crate",
    expected: "literal_provider::net::Port not within Small: value not in ..=1000: 1001",
    source: r#"
#[typekin::integral(
    domain = ..=1000,
    friend = _(::literal_provider::net::Port) -> Within,
)]
pub struct Small(u16);
"#,
};

/// A bare path into a dependency crate is read as the caller's item inside
/// the hidden module (ADR 0013): it is written `::literal_provider::…` or
/// imported.
pub(crate) const BARE_DEPENDENCY_PATH: Rejection = Rejection {
    name: "bare_dependency_path_is_read_as_a_caller_item",
    expected: "cannot find `literal_provider` in `super`",
    source: r#"
#[typekin::integral(friend = _(literal_provider::net::Port) -> Within)]
pub struct Wide(u32);
"#,
};

/// A `usize` source that fits `u32` only on 32-bit targets
/// (`test_pointer_width_compile` accepts it there).
pub(crate) const WITHIN_POINTER_WIDTH: Rejection = Rejection {
    name: "within_refutes_a_usize_source_on_64_bit_targets",
    expected: "Index not within Small: value outside u32: 4294967296",
    source: r#"
#[typekin::integral]
pub struct Index(usize);

#[typekin::integral(friend = _(Index) -> Within)]
pub struct Small(u32);
"#,
};

/// Under `checked`, `of` takes only the `Within` friends, whose
/// values cannot be invalid; the others go through `try_of`.
pub(crate) const WITHIN_OF_UNDER_CHECKED: Rejection = Rejection {
    name: "checked_of_takes_only_within_friends",
    expected: "the trait bound `Raw: Within<Whole, Token>` is not satisfied",
    source: r#"
#[derive(Clone, Copy)]
pub struct Raw(pub u8);

pub fn raw_of(it: Raw) -> u8 {
    return it.0;
}

#[typekin::integral(domain = ..=50)]
pub struct Half(u8);

#[typekin::integral(
    overlay = checked,
    domain = ..=100,
    friend = [_(Half) -> Within, raw_of(Raw) -> Make],
)]
pub struct Whole(u8);

pub fn whole(raw: Raw) -> Whole {
    return Whole::of(raw);
}
"#,
};

/// A generic target proves a friend that mentions its parameters where it
/// is instantiated; `cargo check` accepts the same code
/// (`test_compile_pass`), which is why this case is built. `no_mangle`
/// makes `half` a codegen root of the private case module.
pub(crate) const WITHIN_GENERIC_SOURCE: &str = r#"
#[typekin::integral(domain = ..=100)]
pub struct Tagged<D>(u16);

#[typekin::integral(domain = ..=50, friend = _(Tagged<D>) -> Within)]
pub struct Half<D>(u16);

pub struct In;

#[unsafe(no_mangle)]
pub fn half(tagged: Tagged<In>) -> Half<In> {
    return Half::of(tagged);
}
"#;

pub(crate) const WITHIN_GENERIC_TARGET: Rejection = Rejection {
    name: "within_refutes_a_generic_target_where_instantiated",
    expected: "Tagged<D> not within Half: value not in ..=50: 51",
    source: WITHIN_GENERIC_SOURCE,
};

/// A generic target proves a friend that does not mention its parameters
/// in a free constant, which `cargo check` evaluates though nothing
/// instantiates the target.
pub(crate) const WITHIN_GENERIC_TARGET_CHECKED: Rejection = Rejection {
    name: "within_refutes_a_generic_target_at_check",
    expected: "Byte not within Half: value not in ..=50: 51",
    source: r#"
#[typekin::integral(domain = ..=100)]
pub struct Byte(u16);

#[typekin::integral(domain = ..=50, friend = _(Byte) -> Within)]
pub struct Half<D>(u16);
"#,
};

/// Under `checked`, `of` from a `Within` friend may not panic, so a source
/// that does not vouch for its domain (`unsafe_code = deny`) cannot be
/// validated there: its proof constant rejects it.
pub(crate) const WITHIN_UNVOUCHED_UNDER_CHECKED: Rejection = Rejection {
    name: "checked_within_rejects_an_unvouched_source",
    expected: "Level not within Whole: published domain not vouched for",
    source: r#"
#[typekin::integral(domain = 1..=50, unsafe_code = deny)]
pub struct Level(u8);

#[typekin::integral(
    overlay = checked,
    domain = ..=100,
    friend = _(Level) -> Within,
)]
pub struct Whole(u8);
"#,
};

pub(crate) const WITHIN_SOURCE_WITHOUT_DOMAIN: Rejection = Rejection {
    name: "within_rejects_a_source_without_a_domain",
    expected: "IntKin",
    source: r#"
pub struct LookAlike(pub u8);

impl LookAlike {
    pub const fn raw(self) -> u8 {
        return self.0;
    }
}

#[typekin::integral(domain = ..=100, friend = _(LookAlike) -> Within)]
pub struct Capped(u8);
"#,
};

pub(crate) const FOREIGN_DOMAIN: Rejection = Rejection {
    name: "a_domain_is_bound_to_its_owner",
    expected: "mismatched types",
    source: r#"
#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

pub struct LookAlike(pub u8);

impl typekin::proof::IntKin for LookAlike {
    const DOMAIN: typekin::proof::IntDomain<Self> =
        <Percent as typekin::proof::IntKin>::DOMAIN;
}
"#,
};

pub(crate) const FORBIDDEN_VOUCH: Rejection = Rejection {
    name: "safe_code_cannot_mint_trust",
    expected: "usage of an `unsafe` block",
    source: r#"
#![forbid(unsafe_code)]
use typekin::proof::{IntDomain, IntKin};

pub struct Byte(u8);
impl IntKin for Byte {
    const DOMAIN: IntDomain<Self> = unsafe { IntDomain::new(false, 8).vouched() };
}
"#,
};

pub(crate) const FLOAT_AS_INTEGER: Rejection = Rejection {
    name: "integer_targets_require_an_integer_source",
    expected: "IntKin",
    source: r#"
#[typekin::float]
pub struct Fraction(f32);

#[typekin::integral(friend = _(Fraction) -> Within)]
pub struct Count(u32);
"#,
};

pub(crate) const FLOAT_NARROWING: Rejection = Rejection {
    name: "within_rejects_a_narrower_float_kind",
    expected: "an `f64` to `f32` conversion rounds",
    source: r#"
#[typekin::float(domain = 0.0..=1.0)]
pub struct Wide(f64);

#[typekin::float(friend = _(Wide) -> Within)]
pub struct Narrow(f32);
"#,
};

pub(crate) const INTEGER_INEXACT: Rejection = Rejection {
    name: "float_within_reports_the_first_inexact_integer",
    expected: "value not exactly representable: 16777217",
    source: r#"
#[typekin::integral(domain = ..=16777218)]
pub struct Count(u32);

#[typekin::float(friend = _(Count) -> Within)]
pub struct Amount(f32);
"#,
};

pub(crate) const FLOAT_OUTSIDE: Rejection = Rejection {
    name: "float_within_identifies_an_excluded_zero",
    expected: "value outside the target domain: -0.0",
    source: r#"
#[typekin::float(domain = 0.0..=1.0)]
pub struct Both(f32);

#[typekin::float(domain = is_sign_positive & 0.0.., friend = _(Both) -> Within)]
pub struct Positive(f64);
"#,
};

pub(crate) const IMPLIED_INEXACT: Rejection = Rejection {
    name: "implied_checks_do_not_allow_rounding",
    expected: "value not exactly representable: 9007199254740993",
    source: r#"
#[typekin::integral(domain = ..=9007199254740994)]
pub struct Stamp(u64);

#[typekin::float(domain = 1.0.., friend = typekin _(Stamp) -> Make)]
pub struct Time(f64);
"#,
};

// -------------------------------------------------------------------------
// refine

/// `..=200` admits 101 to 200 outside `domain`; `is_even` must reject each
/// and accepts 102.
pub(crate) const REFINE_CALLBACK_OUTSIDE_DOMAIN: Rejection = Rejection {
    name: "refine_refutes_a_callback_accepting_a_value_outside_the_domain",
    expected: "Wide: refine not within domain: value not in ..=100 accepted by is_even: 102",
    source: r#"
const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

#[typekin::integral(
    domain = ..=100,
    refine = ..=200 & self::is_even(_),
)]
pub struct Wide(u8);
"#,
};

/// The proof calls the callback in a constant, whatever `konst` says.
pub(crate) const REFINE_NON_CONST_CALLBACK: Rejection = Rejection {
    name: "refine_needs_a_const_callback_for_values_outside_the_domain",
    expected: "is_odd_at_runtime` in constants",
    source: r#"
fn is_odd_at_runtime(raw: u8) -> bool {
    return raw % 2 == 1;
}

#[typekin::integral(
    konst = none,
    domain = 2..=100,
    refine = ..=50 & self::is_odd_at_runtime(_),
)]
pub struct Odd(u8);
"#,
};

/// A generic type proves where a constructor is instantiated, which only a
/// build reaches; `cargo check` accepts the same code
/// (`test_compile_pass`). `no_mangle` makes `wide` a codegen root of the
/// private case module.
pub(crate) const REFINE_GENERIC_SOURCE: &str = r#"
const fn is_negative(raw: i8) -> bool {
    return raw < 0;
}

#[typekin::integral(
    domain = -50..=50,
    refine = -100..=0 & self::is_negative(_),
)]
pub struct Tagged<D>(i8);

pub struct In;

#[unsafe(no_mangle)]
pub fn wide(raw: i8) -> Option<Tagged<In>> {
    return Tagged::try_make(raw).ok();
}
"#;

pub(crate) const REFINE_GENERIC: Rejection = Rejection {
    name: "refine_refutes_a_generic_type_where_instantiated",
    expected: "Tagged: refine not within domain: value not in -50..=50 accepted by is_negative: -100",
    source: REFINE_GENERIC_SOURCE,
};

// prove by enumeration

/// `prove` over a callback: rustc checks every valid pair and reports the
/// first whose result the callback rejects.
pub(crate) const PROVE_ENUMERATION_REFUTED: Rejection = Rejection {
    name: "prove_enumeration_refutes_an_operation",
    expected: "Small + Small not closed: result rejected by is_small: 1 + 100 = 101",
    source: r#"
const fn is_small(raw: u8) -> bool {
    return raw <= 100;
}

#[typekin::integral(domain = self::is_small(_), prove = add)]
pub struct Small(u8);
"#,
};

/// A signed forward: `-127` is the first valid left operand.
pub(crate) const PROVE_ENUMERATION_FORWARD: Rejection = Rejection {
    name: "prove_enumeration_refutes_a_signed_forward",
    expected: "Odd::midpoint not closed: result rejected by is_odd: midpoint(-127, -125) = -126",
    source: r#"
const fn is_odd(raw: i8) -> bool {
    return raw % 2 != 0;
}

#[typekin::integral(domain = self::is_odd(_), prove = midpoint)]
pub struct Odd(i8);
"#,
};

/// A generic type proves where a constructor is instantiated.
pub(crate) const PROVE_ENUMERATION_GENERIC: Rejection = Rejection {
    name: "prove_enumeration_refutes_a_generic_type_where_instantiated",
    expected: "Tagged | u8 not closed: result rejected by is_small: 0 | 101 = 101",
    source: r#"
const fn is_small(raw: u8) -> bool {
    return raw <= 100;
}

#[typekin::integral(domain = self::is_small(_), prove = bitor(u8))]
pub struct Tagged<D>(u8);

pub struct In;

#[unsafe(no_mangle)]
pub fn tagged(raw: u8) -> Option<Tagged<In>> {
    return Tagged::try_make(raw).ok();
}
"#,
};

// Rescale

/// A typekin source's hull comes from its published form, which must be
/// one interval.
pub(crate) const RESCALE_HOLEY_SOURCE: Rejection = Rejection {
    name: "rescale_rejects_a_source_with_holes",
    expected: "cannot rescale Sparse onto Percent: the domain of Sparse is not one interval",
    source: r#"
#[typekin::integral(domain = ..=10 | 20..=30)]
pub struct Sparse(u8);

#[typekin::integral(domain = ..=100, friend = _(Sparse) -> Rescale)]
pub struct Percent(u8);
"#,
};

pub(crate) const RESCALE_POINT_SOURCE: Rejection = Rejection {
    name: "rescale_rejects_a_source_of_one_value",
    expected: "cannot rescale Lone onto Percent: the domain of Lone holds a single value",
    source: r#"
#[typekin::integral(domain = {7})]
pub struct Lone(u8);

#[typekin::integral(domain = ..=100, friend = _(Lone) -> Rescale)]
pub struct Percent(u8);
"#,
};

/// `Rescale` grants no `Make`: `of` would cast the source, not scale it.
pub(crate) const RESCALE_GRANTS_NO_MAKE: Rejection = Rejection {
    name: "rescale_friend_takes_no_of",
    expected: "the trait bound `Percent: Grant<(Token, u64)>` is not satisfied",
    source: r#"
#[typekin::integral(domain = ..=100, friend = _(u64) -> Rescale)]
pub struct Percent(u8);

pub fn percent(raw: u64) -> Percent {
    return Percent::of(raw);
}
"#,
};

/// A generic target reads the hull of a typekin source that mentions its
/// parameters where it is instantiated. `no_mangle` makes `carried` a
/// codegen root of the private case module.
pub(crate) const RESCALE_GENERIC_TARGET: Rejection = Rejection {
    name: "rescale_rejects_a_generic_target_where_instantiated",
    expected: "cannot rescale Sparse<D> onto Carried: the domain of Sparse<D> is not one interval",
    source: r#"
#[typekin::integral(domain = ..=10 | 20..=30)]
pub struct Sparse<D>(u8);

#[typekin::integral(domain = ..=100, friend = _(Sparse<D>) -> Rescale)]
pub struct Carried<D>(u8);

#[unsafe(no_mangle)]
pub fn carried(sparse: Sparse<u8>) -> Carried<u8> {
    return Carried::rescale(sparse);
}
"#,
};

/// A generic target reads the hull of a typekin source that does not
/// mention its parameters in a free constant, which `cargo check`
/// evaluates though nothing instantiates the target.
pub(crate) const RESCALE_GENERIC_TARGET_CHECKED: Rejection = Rejection {
    name: "rescale_rejects_a_generic_target_at_check",
    expected: "cannot rescale Sparse onto Carried: the domain of Sparse is not one interval",
    source: r#"
#[typekin::integral(domain = ..=10 | 20..=30)]
pub struct Sparse(u8);

#[typekin::integral(domain = ..=100, friend = _(Sparse) -> Rescale)]
pub struct Carried<D>(u8);
"#,
};

// -------------------------------------------------------------------------
// A `facet` target runs the same `Within` check and `Rescale` hull as an
// inline target, with the same messages.

pub(crate) const FACET_WITHIN_OUTSIDE_DOMAIN: Rejection = Rejection {
    name: "facet_within_refutes_a_value_outside_the_domain",
    expected: "Byte not within Positive: value not in 1..: 0",
    source: r#"
#[typekin::integral(domain = ..=255)]
pub struct Byte(u16);

#[typekin::integral(domain = 1.., with = external, friend = _(Byte) -> Within)]
pub struct Positive(u16);
"#,
};

pub(crate) const FACET_WITHIN_OPAQUE_SOURCE: Rejection = Rejection {
    name: "facet_within_reports_an_opaque_source",
    expected: "cannot prove Wide within Narrow: the domain of Wide uses count_ones, which is opaque to subdomain proofs",
    source: r#"
#[typekin::integral(
    domain = count_ones in {3},
    with = external,
)]
pub struct Wide(u64);

#[typekin::integral(with = external, friend = _(Wide) -> Within)]
pub struct Narrow(u64);
"#,
};

pub(crate) const FACET_WITHIN_OVER_BUDGET: Rejection = Rejection {
    name: "facet_within_reports_a_check_over_budget",
    expected: "cannot prove Big within Spread: steps above the subdomain proof budget of 65536: 101909",
    source: r#"
#[typekin::integral(domain = mul(997))]
pub struct Big(u64);

#[typekin::integral(
    domain = rem_euclid(1009) in ..100,
    with = external,
    friend = _(Big) -> Within,
)]
pub struct Spread(u64);
"#,
};

pub(crate) const FACET_RESCALE_HOLEY_SOURCE: Rejection = Rejection {
    name: "facet_rescale_rejects_a_source_with_holes",
    expected: "cannot rescale Sparse onto Percent: the domain of Sparse is not one interval",
    source: r#"
#[typekin::integral(domain = ..=10 | 20..=30, with = external)]
pub struct Sparse(u8);

#[typekin::integral(domain = ..=100, with = external, friend = _(Sparse) -> Rescale)]
pub struct Percent(u8);
"#,
};

pub(crate) const FACET_WITHIN_GENERIC_SOURCE: &str = r#"
#[typekin::integral(domain = ..=100)]
pub struct Tagged<D>(u16);

#[typekin::integral(
    domain = ..=50,
    with = external,
    friend = _(Tagged<D>) -> Within,
)]
pub struct Half<D>(u16);

pub struct In;

#[unsafe(no_mangle)]
pub fn facet_half(tagged: Tagged<In>) -> Half<In> {
    return Half::of(tagged);
}
"#;

pub(crate) const FACET_WITHIN_GENERIC_TARGET: Rejection = Rejection {
    name: "facet_within_refutes_a_generic_target_where_instantiated",
    expected: "Tagged<D> not within Half: value not in ..=50: 51",
    source: FACET_WITHIN_GENERIC_SOURCE,
};

pub(crate) const FACET_RESCALE_GENERIC_TARGET: Rejection = Rejection {
    name: "facet_rescale_rejects_a_generic_target_where_instantiated",
    expected: "cannot rescale Sparse<D> onto Carried: the domain of Sparse<D> is not one interval",
    source: r#"
#[typekin::integral(domain = ..=10 | 20..=30)]
pub struct Sparse<D>(u8);

#[typekin::integral(
    domain = ..=100,
    with = external,
    friend = _(Sparse<D>) -> Rescale,
)]
pub struct Carried<D>(u8);

#[unsafe(no_mangle)]
pub fn facet_carried(sparse: Sparse<u8>) -> Carried<u8> {
    return Carried::rescale(sparse);
}
"#,
};

// -------------------------------------------------------------------------
// Packed

pub(crate) const PACKED_FIELD_TOO_WIDE: Rejection = Rejection {
    name: "packed_refutes_a_field_too_wide_for_its_window",
    expected: "Version does not fit bits 10..16 of Header: value needs more than 6 bits: 64",
    source: r#"
#[typekin::integral(domain = ..=64)]
pub struct Version(u8);

#[typekin::packed(repr = u16, konst = none)]
pub struct Header {
    #[bits(10..16)]
    pub version: Version,
    #[bits(0..8)]
    pub data: u8,
}
"#,
};

pub(crate) const PACKED_SIGNED_FIELD_TOO_WIDE: Rejection = Rejection {
    name: "packed_refutes_a_signed_field_too_wide_for_its_window",
    expected: "Delta does not fit bits 0..6 of Header: value needs more than 6 bits: -40",
    source: r#"
#[typekin::integral(domain = -40..=20)]
pub struct Delta(i8);

#[typekin::packed(repr = u8)]
pub struct Header {
    #[bits(0..6)]
    pub delta: Delta,
}
"#,
};

pub(crate) const PACKED_NON_ZERO_UNPROVEN: Rejection = Rejection {
    name: "packed_cannot_prove_non_zero_when_every_field_admits_zero",
    expected: "cannot prove non_zero for Flags: no field vouched for excludes zero",
    source: r#"
#[typekin::integral(domain = ..8)]
pub struct Small(u8);

#[typekin::packed(repr = u8, with = non_zero)]
pub struct Flags {
    #[bit(0)]
    pub enabled: bool,
    #[bits(1..4)]
    pub small: Small,
}
"#,
};

/// The record's default validator calls the field's
/// `try_make`, which `konst = none` leaves non-const.
pub(crate) const PACKED_NON_CONST_FIELD: Rejection = Rejection {
    name: "packed_rejects_a_non_const_field_under_stable_konst",
    expected: "cannot call non-const",
    source: r#"
#[typekin::integral(konst = none, domain = 1..)]
pub struct Id(u8);

#[typekin::packed(repr = u8)]
pub struct Record {
    #[bits(0..8)]
    pub id: Id,
}
"#,
};

/// A packed record publishes the hull of its claimed bits: bits 0..8 and 10
/// need 11 bits, so a 10-bit window is refuted.
pub(crate) const PACKED_PACKED_FIELD_TOO_WIDE: Rejection = Rejection {
    name: "packed_refutes_a_packed_field_too_wide_for_its_window",
    expected: "Inner does not fit bits 0..10 of Outer: value needs more than 10 bits: 1024",
    source: r#"
#[typekin::packed(repr = u16)]
pub struct Inner {
    #[bits(0..8)]
    pub low: u8,
    #[bit(10)]
    pub flag: bool,
}

#[typekin::packed(repr = u16)]
pub struct Outer {
    #[bits(0..10)]
    pub inner: Inner,
}
"#,
};

pub(crate) const PACKED_UNVOUCHED_ZERO: Rejection = Rejection {
    name: "packed_nonzero_needs_trusted_evidence",
    expected: "cannot prove non_zero for Frame: no field vouched for excludes zero",
    source: r#"
#[typekin::integral(domain = 1.., unsafe_code = deny)]
pub struct Byte(u8);

#[typekin::packed(repr = u8, with = non_zero)]
pub struct Frame {
    #[bits(0..8)]
    pub byte: Byte,
}
"#,
};

/// A field type that is no typekin integer type: rustc reports the items it
/// lacks at the field.
pub(crate) const PACKED_PLAIN_ENUM_FIELD: Rejection = Rejection {
    name: "packed_reports_a_plain_enum_field_at_the_field",
    expected: "IntKin",
    source: r#"
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Off,
    On,
}

impl Mode {
    pub const fn raw(self) -> u8 {
        return self as u8;
    }

    pub const fn try_make(value: u8) -> Result<Self, u8> {
        return match value {
            0 => Ok(Self::Off),
            1 => Ok(Self::On),
            _ => Err(value),
        };
    }
}

#[typekin::packed(repr = u8)]
pub struct Record {
    #[bits(0..2)]
    pub mode: Mode,
}
"#,
};

pub(crate) const PACKED_FLOAT_BACKED_FIELD: Rejection = Rejection {
    name: "packed_reports_a_float_backed_field_at_the_field",
    expected: "IntKin",
    source: r#"
#[typekin::float]
pub struct Ratio(f32);

#[typekin::packed(repr = u32, without = [eq, hash])]
pub struct Record {
    #[bits(0..32)]
    pub ratio: Ratio,
}
"#,
};

/// An alias names no primitive to typekin: the field is a typekin field,
/// and `u8` lacks a typekin type's items.
pub(crate) const PACKED_ALIASED_PRIMITIVE_FIELD: Rejection = Rejection {
    name: "packed_reports_an_aliased_primitive_field_at_the_field",
    expected: "`u8",
    source: r#"
pub type Byte = u8;

#[typekin::packed(repr = u16)]
pub struct Record {
    #[bits(0..8)]
    pub byte: Byte,
}
"#,
};

// -------------------------------------------------------------------------
// facet

/// Depends on `typekin` without `facet`, so `typekin::facet` is absent. Its own
/// crate: rustc stops after a name it cannot resolve, before the checks
/// the other rejections need.
pub(crate) const FACET_ABSENT: Fixture = Fixture {
    name: "facet_absent",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    features: &[],
    dependencies: "",
};

pub(crate) const FACET_WITHOUT_FEATURE: Rejection = Rejection {
    name: "facet_needs_the_facet_feature",
    expected: "could not find `facet` in `typekin`",
    source: r#"
#[typekin::integral]
pub struct Port(u16);
"#,
};

pub(crate) static FACET_ABSENT_CHECKED: LazyLock<Checked> =
    LazyLock::new(|| {
        return check(&FACET_ABSENT, &rejections(&[&FACET_WITHOUT_FEATURE]));
    });

// -------------------------------------------------------------------------
// Harness: an error outside every case fails each rejection of its fixture,
// even one rejected as expected. Both fixtures hold
// `HIDDEN_TUPLE_CONSTRUCTION`, which `REJECTED` rejects on its own.

/// An error on a line of `src/lib.rs` before every case.
pub(crate) const ERROR_OUTSIDE_CASES: Fixture = Fixture {
    name: "harness_error_outside_cases",
    toolchain: Toolchain::Nightly,
    target: None,
    header: r#"pub const OUTSIDE: u8 = "text";"#,
    features: &["facet"],
    dependencies: "",
};

/// An error in `src/other.rs`, a module file of the crate that holds no
/// case; [`check_error_in_another_file`] writes it.
pub(crate) const ERROR_IN_ANOTHER_FILE: Fixture = Fixture {
    name: "harness_error_in_another_file",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "mod other;",
    features: &["facet"],
    dependencies: "",
};

/// Writes the `src/other.rs` of [`ERROR_IN_ANOTHER_FILE`] and checks it.
pub(crate) fn check_error_in_another_file() -> Checked {
    let source = fixture_root()
        .join(ERROR_IN_ANOTHER_FILE.name)
        .join("src")
        .join("other.rs");
    write_if_changed(&source, r#"pub const OTHER: u8 = "text";"#);
    return check(
        &ERROR_IN_ANOTHER_FILE,
        &rejections(&[&HIDDEN_TUPLE_CONSTRUCTION]),
    );
}
