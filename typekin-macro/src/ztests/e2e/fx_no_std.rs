use std::sync::LazyLock;

use crate::*;

/// An independent Cargo graph: no other consumer can enable the facet crate.
pub(crate) fn inline_crate() -> std::path::PathBuf {
    return write_crate("no_std_inline", &[], "", INLINE);
}

const INLINE: &str = r#"
#![no_std]
extern crate alloc;

use typekin::prelude::*;

#[typekin::integral(without = external, domain = ..=127, prove = bitand)]
pub struct Code(u8);

#[typekin::integral(without = external, domain = ..=255, friend = Within for Code)]
pub struct Byte(u16);

#[typekin::integral(without = external, domain = ..=100, friend = Rescale for Code)]
pub struct Share(u16);

#[typekin::integral(without = external, domain = 1..=127, friend = Make for Code)]
pub struct Positive(u8);

#[typekin::ieee_float(without = external, domain = 0.0..=127.0, friend = Within for Code)]
pub struct Amount(f32);

#[typekin::bitflag(without = external, repr = u8)]
pub enum Mode { Ready = 1 }

#[typekin::packed(without = external, repr = u16)]
pub struct Header {
    #[bits(0..7)]
    pub code: Code,
    #[bits(8..16)]
    pub mode: ModeValue,
}

#[typekin::text(without = external, std = false, len = 1..=5)]
pub struct Tag(&'static str);

#[typekin::text(without = external, std = false, len = 1.., friend = Make for Tag)]
pub struct Label(&'static str);

const _: () = assert!(Code::DOMAIN.max().unwrap().raw() == 127);
const _: () = assert!(Tag::DOMAIN.length().last == 5);
const _: () = assert!(Amount::DOMAIN.min().unwrap().raw() == 0.0);

pub fn convert(h: Header) -> (Byte, Share, Positive, Amount, Label) {
    let code = h.code() & code!(63);
    (Byte::of(code), Share::rescale(code), Positive::of(code), Amount::of(code), Label::of(tag!("tag")))
}
"#;

// -------------------------------------------------------------------------
// core only

pub(crate) const CORE: Fixture = Fixture {
    name: "no_std_core",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "#![no_std]",
    features: &["facet"],
    dependencies: "",
};

/// `core`'s float math needs the `nightly` feature, which would count for the
/// types of [`CORE`] too.
pub(crate) const CORE_NIGHTLY: Fixture = Fixture {
    name: "no_std_core_nightly",
    header: "
#![no_std]
#![feature(core_float_math)]
",
    features: &[
        "facet",
        "nightly",
    ],
    ..CORE
};

pub(crate) const INTEGRAL: Case = Case {
    name: "integral_compiles_for_a_no_std_consumer",
    source: r#"
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(domain = self::is_even(_))]
pub struct Even(u8);

pub fn build_even(value: u8) -> Result<Even, u8> {
    return Even::try_make(value);
}

pub fn parse_even(value: &str) -> Result<Even, ()> {
    return value.parse();
}
"#,
};

pub(crate) const BITFLAG: Case = Case {
    name: "bitflag_compiles_for_a_no_std_consumer",
    source: r#"
#[typekin::bitflag(repr = u8)]
pub enum Permission {
    Read = 0b001,
    Write = 0b010,
}

pub fn build_permission(value: u8) -> PermissionValue {
    return Permission::from_bits_truncate(value);
}
"#,
};

pub(crate) const FLOAT: Case = Case {
    name: "float_compiles_for_a_no_std_consumer",
    source: r#"
#[typekin::ieee_float(konst = false)]
pub struct Meters(f64);

pub fn scale(value: Meters, by: f64) -> Meters {
    return -(value * by);
}

pub fn parse_meters(value: &str) -> Result<Meters, ()> {
    return value.parse();
}
"#,
};

pub(crate) const VALIDATED_FLOAT: Case = Case {
    name: "validated_float_compiles_for_a_no_std_consumer",
    source: r#"
#[typekin::normalized_float(domain = 0.0..=core::f64::consts::TAU)]
pub struct Angle(f64);

pub fn build_angle(value: f64) -> Result<Angle, f64> {
    return Angle::try_make(value);
}

pub fn order(lhs: Angle, rhs: Angle) -> core::cmp::Ordering {
    return lhs.cmp(&rhs);
}
"#,
};

pub(crate) const FLOAT_POINT: Case = Case {
    name: "float_point_compiles_for_a_no_std_consumer",
    source: r#"
#[typekin::point]
pub struct Instant(f32);

pub fn elapsed(start: Instant, end: Instant) -> Instant {
    return end - start;
}
"#,
};

pub(crate) const NIGHTLY_MATH_FLOAT: Case = Case {
    name: "nightly_math_float_compiles_for_a_no_std_consumer",
    source: r#"
use typekin::prelude::*;

#[typekin::ieee_float(
    konst = false,
    math = core,
    domain = floor in {0.0},
)]
pub struct Fraction(f64);

