use std::path::PathBuf;
use std::sync::LazyLock;

use crate::fx_compile_fail::{
    FACET_WITHIN_GENERIC_SOURCE,
    WITHIN_GENERIC_SOURCE,
};
use crate::*;

pub(crate) const LITERAL_PROVIDER: &str = r#"
pub mod net {
    #[typekin::integral(domain = 1..=1023, unsafe = allow)]
    pub struct Port(u16);

    #[typekin::integral(
        domain = ..=100,
        lit_path = crate::net::Percent,
    )]
    pub struct Percent(u8);

    pub trait Direction {}

    #[typekin::integral(with = external)]
    pub struct SeqPoint<D: Direction>(u32);
}
"#;

/// The `literal_provider` crate, written once per run before the first
/// fixture that depends on it is checked.
pub(crate) static LITERAL_PROVIDER_CRATE: LazyLock<PathBuf> =
    LazyLock::new(|| {
        return write_crate(
            "literal_provider",
            &["facet"],
            "",
            LITERAL_PROVIDER,
        );
    });

/// Depends on `literal_provider`, a sibling fixture directory; `facet_nightly`
/// makes the facet traits `const trait`s, and `konst = nightly` the
/// `TryInto` impls that call them `const`.
pub(crate) const LITERAL_CONSUMER: Fixture = Fixture {
    name: "literal_consumer",
    toolchain: Toolchain::Nightly,
    target: None,
    header: concat!(
        "
#![feature(const_clone)]
#![feature(const_closures)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]
",
        include_str!("machinery/absent.rs"),
    ),
    features: &[
        "facet_nightly",
        "facet_alloc",
    ],
    dependencies: r#"literal_provider = { path = "../literal_provider" }"#,
};

pub(crate) const PUBLIC_LITERAL: Case = Case {
    name: "public_literal_is_usable_from_another_crate",
    source: r#"
use literal_provider::net::{Port, port};

pub const HTTPS: Port = port!(443);

pub fn percent() -> u8 {
    return literal_provider::net::percent!(42).raw();
}
"#,
};

/// A `lit_path` literal's export is named after the path, not the
/// declaration's location.
pub(crate) const PATH_LITERAL_EXPORT: Case = Case {
    name: "lit_path_exports_under_its_module_path",
    source: r#"
pub fn percent() -> u8 {
    return literal_provider::__typekin__percent__net!(42).raw();
}
"#,
};

/// `literal_provider` declares a default integral over `u8` (`Percent`):
/// without `primitive_left` it puts no `PartialEq<Percent>` on `u8`, so the
/// primitive's own comparison still infers its right-hand side.
pub(crate) const PRIMITIVE_LEFT_OTHER_CRATE: Case = Case {
    name: "primitive_comparison_infers_beside_a_dependency_type",
    source: r#"
use literal_provider::net::Percent;

pub fn is_five(byte: u8) -> bool {
    return byte == "5".parse().unwrap();
}

pub fn is_percent(percent: Percent, byte: u8) -> bool {
    return percent == byte;
}
"#,
};

pub(crate) const LOCAL_FACET_OPERAND: Case = Case {
    name: "dependency_operators_coexist_with_a_local_operand",
    source: r#"
use core::ops::{Add, Sub, SubAssign};
use literal_provider::net::{Direction, SeqPoint};
use typekin::facet::{Math, Seal};

pub struct Inbound;
impl Direction for Inbound {}
pub struct Local(pub u32);

impl<D: Direction> Sub<Local> for SeqPoint<D> {
    type Output = i64;
    fn sub(self, rhs: Local) -> i64 {
        return i64::from(self.raw()) - i64::from(rhs.0);
    }
}

impl<D: Direction> SubAssign<Local> for SeqPoint<D> {
    fn sub_assign(&mut self, rhs: Local) {
        *self -= rhs.0;
    }
}

// Even providing the provider's facet capability for *every* token
// doesn't make this consumer's Local a generated operator operand.
impl<X> Seal<SeqPoint<Inbound>, X> for Local {
    fn conversion(self) -> u32 { self.0 }
}
impl<X> Math<SeqPoint<Inbound>, X> for Local {}
impl<X> typekin::facet::TryMake<SeqPoint<Inbound>, X> for Local {
    type Rejection = u32;
    fn try_make(self) -> Result<SeqPoint<Inbound>, u32> {
        return typekin::facet::Typekin::try_construct(self.0);
    }
}
impl<X> typekin::facet::Make<SeqPoint<Inbound>, X> for Local {}

pub fn from_local(value: Local) -> SeqPoint<Inbound> {
    return SeqPoint::of(value);
}

pub fn distance(mut point: SeqPoint<Inbound>) -> i64 {
    assert_not_impl!(SeqPoint<Inbound>: Add<Local>);
    point -= Local(1);
    point -= SeqPoint::make(2);
    return (point - 3) - Local(4);
}
"#,
};

