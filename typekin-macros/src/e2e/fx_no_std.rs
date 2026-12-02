use std::sync::LazyLock;

use crate::*;

// -------------------------------------------------------------------------
// core only

pub(crate) const CORE: Fixture = Fixture {
    name: "no_std_core",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "
#![no_std]
#![feature(core_float_math)]
",
    features: &[],
    dependencies: "",
};

pub(crate) const INTEGRAL: Case = Case {
    name: "integral_compiles_for_a_no_std_consumer",
    source: r#"
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(valid = is_even)]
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
#[typekin::float(konst = none)]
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
#[typekin::float(domain = 0.0..=core::f64::consts::TAU)]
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
#[typekin::float(
    konst = none,
    math = nightly,
    domain = floor in {0.0},
    without = domain_consts,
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

#[typekin::integral(konst = none, panic_at = nothing, error = CountError)]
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
    friend = [_(Level) -> Rescale, _(u128) -> Rescale],
)]
pub struct Percent(u8);

#[typekin::float(domain = 0.0..=1.0)]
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

pub(crate) static CORE_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &CORE,
        &cases(&[
            &INTEGRAL,
            &BITFLAG,
            &FLOAT,
            &VALIDATED_FLOAT,
            &FLOAT_POINT,
            &NIGHTLY_MATH_FLOAT,
            &ERROR_TYPES,
            &RESCALE_AND_CLAMPING,
        ]),
    );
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
    features: &["rt_alloc"],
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

#[typekin::text(std = false, valid = is_slug)]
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
    friend = typekin _(Short) -> Make,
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
/// runtime's `alloc` and without its `std`.
pub(crate) const RUNTIME_TEXT: Case = Case {
    name: "runtime_text_traits_compile_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::string::String;
use typekin::rt::prelude::*;

#[typekin::text(std = false, len = 1..=8, with = rt)]
pub struct Tag(String);

pub fn tagged(tag: Tag) -> Result<Tag, ()> {
    return tag.try_push('!');
}

pub fn length(tag: &Tag) -> usize {
    return tag.len();
}
"#,
};

/// `Box<str>`, `Arc<str>`, and `&'static str` text over `alloc` (ADR 0056),
/// a `typekin` friend across owners, and the runtime's `Text` over each.
pub(crate) const TEXT_OWNERS: Case = Case {
    name: "text_owners_compile_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::boxed::Box;
use alloc::sync::Arc;
use typekin::rt::Text;

#[typekin::text(std = false, len = 1..=8, chars = ascii_lowercase, with = rt)]
pub struct Code(&'static str);

#[typekin::text(std = false, len = 1..=8, friend = typekin _(Code) -> Make, with = rt)]
pub struct BoxCode(Box<str>);

#[typekin::text(std = false, domain = {"tcp", "udp"}, error = ProtoError, with = rt)]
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
            &RUNTIME_TEXT,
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
    features: &[],
    dependencies: r#"serde = { version = "1", default-features = false, features = ["alloc"] }"#,
};

pub(crate) const SERDE_TYPES: Case = Case {
    name: "serde_compiles_for_a_no_std_alloc_consumer",
    source: r#"
use alloc::string::String;

const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(valid = is_even, with = serde)]
pub struct Even(u8);

#[typekin::text(std = false, with = serde)]
pub struct Text(String);

#[typekin::bitflag(
    repr = u8,
    with = [serde, serde_with_name],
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
        "rt",
        "rt_serde",
    ],
    dependencies: r#"serde = { version = "1", default-features = false }"#,
};

pub(crate) const GENERIC: Case = Case {
    name: "generic_integrals_compile_in_no_std_on_stable",
    source: r#"
#[typekin::integral(
    profile = wrapping {},
    with = [serde, math_xor],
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

pub(crate) const BYTES: Case = Case {
    name: "bytes_compile_in_no_std_without_alloc_on_stable",
    source: r#"
const fn not_zero(bytes: &[u8; 6]) -> bool {
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != 0 {
            return true;
        }
        index += 1;
    }
    return false;
}

#[typekin::bytes(
    fmt = hex_upper,
    valid = not_zero,
    error = MacError,
    with = [display, from_str, serde],
)]
pub struct Mac([u8; 6]);

pub const fn build_mac(bytes: [u8; 6]) -> Result<Mac, MacError> {
    return Mac::try_from_bytes(bytes);
}

pub fn parse_mac(text: &str) -> Result<Mac, MacParseError> {
    return text.parse();
}

pub fn write_mac(mac: Mac, out: &mut dyn core::fmt::Write) -> core::fmt::Result {
    return write!(out, "{mac} {mac:?}");
}

pub fn as_error(error: &MacError) -> &dyn core::error::Error {
    return error;
}
"#,
};

pub(crate) const DURATION: Case = Case {
    name: "duration_compiles_in_no_std_on_stable",
    source: r#"
use core::time::Duration;

#[typekin::duration(
    unit = millis,
    domain = 1..=300_000,
    error = TimeoutError,
    with = [serde, from_str, display, math_add, math_div],
    friend = _(Duration) -> [Make, Rel],
)]
pub struct Timeout(Duration);

pub const QUICK: Timeout = timeout!(250);

pub fn build_timeout(value: Duration) -> Result<Timeout, TimeoutError> {
    return Timeout::try_make(value);
}

pub fn count_timeout(count: u64) -> Result<Timeout, TimeoutCountError> {
    return Timeout::try_from_count(count);
}

pub fn parse_timeout(value: &str) -> Result<Timeout, TimeoutParseError> {
    return value.parse();
}