pub fn build_fraction(value: f64) -> Result<Fraction, f64> {
    return Fraction::try_make(value);
}

pub fn truncate(value: Fraction) -> Fraction {
    return value.trunc();
}

pub fn root(value: Fraction) -> Fraction {
    return value.sqrt();
}
"#,
};

pub(crate) const ERROR_TYPES: Case = Case {
    name: "error_types_compile_for_a_no_std_consumer",
    source: r#"
#[typekin::integral(domain = 1..=9, error = DigitError)]
pub struct Digit(u8);

#[typekin::integral(konst = false, overlay = checked, error = CountError)]
pub struct Count(u32);

#[typekin::bitflag(repr = u8, integral = [domain = ..=3, error = PermError])]
pub enum Perm {
    Read = 0b01,
    Write = 0b10,
}

pub fn build_digit(value: u8) -> Result<Digit, DigitError> {
    return Digit::try_make(value);
}

pub fn parse_digit(value: &str) -> Result<Digit, DigitParseError> {
    return value.parse();
}

pub fn add(lhs: Count, rhs: Count) -> Result<Count, CountError> {
    return lhs + rhs;
}

pub fn parse_perm(value: &str) -> Result<PermValue, PermValueParseError> {
    return value.parse();
}

pub fn as_error(error: &DigitError) -> &dyn core::error::Error {
    return error;
}
"#,
};

/// The map and the clamping constructors use `core` alone: no `f64::round`.
pub(crate) const RESCALE_AND_CLAMPING: Case = Case {
    name: "rescale_and_clamping_compile_for_a_no_std_consumer",
    source: r#"
#[typekin::integral(domain = ..=200)]
pub struct Level(u8);

#[typekin::integral(
    domain = ..=100,
    friend = [Rescale for Level, Rescale for u128],
)]
pub struct Percent(u8);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub struct Unit(f64);

pub fn rescale(level: Level, wide: u128) -> (Percent, Percent) {
    return (Percent::rescale(level), Percent::rescale(wide));
}

pub fn clamp(raw: u8, value: f64, unit: f64) -> (Percent, Option<Percent>, Unit) {
    return (
        Percent::make_clamped(raw),
        Percent::from_f64_clamped(value),
        Unit::make_clamped(unit),
    );
}
"#,
};

/// A `&'static str` text needs no `alloc`, with or without `std = false`.
pub(crate) const STATIC_TEXT: Case = Case {
    name: "static_text_compiles_for_a_no_std_consumer",
    source: r#"
#[typekin::text(domain = {"red", "green"})]
pub struct Color(&'static str);

#[typekin::text(
    std = false,
    len = 1..=8,
    chars = ascii_lowercase,
    error = SlugError,
)]
pub struct Slug(&'static str);

pub const RED: Color = color!("red");

pub fn build_slug(value: &'static str) -> Result<Slug, SlugError> {
    return Slug::try_make(value);
}

pub fn is_red(color: Color) -> bool {
    return color == "red" && color.raw() == RED.raw();
}
"#,
};