/// `konst = nightly`: the facet traits' impls are `const impl`, usable in
/// constants and `const fn`s.
pub(crate) const FACET_CONST: Case = Case {
    name: "facet_traits_are_const_under_nightly_konst",
    source: r#"
use typekin::facet::{Construct, Typekin};

#[typekin::integral(domain = 1..=1023, konst = nightly, with = external)]
pub struct Port(u16);

#[typekin::integral(konst = nightly, with = external)]
pub struct Plain(u32);

pub const fn rebuild<T: [const] Typekin>(raw: T::Raw) -> Result<T, T::Error> {
    return T::try_construct(raw);
}

pub const HTTPS: u16 = match rebuild::<Port>(443) {
    Ok(port) => Typekin::raw(port),
    Err(_) => panic!("valid port rejected"),
};

pub const SEVEN: u32 = Typekin::raw(<Plain as Construct>::construct(7));
"#,
};

/// The primitive layer under `facet_nightly`: `const impl`s for the
/// primitives.
pub(crate) const FACET_PRIMITIVES_CONST: Case = Case {
    name: "facet_primitives_are_const_with_facet_nightly",
    source: r#"
use typekin::facet::num::{Int, TryIntoPrim, UnsignedInt};

pub const fn ones<T: [const] Int>(it: T) -> u32 {
    return it.count_ones();
}

pub const fn shifted<T: [const] UnsignedInt>(it: T, right: T) -> T {
    return it.funnel_shl(right, 4);
}

pub const fn narrow<T: [const] TryIntoPrim>(it: T) -> u8 {
    return match it.try_into_u8() {
        Ok(it) => it,
        Err(()) => 0,
    };
}

pub const ONES: u32 = ones(0b1011_u8);
pub const SHIFTED: u32 = shifted(0x1234_5678_u32, 0x9abc_def0);
pub const NARROW: u8 = narrow(300_u16);
"#,
};

/// `konst = nightly`: the facet crate's `map` and `try_map` in constants, with
/// `const` closures.
pub(crate) const FACET_MAP_CONST: Case = Case {
    name: "facet_map_is_const_under_nightly_konst",
    source: r#"
use typekin::facet::{Map, TryMap, Typekin};

#[typekin::limit(domain = 1..=10, konst = nightly, with = external)]
pub struct Retries(u8);

const THREE: Retries = match Retries::try_make(3) {
    Ok(it) => it,
    Err(_) => panic!("valid retries rejected"),
};

pub const FOUR: u8 = Typekin::raw(THREE.map(const |it| it + 1));
pub const TOO_MANY: bool = THREE.try_map(const |it| it + 8).is_err();
"#,
};

/// `konst = nightly`: operators, checked forms and friends dispatched
/// through the facet crate in constants.
pub(crate) const FACET_OPS_CONST: Case = Case {
    name: "facet_operators_are_const_under_nightly_konst",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::integral(
    domain = ..=1000,
    konst = nightly,
    with = external,
    friend = Math for u8,
)]
pub struct Level(u16);

#[typekin::integral(domain = -100..=100, konst = nightly, with = external)]
pub struct Offset(i16);

#[typekin::saturating(domain = 10..=90, konst = nightly, with = external)]
pub struct Clamp(u8);

#[typekin::integral(
    domain = 1..=100,
    overlay = checked,
    konst = nightly,
    with = external,
)]
pub struct Gauge(u8);

const fn even(value: u8) -> bool {
    return value & 1 == 0;
}

#[typekin::integral(
    domain = self::even(_),
    prove = [add, bitand(u8)],
    konst = nightly,
    with = external,
)]
pub struct Even(u8);

