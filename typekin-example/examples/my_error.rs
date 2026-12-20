//! `error = Name`: generated error types instead of the raw value and `()`,
//! each with a fixed message that names the type and its validation. The
//! message is static; `Display` appends the rejected value, or a callback's
//! reason, after `: `. `noun` words the messages for your users.

use std::fmt;

use typekin::prelude::*;

fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && value
            .bytes()
            .all(|it| it.is_ascii_lowercase() || it == b'-');
}

/// Why `check_user_name` rejected a name.
pub struct NameReason(char);

impl fmt::Display for NameReason {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "contains {}, which is not allowed", self.0);
    }
}

fn check_user_name(value: &str) -> Result<(), NameReason> {
    return match value.chars().find(|it| !it.is_ascii_alphanumeric()) {
        Some(character) => Err(NameReason(character)),
        None => Ok(()),
    };
}

#[typekin::integral(
    domain = 200..=60000,
    error = IntervalMsError,
    with = human_readable,
)]
pub struct IntervalMs(u32);

#[typekin::integral(
    with = human_readable,
    domain = 1..=10,
    noun = "retry limit",
    error = RetryLimitError,
)]
pub struct RetryLimit(u8);

#[typekin::integral(
    with = human_readable,
    konst = none,
    overlay = checked,
    domain = ..=1000,
    error = GaugeError,
)]
pub struct Gauge(u32);

#[typekin::text(valid = is_slug, error = SlugError, with = human_readable)]
pub struct Slug(String);

#[typekin::text(
    valid = check_user_name -> NameReason,
    error = UsernameError,
    with = human_readable,
)]
pub struct Username(String);

fn interval(raw: u32) -> Result<IntervalMs, Box<dyn std::error::Error>> {
    // Every generated error is a `core::error::Error`.
    return Ok(IntervalMs::try_make(raw)?);
}

fn main() {
    // The enum carries the rejected raw value, in the size of `Result<_, u32>`.
    let rejected = IntervalMs::try_make(70000);
    assert_eq!(rejected.err(), Some(IntervalMsError::Invalid(70000)));
    assert_eq!(
        IntervalMsError::Invalid(70000).message(),
        "IntervalMs: value not in 200..=60000",
    );
    assert_eq!(
        IntervalMsError::Invalid(70000).to_string(),
        "IntervalMs: value not in 200..=60000: 70000",
    );

    // `noun` replaces `RetryLimit: value`.
    let limit = RetryLimit::try_make(50).unwrap_err();
    assert_eq!(limit.to_string(), "retry limit not in 1..=10: 50");

    // `FromStr` fails with a zero-sized error, as `()` does.
    let parsed = "soon".parse::<IntervalMs>();
    assert_eq!(parsed.err(), Some(IntervalMsParseError));
    assert_eq!(
        IntervalMsParseError.message(),
        "IntervalMs: text not a u32 or value not in 200..=60000",
    );

    // Under the `checked` overlay, a missing result is `Arithmetic`.
    let full = Gauge::try_make(1000).unwrap();
    assert_eq!((full + full).err(), Some(GaugeError::Invalid(2000)));
    let quotient = full / Gauge::try_make(0).unwrap();
    assert_eq!(quotient.err(), Some(GaugeError::Arithmetic));

    // Text errors are zero-sized too; the rejected candidate is dropped.
    let slug = Slug::try_from_str("kebab-case").unwrap();
    assert_eq!(slug.try_push('!').err(), Some(SlugError));

    // A callback that names its reason: the error carries it.
    let name = Username::try_from_str("ada§").unwrap_err();
    assert_eq!(
        name.to_string(),
        "Username: value rejected by check_user_name: contains §, which is \
         not allowed",
    );

    let error = interval(10).unwrap_err();
    println!("{error}");
}