pub(crate) static CORE_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &CORE,
        &cases(&[
            &INTEGRAL,
            &BITFLAG,
            &FLOAT,
            &VALIDATED_FLOAT,
            &FLOAT_POINT,
            &ERROR_TYPES,
            &RESCALE_AND_CLAMPING,
            &STATIC_TEXT,
        ]),
    );
});

pub(crate) static CORE_NIGHTLY_CHECKED: LazyLock<Checked> =
    LazyLock::new(|| {
        return check(&CORE_NIGHTLY, &cases(&[&NIGHTLY_MATH_FLOAT]));
    });

// -------------------------------------------------------------------------
// alloc

pub(crate) const ALLOC: Fixture = Fixture {
    name: "no_std_alloc",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "
#![no_std]

extern crate alloc;
",
    features: &["facet_alloc"],
    dependencies: "",
};

pub(crate) const TEXT: Case = Case {
    name: "text_compiles_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::string::String;

fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'-');
}

#[typekin::text(std = false, domain = self::is_slug(_))]
pub struct Slug(String);

pub fn build_slug(value: &str) -> Result<Slug, ()> {
    return Slug::try_from_str(value);
}

#[typekin::text(std = false)]
#[derive(Default)]
pub struct Note(String);

pub const BLANK: Note = Note::EMPTY;

pub fn blank_note() -> Note {
    return Note::default();
}
"#,
};

pub(crate) const TEXT_ERROR: Case = Case {
    name: "text_error_compiles_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::string::String;

#[typekin::text(std = false, domain = {"tcp", "udp"}, error = ProtoError)]
pub struct Proto(String);

pub fn build_proto(value: &str) -> Result<Proto, ProtoError> {
    return Proto::try_from_str(value);
}

pub fn as_error(error: &ProtoError) -> &dyn core::error::Error {
    return error;
}
"#,
};

pub(crate) const TEXT_CONSTRAINTS: Case = Case {
    name: "text_constraints_compile_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::string::String;

#[typekin::text(
    std = false,
    len = 1..=8,
    chars = [ascii_alphanumeric, 'é'],
    forbid = '0',
    case = lower,
    error = CodeError,
    friend = Make for Short,
)]
pub struct Code(String);

#[typekin::text(std = false, len = 1..=2, chars = ascii_digit)]
pub struct Short(String);

#[typekin::text(std = false, parsed = u16, error = PortTextError)]
pub struct PortText(String);

pub fn build_code(value: &str) -> Result<Code, CodeError> {
    return Code::try_from_str(value);
}

pub fn port(value: &PortText) -> u16 {
    return value.parsed();
}
"#,
};

/// The text traits over `alloc`'s `String`, in a `no_std` crate with the
/// facet's `alloc` and without its `std`.
pub(crate) const FACET_TEXT: Case = Case {
    name: "facet_text_traits_compile_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::string::String;
use typekin::facet::prelude::*;

#[typekin::text(std = false, len = 1..=8, with = external)]
pub struct Tag(String);

pub fn tagged(tag: Tag) -> Result<Tag, ()> {
    return tag.try_push('!');
}

pub fn length(tag: &Tag) -> usize {
    return tag.len();
}
"#,
};

/// `Box<str>`, `Arc<str>`, and `&'static str` text over `alloc` (ADR 0031),
/// a friend across owners, and the facet crate's `Text` over each.
pub(crate) const TEXT_OWNERS: Case = Case {
    name: "text_owners_compile_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::boxed::Box;
use alloc::sync::Arc;
use typekin::facet::Text;

#[typekin::text(std = false, len = 1..=8, chars = ascii_lowercase, with = external)]
pub struct Code(&'static str);

#[typekin::text(std = false, len = 1..=8, friend = Make for Code, with = external)]
pub struct BoxCode(Box<str>);

#[typekin::text(std = false, domain = {"tcp", "udp"}, error = ProtoError, with = external)]
pub struct Proto(Arc<str>);

pub const HTTP: Code = code!("http");

pub fn boxed(code: Code) -> BoxCode {
    return BoxCode::of(code);
}

pub fn build_proto(value: &str) -> Result<Proto, ProtoError> {
    return value.parse();
}

pub fn length<T: Text>(it: &T) -> usize {
    return it.len();
}
"#,
};

pub(crate) static ALLOC_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &ALLOC,
        &cases(&[
            &TEXT,
            &TEXT_ERROR,
            &TEXT_CONSTRAINTS,
            &FACET_TEXT,
            &TEXT_OWNERS,
        ]),
    );
});