const TWO: Even = match Even::try_make(2) {
    Ok(value) => value,
    Err(_) => panic!("even value rejected"),
};
const _: () = assert!((TWO + TWO).raw() == 4);
const _: () = assert!(TWO.checked_add(1_u8).is_none());
const _: () = assert!((TWO & 3_u8).raw() == 2);
const _: () = {
    let mut value = TWO;
    value += TWO;
    value &= 7_u8;
    value <<= 1;
    assert!(value.raw() == 8);
};
const _: () = assert!(TWO.checked_bitand(TWO).is_some());

pub trait Direction {}
pub struct Inbound;
impl Direction for Inbound {}

#[typekin::integral(konst = nightly, with = external)]
pub struct SeqPoint<D: Direction>(u32);

const fn retreat<D: Direction>(mut point: SeqPoint<D>) -> SeqPoint<D> {
    point -= SeqPoint::make(2);
    return point - 3;
}

const _: () = assert!(retreat(SeqPoint::<Inbound>::make(12)).raw() == 7);
const POINT: SeqPoint<Inbound> = SeqPoint::of(12_u8);
const _: () = assert!(SeqPoint::<Inbound>::of(POINT).raw() == 12);
const _: () = assert!(SeqPoint::<Inbound>::try_of(12_u16).is_ok());
const _: () = assert!(Level::of(250_u8).into_u64() == 250);
const _: () = assert!(SeqPoint::checked_sub(SeqPoint::<Inbound>::make(2), 3_u32).is_none());
const _: () = assert!(SeqPoint::<Inbound>::make(1).checked_shr(32).is_none());

const fn offset(value: i16) -> Offset {
    return match Offset::try_make(value) {
        Ok(it) => it,
        Err(_) => panic!("valid offset rejected"),
    };
}

const fn clamp(value: u8) -> Clamp {
    return match Clamp::try_make(value) {
        Ok(it) => it,
        Err(_) => panic!("valid clamp rejected"),
    };
}

const fn gauge(value: u8) -> Gauge {
    return match Gauge::try_make(value) {
        Ok(it) => it,
        Err(_) => panic!("valid gauge rejected"),
    };
}

pub const SUM: u16 = (Level::of(7_u8) + Level::of(250_u8) + 3_u8).raw();
pub const CHECKED: bool =
    (Level::of(250_u8) * 4_u16).checked_add(1_u8).is_none();
const _: () = assert!(CHECKED);
const _: () = assert!(Offset::checked_shl(offset(25), 2).is_some());
const _: () = assert!(offset(100).checked_not().is_none());
const _: () = assert!(gauge(60).checked_add(gauge(70)).is_none());
pub const NEGATED: i16 = (-offset(-100)).raw();
pub const SHIFTED: i16 = (offset(3) << 2).raw();
pub const SATURATED: u8 = (clamp(80) + clamp(50)).raw();

pub const REPORTED: bool = matches!(gauge(60) + gauge(70), Err(Some(130)));
"#,
};

/// `konst = nightly` with `with = nightly`: the float-backed type traits in
/// constants, `core_float` and the `const` float math, which the facet
/// reads from `::core::fNN::math`.
pub(crate) const FACET_FLOAT_CONST: Case = Case {
    name: "facet_float_traits_are_const_under_nightly_konst",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::ieee_float(domain = 0.0..=1.0, konst = nightly, with = [external, nightly])]
pub struct Fraction(f64);

const fn fraction(raw: f64) -> Fraction {
    return match Fraction::try_make(raw) {
        Ok(it) => it,
        Err(_) => panic!("valid fraction rejected"),
    };
}

pub const FLOOR: f64 = fraction(0.75).floor().raw();
pub const NEXT: f64 = fraction(0.25).next_up().raw();
pub const INVERSE: bool = fraction(0.5).checked_recip().is_none();

#[typekin::ieee_float(without = external, domain = 0.0..=1.0)]
pub struct Small(f32);

#[typekin::ieee_float(konst = nightly, domain = 0.0..=1.0, friend = Within for Small)]
pub struct Wide(f64);

const _: () = assert!(Wide::of(small!(0.5)).raw() == 0.5);
"#,
};

/// `konst = nightly`: the integer-backed type traits in constants, a validated
/// default method, a proven override, a conversion, and the counter.
pub(crate) const FACET_INT_CONST: Case = Case {
    name: "facet_integer_traits_are_const_under_nightly_konst",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::integral(
    domain = 1..=1000,
    konst = nightly,
    with = [external, core_wrapping],
)]
pub struct Load(u16);

