//! `error = Name`: generated error types instead of the raw value and `()`,
//! each with a fixed message that names the type and its validation. The
//! message is static; `Display` appends the rejected value after `: ` and
//! names the function that rejects it. `message`
//! words the rejection for your users.

#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        const_unsigned_bigint_helpers,
        derive_const
    )
)]

use typekin::prelude::*;

fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && value
            .bytes()
            .all(|it| it.is_ascii_lowercase() || it == b'-');
}

fn is_short(value: &str) -> bool {
    return value.len() <= 16;
}

fn is_alphanumeric(value: &str) -> bool {
    return value.chars().all(|it| it.is_ascii_alphanumeric());
}

const fn is_multiple_of_five(value: u32) -> bool {
    return value.is_multiple_of(5);
}

#[typekin::integral(
    domain = 200..=60000,
    error = IntervalMsError,
)]
pub struct IntervalMs(u32);

#[typekin::integral(
    domain = 1..=10,
    message = "retries must be 1 to 10",
    error = RetryLimitError,
)]
pub struct RetryLimit(u8);

#[typekin::integral(
    without = konst,
    overlay = checked,
    domain = ..=1000,
    error = GaugeError,
)]
pub struct Gauge(u32);

#[typekin::text(
    without = konst,
    domain = self::is_slug(_),
    error = SlugError,
)]
pub struct Slug(String);

#[typekin::text(
    without = konst,
    domain = self::is_short(_) & self::is_alphanumeric(_),
    error = UsernameError,
)]
pub struct Username(String);

#[typekin::integral(
    domain = 1..=100 & self::is_multiple_of_five(_),
    error = StepError,
)]
pub struct Step(u32);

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

    // `message` replaces the fixed part.
    let limit = RetryLimit::try_make(50).unwrap_err();
    assert_eq!(limit.to_string(), "retries must be 1 to 10: 50");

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

    // Several functions: the error has a variant for each.
    let name = Username::try_from_str("ada§").unwrap_err();
    assert_eq!(name, UsernameError::IsAlphanumeric);
    assert_eq!(
        name.to_string(),
        "Username: value rejected by is_alphanumeric",
    );

    // A numeric error finds the check that failed when it is asked.
    let step = Step::try_make(12).unwrap_err();
    assert_eq!(step.rejected_by(), Some("is_multiple_of_five"));
    assert_eq!(
        step.to_string(),
        "Step: value rejected by is_multiple_of_five: 12",
    );

    let error = interval(10).unwrap_err();
    println!("{error}");
}