// -------------------------------------------------------------------------
// Serde with alloc

pub(crate) const SERDE: Fixture = Fixture {
    name: "no_std_serde",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "
#![no_std]

extern crate alloc;
",
    features: &[
        "facet_alloc",
        "facet_serde",
    ],
    dependencies: r#"serde = { version = "1", default-features = false, features = ["alloc"] }"#,
};

pub(crate) const SERDE_TYPES: Case = Case {
    name: "serde_compiles_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::string::String;

const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(domain = self::is_even(_), with = serde)]
pub struct Even(u8);

#[typekin::text(std = false, with = serde)]
pub struct Text(String);

#[typekin::bitflag(
    repr = u8,
    serde = name,
)]
pub enum Permission {
    Read = 0b001,
    Write = 0b010,
}
"#,
};

pub(crate) static SERDE_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    return check(&SERDE, &cases(&[&SERDE_TYPES]));
});

// -------------------------------------------------------------------------
// Stable, Serde without alloc

pub(crate) const STABLE: Fixture = Fixture {
    name: "no_std_stable",
    toolchain: Toolchain::Stable,
    target: None,
    header: "#![no_std]",
    features: &[
        "facet",
        "facet_serde",
    ],
    dependencies: r#"serde = { version = "1", default-features = false }"#,
};

pub(crate) const GENERIC: Case = Case {
    name: "generic_integrals_compile_in_no_std_on_stable",
    source: r#"
use typekin::prelude::*;

#[typekin::integral(
    overlay = wrapping {},
    with = serde,
)]
pub struct Stored<'de, T: ?Sized, const SPACE: u8>(u32);

pub fn transform<'a, T: ?Sized, const SPACE: u8>(raw: u32) -> u32 {
    let initial = Stored::<'a, T, SPACE>::make(raw);
    let parsed: Stored<'a, T, SPACE> = "2".parse().unwrap();
    let mapped = initial.map(|value| value.wrapping_add(1));
    return (mapped + parsed).raw();
}
"#,
};

/// The facet traits on stable: plain impls, in a `no_std` crate.
pub(crate) const FACET: Case = Case {
    name: "facet_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::facet::{Construct, Typekin};

#[typekin::integral(domain = 1..=1023, with = external)]
pub struct Port(u16);

#[typekin::integral(with = external)]
pub struct Plain(u32);

pub fn rebuild<T: Typekin>(raw: T::Raw) -> Result<T, T::Error> {
    return T::try_construct(raw);
}

pub fn port(raw: u16) -> Option<u16> {
    return rebuild::<Port>(raw).ok().map(Typekin::raw);
}

pub fn plain(raw: u32) -> u32 {
    return Typekin::raw(Plain::construct(raw));
}
"#,
};

/// The primitive layer on stable, in a `no_std` crate.
pub(crate) const FACET_PRIMITIVES: Case = Case {
    name: "facet_primitives_compile_in_no_std_on_stable",
    source: r#"
use typekin::facet::num::{Int, TryIntoPrim, UnsignedIntNonConst};

pub fn ones<T: Int>(it: T) -> u32 {
    return it.count_ones();
}

pub fn narrow<T: TryIntoPrim>(it: T) -> Option<u8> {
    return it.try_into_u8().ok();
}

pub fn carry<T: UnsignedIntNonConst>(it: T) -> (T, bool) {
    return it.carrying_add(T::ONE, false);
}
"#,
};

