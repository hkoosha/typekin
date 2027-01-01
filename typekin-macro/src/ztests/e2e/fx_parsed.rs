use core::fmt::{
    Display,
    Formatter,
};
use core::str::FromStr;

use crate::*;

pub(crate) fn nonzero_port(value: &str) -> bool {
    return !value.ends_with(":0");
}

/// A socket address with a non-zero port.
#[typekin::text(
    without = konst,
    parsed = std::net::SocketAddr,
    domain = self::nonzero_port(_),
    error = BindAddressError,
    overlay = serde,
    friend = Make for Endpoint,
)]
pub(crate) struct BindAddress(String);

/// A source for `BindAddress`: no literal domain or declarative constraint,
/// so its construction always validates.
#[typekin::text(len = 1..)]
pub(crate) struct Endpoint(String);

/// `parsed` under the default `konst`: on stable a `String` text's `try_make`
/// is not const, so it can parse.
#[cfg(not(feature = "nightly"))]
#[typekin::text(parsed = u8)]
pub(crate) struct DefaultKonst(String);

/// `parsed` with the default `error = ()`, beside declarative constraints.
#[typekin::text(without = konst, parsed = u8, len = 1..=3, chars = ascii_digit, overlay = serde)]
pub(crate) struct Octet(String);

#[typekin::text(without = konst, parsed = u16)]
pub(crate) struct Port(&'static str);

/// The error of `Even`'s `FromStr`, without `Debug`.
pub(crate) struct NotEven;

impl Display for NotEven {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> core::fmt::Result {
        return formatter.write_str("odd or no number");
    }
}

/// A number that parses only when even.
pub(crate) struct Even(pub(crate) u32);

impl FromStr for Even {
    type Err = NotEven;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        return match text.parse::<u32>() {
            Ok(value) if value % 2 == 0 => Ok(Self(value)),
            _ => Err(NotEven),
        };
    }
}

/// A `FromStr` error without `Debug` and an article for a vowel.
#[typekin::text(without = konst, parsed = Even, error = EvenTextError)]
pub(crate) struct EvenText(String);

/// `parsed` with `overlay = default_or_panic`: `""` does not parse.
#[typekin::text(without = konst, parsed = u8, overlay = default_or_panic)]
pub(crate) struct Count(String);