pub fn double(value: Timeout) -> Option<Timeout> {
    return value.checked_add(value);
}

pub fn longer(value: Timeout, than: Duration) -> bool {
    return value > than;
}

pub struct Settings {
    pub timeout: Duration,
    pub retry: Option<Duration>,
}

impl serde::Serialize for Settings {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct as _;

        struct Plain<'a>(&'a Duration);
        impl serde::Serialize for Plain<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                return timeout_serde::serialize(self.0, serializer);
            }
        }
        struct Maybe<'a>(&'a Option<Duration>);
        impl serde::Serialize for Maybe<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                return timeout_serde::option::serialize(self.0, serializer);
            }
        }

        let mut fields = serializer.serialize_struct("Settings", 2)?;
        fields.serialize_field("timeout", &Plain(&self.timeout))?;
        fields.serialize_field("retry", &Maybe(&self.retry))?;
        return fields.end();
    }
}

pub fn read_timeout<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: serde::Deserializer<'de>,
{
    return timeout_serde::deserialize(deserializer);
}

pub fn read_retry<'de, D>(deserializer: D) -> Result<Option<Duration>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    return timeout_serde::option::deserialize(deserializer);
}
"#,
};

/// The runtime traits on stable: plain impls, in a `no_std` crate.
pub(crate) const RUNTIME: Case = Case {
    name: "runtime_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::rt::{Construct, Typekin};

#[typekin::integral(domain = 1..=1023, with = rt)]
pub struct Port(u16);

#[typekin::integral(with = rt)]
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
pub(crate) const RUNTIME_PRIMITIVES: Case = Case {
    name: "runtime_primitives_compile_in_no_std_on_stable",
    source: r#"
use typekin::rt::num::{Int, TryIntoPrim, UnsignedIntNonConst};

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

/// The integer wrapper traits on stable, in a `no_std` crate: the forwards,
/// the conversions, the counter, and the proof engines come from the
/// runtime.
pub(crate) const RUNTIME_INT: Case = Case {
    name: "runtime_integer_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::rt::prelude::*;

#[typekin::integral(domain = 1..=1000, with = rt)]
pub struct Load(u16);

#[typekin::integral(domain = 97..=122, with = [rt, core_ascii])]
pub struct Lower(u8);

#[typekin::counter(domain = 1.., with = rt)]
pub struct Ticket(u32);

#[typekin::integral(domain = ..=1000, with = rt, friend = _(Load) -> Within)]
pub struct Wide(u32);

#[typekin::integral(domain = ..=1000, with = rt, friend = _(Lower) -> Rescale)]
pub struct Scaled(u16);

pub fn ones<T: CoreInt>(it: T) -> u32 {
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

/// The float wrapper traits on stable, in a `no_std` crate without the
/// runtime's `std`: `core_float` and the conversions, no float math.
pub(crate) const RUNTIME_FLOAT: Case = Case {
    name: "runtime_float_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::rt::prelude::*;

#[typekin::float(domain = 0.0..=1.0, with = rt)]
pub struct Ratio(f64);

#[typekin::float(with = rt)]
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

pub const DIGITS: u32 = Ratio::MANTISSA_DIGITS;
"#,
};

/// `UnitDuration` and `HexBytes` on stable, in a `no_std` crate without
/// the runtime's `alloc`: neither needs it.
pub(crate) const RUNTIME_DURATION_BYTES: Case = Case {
    name: "runtime_duration_and_bytes_traits_compile_in_no_std_on_stable",
    source: r#"
use core::time::Duration;

use typekin::rt::prelude::*;

#[typekin::duration(unit = millis, domain = 1..=1000, with = rt)]
pub struct Timeout(Duration);

#[typekin::bytes(with = [rt, display, from_str])]
pub struct Uid([u8; 4]);

pub fn doubled(timeout: Timeout) -> Option<Timeout> {
    return timeout.checked_mul(2);
}

pub fn digits(uid: Uid) -> [u8; 8] {
    return Uid::encode(&uid.to_bytes());
}
"#,
};

/// `FlagEnum` and `FlagSet` on stable, in a `no_std` crate: the text
/// grammar and the iterators come from the runtime.
pub(crate) const RUNTIME_BITFLAG: Case = Case {
    name: "runtime_bitflag_traits_compile_in_no_std_on_stable",
    source: r#"
use typekin::rt::prelude::*;

#[typekin::bitflag(with = [rt, display], integral = [with = from_str])]
#[repr(u8)]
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

/// `rt::serde` on stable, in a `no_std` crate without `alloc`: the Serde
/// impls of an integer, bytes, a duration, and a bitflag forward to it.
pub(crate) const RUNTIME_SERDE: Case = Case {
    name: "runtime_serde_helpers_compile_in_no_std_on_stable",
    source: r#"
use core::time::Duration;

#[typekin::integral(domain = 1..=1023, with = [rt, serde])]
pub struct Port(u16);

#[typekin::bytes(with = [rt, serde])]
pub struct Uid([u8; 4]);

#[typekin::duration(unit = secs, domain = 1..=60, with = [rt, serde])]
pub struct Window(Duration);

#[typekin::bitflag(with = [rt, serde])]
#[repr(u8)]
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
            &BYTES,
            &DURATION,
            &RUNTIME,
            &RUNTIME_PRIMITIVES,
            &RUNTIME_INT,
            &RUNTIME_FLOAT,
            &RUNTIME_DURATION_BYTES,
            &RUNTIME_BITFLAG,
            &RUNTIME_SERDE,
        ]),
    );
});