#[typekin::counter(domain = 1..=3, konst = nightly, with = external)]
pub struct Ticket(u8);

const fn load(raw: u16) -> Load {
    return match Load::try_make(raw) {
        Ok(it) => it,
        Err(_) => panic!("valid load rejected"),
    };
}

pub const SUM: u16 = load(300).wrapping_add(load(400)).raw();
pub const MIDDLE: u16 = load(1).midpoint(load(1000)).raw();
pub const NARROW: Result<u8, ()> = load(200).try_into_u8();
pub const LAST: Option<Ticket> = match Ticket::try_make(2) {
    Ok(it) => it.checked_next(),
    Err(_) => None,
};
"#,
};

/// `konst = nightly`: the text reads of `Text` in constants, through the
/// `const` `try_construct` that the `const` validation allows.
pub(crate) const FACET_TEXT_CONST: Case = Case {
    name: "facet_text_reads_are_const_under_nightly_konst",
    source: r#"
use typekin::facet::prelude::*;
use typekin::facet::Typekin;

#[typekin::text(len = ..=8, konst = nightly, with = external)]
pub struct Note(String);

#[typekin::text(len = 1..=8, konst = nightly)]
pub struct Tag(&'static str);

pub const TAG: Tag = tag!("label");
const _: () = assert!(TAG.raw().len() == 5);

pub fn owned_literal() -> Note {
    return note!("owned");
}

pub const fn length<T: [const] Text>(it: &T) -> usize {
    return it.len();
}

// A `String` has no `const` destructor: the constants forget the note.
const fn empty_length() -> (usize, bool) {
    let note = match Note::try_construct(String::new()) {
        Ok(it) => it,
        Err(_) => panic!("empty note rejected"),
    };
    let this = (length(&note), note.is_empty());
    ::core::mem::forget(note);
    return this;
}

pub const EMPTY: (usize, bool) = empty_length();
"#,
};

/// `konst = nightly`: `FlagEnum` and `FlagSet` in constants; matching
/// `from_name` in a `const fn` needs `const_cmp`.
pub(crate) const FACET_BITFLAG_CONST: Case = Case {
    name: "facet_bitflag_traits_are_const_under_nightly_konst",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::bitflag(repr = u8, konst = nightly, with = external)]
pub enum Perm {
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

pub const BOTH: u8 = Perm::Read.inserted(Perm::Write).bits();
pub const NAMED: Option<PermValue> = PermValue::from_name("Write");
pub const KNOWN: u8 = PermValue::from_bits_retain(0b1101).known_bits();
pub const FLAG: Result<Perm, PermValue> = PermValue::Exec.into_flag();

#[typekin::bitflag(
    repr = u8,
    konst = nightly,
    with = external,
    integral = [domain = {0, 1, 2, 4}],
)]
pub enum Mode {
    A = 1,
    B = 2,
    C = 4,
}

pub const REJECTED: Option<ModeValue> = ModeValue::from_bits(3);
const _: () = assert!(REJECTED.is_none());
"#,
};

/// `konst = nightly`: the base traits of a packed record in constants.
pub(crate) const FACET_PACKED_CONST: Case = Case {
    name: "facet_packed_base_traits_are_const_under_nightly_konst",
    source: r#"
use typekin::facet::prelude::*;
use typekin::facet::Typekin;

#[typekin::integral(domain = 1..=7, konst = nightly, error = InvalidCode)]
pub struct Code(u8);

#[typekin::integral(domain = ..=3, without = external)]
pub struct Channel(u8);

#[typekin::packed(repr = u8, konst = nightly)]
pub struct PackedCode {
    #[bits(1..4)]
    pub code: Code,
    #[bits(4..6)]
    pub channel: Channel,
}

const _: () = assert!(PackedCode::try_make(0).is_err());
const _: () = match PackedCode::try_make(38) {
    Ok(value) => assert!(value.code().raw() == 3 && value.channel().raw() == 2),
    Err(_) => panic!("valid code rejected"),
};

#[typekin::packed(repr = u8, konst = nightly, with = external)]
pub struct Frame {
    #[bit(0)]
    pub on: bool,
}

pub const FRAME: u8 = match Frame::try_construct(1) {
    Ok(it) => Typekin::raw(it),
    Err(_) => panic!("valid frame rejected"),
};
pub const GAP: bool = Frame::try_construct(2).is_err();
"#,
};