/// The integer-backed type traits on stable, in a `no_std` crate: the forwards,
/// the conversions, and the counter use the facet crate, the proofs use
/// `typekin-proof`.
pub(crate) const FACET_INT: Case = Case {
    name: "facet_integer_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::integral(domain = 1..=1000, with = external)]
pub struct Load(u16);

#[typekin::integral(domain = 97..=122, with = [external, core_ascii])]
pub struct Lower(u8);

#[typekin::counter(domain = 1.., with = external)]
pub struct Ticket(u32);

#[typekin::integral(domain = ..=1000, with = external, friend = Within for Load)]
pub struct Wide(u32);

#[typekin::integral(domain = ..=1000, with = external, friend = Rescale for Lower)]
pub struct Scaled(u16);

pub fn ones<T: CoreBits>(it: T) -> u32 {
    return it.count_ones();
}

pub fn middle(lhs: Load, rhs: Load) -> u16 {
    return lhs.midpoint(rhs).raw();
}

pub fn narrow(load: Load) -> Option<u8> {
    return load.try_into_u8().ok();
}

pub fn upper(letter: Lower) -> Option<Lower> {
    return letter.checked_to_ascii_uppercase();
}

pub fn following(ticket: Ticket) -> Option<Ticket> {
    return ticket.checked_next();
}

pub fn widen(load: Load) -> Wide {
    return Wide::of(load);
}

pub fn scale(letter: Lower) -> Scaled {
    return Scaled::rescale(letter);
}
"#,
};

/// The float-backed type traits on stable, in a `no_std` crate without the
/// facet's `std`: `core_float` and the conversions, no float math.
pub(crate) const FACET_FLOAT: Case = Case {
    name: "facet_float_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::ieee_float(domain = 0.0..=1.0, with = external)]
pub struct Ratio(f64);

#[typekin::ieee_float(with = external)]
pub struct Reading(f32);

pub fn inverse(ratio: Ratio) -> Option<Ratio> {
    return ratio.checked_recip();
}

pub fn larger(lhs: Reading, rhs: Reading) -> Reading {
    return lhs.max(rhs);
}

pub fn whole(ratio: Ratio) -> Option<u8> {
    return ratio.try_into_u8().ok();
}
"#,
};

/// `FlagEnum` and `FlagSet` on stable, in a `no_std` crate: the text
/// grammar and the iterators come from the facet crate.
pub(crate) const FACET_BITFLAG: Case = Case {
    name: "facet_bitflag_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::bitflag(repr = u8, with = [external, display], integral = [with = from_str])]
pub enum Perm {
    Read = 1,
    Write = 2,
}

pub fn both() -> PermValue {
    return Perm::Read | Perm::Write;
}

pub fn names(value: PermValue) -> usize {
    return value.iter_names().count();
}

pub fn parsed(text: &str) -> Option<PermValue> {
    return text.parse().ok();
}
"#,
};

/// `facet::serde` on stable, in a `no_std` crate without `alloc`: the Serde
/// impls of an integer and a bitflag forward to it.
pub(crate) const FACET_SERDE: Case = Case {
    name: "facet_serde_helpers_compile_in_no_std_on_stable",
    source: r#"
#[typekin::integral(domain = 1..=1023, with = [external, serde])]
pub struct Port(u16);

#[typekin::bitflag(repr = u8, with = external, serde = auto)]
pub enum Perm {
    Read = 1,
    Write = 2,
}

pub fn ports<'de, D: serde::Deserializer<'de>>(it: D) -> Result<Port, D::Error> {
    return serde::Deserialize::deserialize(it);
}
"#,
};

pub(crate) static STABLE_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &STABLE,
        &cases(&[
            &GENERIC,
            &FACET,
            &FACET_PRIMITIVES,
            &FACET_INT,
            &FACET_FLOAT,
            &FACET_BITFLAG,
            &FACET_SERDE,
        ]),
    );
});
