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

pub(crate) static ALLOC_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &ALLOC,
        &cases(&[
            &TEXT,
            &TEXT_ERROR,
            &TEXT_CONSTRAINTS,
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

pub(crate) static STABLE_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    return check(
        &STABLE,
        &cases(&[
            &GENERIC,
            &BYTES,
            &DURATION,
        ]),
    );
});