pub(crate) static LITERAL: LazyLock<Checked> = LazyLock::new(|| {
    LazyLock::force(&LITERAL_PROVIDER_CRATE);
    return check(
        &LITERAL_CONSUMER,
        &cases(&[
            &PUBLIC_LITERAL,
            &PATH_LITERAL_EXPORT,
            &PRIMITIVE_LEFT_OTHER_CRATE,
            &LOCAL_FACET_OPERAND,
            &WITHIN_OTHER_CRATE_SOURCE,
            &WITHIN_GENERIC_UNINSTANTIATED,
            &FACET_WITHIN_GENERIC_UNINSTANTIATED,
            &SAFE_BY_DEFAULT,
            &FACET_CONST,
            &FACET_PRIMITIVES_CONST,
            &FACET_MAP_CONST,
            &FACET_OPS_CONST,
            &FACET_INT_CONST,
            &FACET_FLOAT_CONST,
            &FACET_TEXT_CONST,
            &FACET_BITFLAG_CONST,
            &FACET_PACKED_CONST,
        ]),
    );
});

/// A crate without a lint level or a per-type key gets no generated `unsafe`,
/// so it can forbid `unsafe` in Rust source, which the macro cannot see.
pub(crate) const SAFE_BY_DEFAULT: Case = Case {
    name: "forbidden_unsafe_code_compiles_by_default",
    source: r#"
#![forbid(unsafe_code)]

#[typekin::integral(domain = 1..=100)]
pub struct Level(u8);

#[typekin::integral(domain = 1..)]
pub struct Count(u32);

#[typekin::ieee_float]
pub struct Ratio(f32);

#[typekin::text(len = 1..=8)]
pub struct Name(String);

#[typekin::bitflag(repr = u8, integral = [domain = 0..=7, storage = enum])]
pub enum Flag {
    A,
    B,
    C,
}

#[typekin::packed(repr = u16)]
pub struct Header {
    #[bits(0..8)]
    pub count: Count8,
    #[bits(8..16)]
    pub data: u8,
}

#[typekin::integral(domain = 1..)]
pub struct Count8(u8);
"#,
};

/// The package lints apply to the root; only the member opts in to the
/// workspace lints. Both forbid unsafe code without any per-type keys.
pub(crate) const MANIFEST_LINTS: Fixture = Fixture {
    name: "manifest_lints",
    toolchain: Toolchain::Stable,
    target: None,
    header: "",
    features: &["facet_alloc"],
    dependencies: r#"inherited = { path = "member" }

[lints.rust]
unsafe_code = "forbid"

[workspace.lints.rust]
unsafe_code = { level = "forbid", priority = 1 }
"#,
};

pub(crate) const LOCAL_LINT: Case = Case {
    name: "manifest_forbids_unsafe",
    source: r#"
#[typekin::integral(domain = 1..)]
pub struct Count(u32);

#[typekin::ieee_float]
pub struct Ratio(f32);

#[typekin::bitflag(repr = u8, integral = [domain = 0..=7, storage = enum])]
pub enum Flag { A, B, C }

#[typekin::packed(repr = u16)]
pub struct Header {
    #[bits(0..8)]
    pub data: u8,
}

#[typekin::text(len = 1..=8)]
pub struct Name(String);
"#,
};

pub(crate) const INHERITED_LINT: Case = Case {
    name: "workspace_forbids_unsafe",
    source: "pub use inherited::Port;",
};

pub(crate) static LINTS: LazyLock<Checked> = LazyLock::new(|| {
    let member = fixture_root().join(MANIFEST_LINTS.name).join("member");
    let manifest = format!(
        r#"[package]
name = "inherited"
version = "0.0.0"
edition = "2024"

[dependencies]
typekin = {{ path = "{}" }}

[lints]
workspace = true
"#,
        typekin_crate().display(),
    );
    write_if_changed(&member.join("Cargo.toml"), &manifest);
    write_if_changed(
        &member.join("src/lib.rs"),
        "#[typekin::integral(domain = 1..=1023)]
pub struct Port(u16);
",
    );
    return check(
        &MANIFEST_LINTS,
        &cases(&[
            &LOCAL_LINT,
            &INHERITED_LINT,
        ]),
    );
});

pub(crate) const WARN_LINT: Fixture = Fixture {
    name: "warn_lint",
    dependencies: r#"
[lints.rust]
unsafe_code = "warn"
"#,
    ..MANIFEST_LINTS
};

pub(crate) const WARN_DEFAULT: Case = Case {
    name: "warn_defaults_to_deny",
    source: "
#![forbid(unsafe_code)]

#[typekin::integral(domain = 1..)]
pub struct Count(u32);

#[typekin::integral(domain = ..=100)]
pub struct Percent(u8);

#[typekin::text(len = 1..=4)]
pub struct Tag(String);

#[typekin::integral(domain = 1.., friend = [Within for Count, Make for Percent])]
pub struct Total(u64);

#[typekin::ieee_float(friend = Within for Percent)]
pub struct Ratio(f32);

#[typekin::text(len = 1..=8, friend = Make for Tag)]
pub struct Label(String);
",
};

/// The key overrides the crate's lint: this type may use `unsafe`.
pub(crate) const EXPLICIT_ALLOW: Case = Case {
    name: "explicit_allow_overrides_warn",
    source: "
#[typekin::integral(domain = 1.., unsafe = allow, with = as_ref)]
pub struct Count(u32);

pub fn borrow(count: &Count) -> &u32 {
    return count.as_ref();
}
",
};

pub(crate) static WARNINGS: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &WARN_LINT,
        &cases(&[
            &WARN_DEFAULT,
            &EXPLICIT_ALLOW,
        ]),
    );
});

pub(crate) const ALLOW_LINT: Fixture = Fixture {
    name: "allow_lint",
    dependencies: r#"
[lints.rust]
unsafe_code = "allow"
"#,
    ..MANIFEST_LINTS
};

/// Every family vouches for its domain where the crate allows `unsafe`.
pub(crate) const ALLOW_DEFAULT: Case = Case {
    name: "allow_defaults_to_allow",
    source: "
use typekin::proof::{FloatKin, IntKin, TextKin};

#[typekin::integral(domain = 1..)]
pub struct Count(u32);

#[typekin::ieee_float]
pub struct Ratio(f32);

#[typekin::bitflag(repr = u8)]
pub enum Flag { A, B }

#[typekin::packed(repr = u16)]
pub struct Header {
    #[bits(0..8)]
    pub data: u8,
}

#[typekin::text(len = 1..=8)]
pub struct Name(String);

const _: () = assert!(Count::DOMAIN.is_vouched());
const _: () = assert!(Ratio::DOMAIN.is_vouched());
const _: () = assert!(FlagValue::DOMAIN.is_vouched());
const _: () = assert!(Header::DOMAIN.is_vouched());
const _: () = assert!(Name::DOMAIN.is_vouched());
",
};

/// The key overrides the crate's lint: this type stays safe.
pub(crate) const EXPLICIT_DENY: Case = Case {
    name: "explicit_deny_overrides_allow",
    source: "
#![forbid(unsafe_code)]

use typekin::proof::IntKin;

#[typekin::integral(domain = 1.., unsafe = deny)]
pub struct Count(u32);

const _: () = assert!(!Count::DOMAIN.is_vouched());
",
};

pub(crate) static ALLOWED: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &ALLOW_LINT,
        &cases(&[
            &ALLOW_DEFAULT,
            &EXPLICIT_DENY,
        ]),
    );
});

/// The same source must fail without the build switch, even after Cargo
/// has cached a successful build. There is no lint table in the manifest.
pub(crate) const SWITCH: Fixture = Fixture {
    name: "unsafe_switch",
    header: "#![forbid(unsafe_code)]",
    dependencies: r#"literal_provider = { path = "../literal_provider" }"#,
    ..MANIFEST_LINTS
};

/// Each source would vouch for its domain without the switch.
pub(crate) const SWITCH_FRIENDS: Case = Case {
    name: "explicit_allow_friends",
    source: "
#[typekin::integral(domain = 1.., unsafe = allow)]
pub struct Count(u32);

#[typekin::integral(domain = ..=100, unsafe = allow)]
pub struct Percent(u8);

#[typekin::text(len = 1..=4, unsafe = allow)]
pub struct Tag(String);

#[typekin::integral(
    domain = 1..,
    friend = [Within for Count, Make for Percent],
    unsafe = allow,
)]
pub struct Total(u64);

#[typekin::ieee_float(friend = Within for Percent, unsafe = allow)]
pub struct Ratio(f32);

#[typekin::text(len = 1..=8, friend = Make for Tag, unsafe = allow)]
pub struct Label(String);
",
};

pub(crate) const SWITCH_ALLOW: Case = Case {
    name: "explicit_allow",
    source: "
#[typekin::integral(domain = 1..=100, unsafe = allow)]
pub struct Level(u8);

#[typekin::integral(domain = 1.., unsafe = allow, with = as_ref)]
pub struct Count(u32);

#[typekin::text(len = 1..=8, unsafe = allow)]
pub struct Name(String);

#[typekin::ieee_float(unsafe = allow)]
pub struct Ratio(f64);

#[typekin::bitflag(repr = u8, unsafe = allow)]
pub enum Flag { A, B }

#[typekin::packed(repr = u16, unsafe = allow)]
pub struct Header {
    #[bits(0..8)]
    pub data: u8,
}

#[typekin::packed(repr = u16, with = non_zero)]
pub struct Present {
    #[bits(0..7)]
    pub level: Level,
}
",
};

pub(crate) const SWITCH_DEPENDENCY: Case = Case {
    name: "dependency_does_not_vouch",
    source: "
use typekin::proof::IntKin;

const _: () = assert!(
    !<literal_provider::net::Port as IntKin>::DOMAIN.is_vouched(),
);
",
};

pub(crate) fn check_switch(value: Option<&str>) -> Checked {
    LazyLock::force(&LITERAL_PROVIDER_CRATE);
    return check_with_env(
        &SWITCH,
        &cases(&[
            &SWITCH_FRIENDS,
            &SWITCH_ALLOW,
            &SWITCH_DEPENDENCY,
        ]),
        &[("TYPEKIN_NO_UNSAFE", value)],
    );
}

pub(crate) static SWITCH_ON: LazyLock<Checked> =
    LazyLock::new(|| check_switch(Some("1")));

pub(crate) const WITHIN_OTHER_CRATE_SOURCE: Case = Case {
    name: "within_accepts_a_source_from_another_crate",
    source: r#"
use literal_provider::net::Port;

#[typekin::integral(domain = 1.., friend = Within for Port)]
pub struct Positive(u16);

pub fn positive(port: Port) -> Positive {
    return Positive::of(port);
}
"#,
};

/// The negative control of `test_compile_fail_slow`'s built case: `cargo check`
/// never instantiates the generic target, so it accepts the refuted edge of
/// a friend that mentions the target's parameters.
pub(crate) const WITHIN_GENERIC_UNINSTANTIATED: Case = Case {
    name: "within_generic_target_proves_only_where_instantiated",
    source: WITHIN_GENERIC_SOURCE,
};

/// The same for a `facet` target, whose proof runs the facet crate's check.
pub(crate) const FACET_WITHIN_GENERIC_UNINSTANTIATED: Case = Case {
    name: "facet_within_generic_target_proves_only_where_instantiated",
    source: FACET_WITHIN_GENERIC_SOURCE,
};

/// `generic_const_parameter_types` is incomplete; it stays out of the
/// testing crate itself.
pub(crate) const DEPENDENT_CONST: Fixture = Fixture {
    name: "dependent_const",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "
#![feature(adt_const_params)]
#![feature(generic_const_parameter_types)]
#![feature(const_param_ty_trait)]
",
    features: &["facet"],
    dependencies: "",
};

pub(crate) const CONST_PARAMETER_TYPES: Case = Case {
    name: "const_parameter_types_keep_their_generic_scope",
    source: r#"
use core::marker::ConstParamTy_;

#[typekin::integral]
struct Tagged<T: ConstParamTy_, const VALUE: T>(u32);

const VALUE: Tagged<u8, 7> = match Tagged::try_make(9) {
    Ok(value) => value,
    Err(_) => panic!("valid generic value rejected"),
};
const _: () = assert!(VALUE.raw() == 9);
"#,
};

pub(crate) static DEPENDENT: LazyLock<Checked> = LazyLock::new(|| {
    return check(&DEPENDENT_CONST, &cases(&[&CONST_PARAMETER_TYPES]));
});
