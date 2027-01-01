use self::net::{
    Port,
    port,
};
use crate::*;

pub mod net {
    #[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
    pub struct Port(u16);

    #[typekin::integral(domain = -5..=5)]
    pub struct Offset(i8);

    #[typekin::integral(domain = ..=100, lit_path = crate::fx_lit::net::Percent)]
    pub struct Percent(u8);
}

pub mod other {
    #[typekin::integral(domain = 1..)]
    pub struct Port(u16);
}

/// A `pub` `Listener` and its literal macro, exported by `path`: each
/// invocation declares a same-named type at one source location, so
/// `lit_path` tells their macros apart.
macro_rules! declare_listener {
    ($path:path) => {
        #[typekin::integral(domain = 1.., lit_path = $path)]
        pub struct Listener(u16);
    };
}

pub mod primary {
    declare_listener!(crate::fx_lit::primary::Listener);
}

pub mod secondary {
    declare_listener!(crate::fx_lit::secondary::Listener);
}

#[typekin::integral(domain = 1.., lit_name = line_no)]
pub struct Line(u32);

#[typekin::integral(domain = 1..=5)]
struct Grade(u8);

/// Builds a `Grade` through its literal macro's path; `Grade` is private, so
/// only this module can name either.
pub(crate) fn grade_by_path() -> u8 {
    return self::grade!(3).raw();
}

#[typekin::integral(with = lit_macro)]
pub struct Count(u16);

// Each `macro_rules!` below takes its type's literal macro name, which fails to
// compile if typekin also generated that macro.
#[typekin::integral]
pub struct Plain(u16);

macro_rules! plain {
    () => {
        "caller's plain!"
    };
}

pub(crate) use plain;

#[typekin::integral(domain = 1.., without = lit_macro)]
pub struct Unlisted(u16);

macro_rules! unlisted {
    () => {
        "caller's unlisted!"
    };
}

pub(crate) use unlisted;

#[typekin::integral(domain = 1.., konst = false)]
pub struct Runtime(u16);

macro_rules! runtime {
    () => {
        "caller's runtime!"
    };
}

pub(crate) use runtime;

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub struct Unit(f64);

#[typekin::circular(domain = 1..)]
pub struct Sequence(u32);

#[typekin::bitflag(repr = u8, integral = [domain = ..=3])]
pub enum Access {
    Read = 0b01,
    Write = 0b10,
}

#[typekin::integral(
    tree = Direction {
        In,
        Out,
    },
    domain = 1..,
)]
pub struct Tagged<D: Direction>(u32);

#[typekin::integral(domain = 1..)]
pub struct Labeled<'a, T: ?Sized = (), const SPACE: u8 = 7>(u32)
where
    T: 'a;

pub mod placed {
    /// A generic type whose literal names it by `lit_path`.
    #[typekin::integral(
        domain = 1..,
        lit_path = crate::fx_lit::placed::Spaced,
    )]
    pub struct Spaced<'a, T: ?Sized = (), const GAP: u8 = 7>(u32)
    where
        T: 'a;
}

pub(crate) fn inferred<D: Direction>() -> Tagged<D> {
    return tagged!(const 3);
}

pub(crate) fn explicit_inline<D: Direction>() -> Tagged<D> {
    return tagged!(const [D]: 4);
}

pub(crate) fn other_port() -> other::Port {
    use other::{
        Port,
        port,
    };

    return port!(8080);
}

pub(crate) const HTTPS: Port = port!(443);

// -------------------------------------------------------------------------
// Text

pub mod chips {
    #[typekin::text(len = 1..=8, chars = ascii_lowercase)]
    pub struct ChipName(String);

    #[typekin::text(domain = {"tcp", "udp"}, lit_path = crate::fx_lit::chips::Proto)]
    pub struct Proto(String);
}

pub(crate) const fn even_len(value: &str) -> bool {
    return value.len() % 2 == 0;
}

/// Rejects a space.
pub(crate) const fn no_space(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b' ' {
            return false;
        }
        index += 1;
    }
    return true;
}

#[typekin::text(domain = self::even_len(_), with = lit_macro)]
pub struct EvenText(String);

#[typekin::text(domain = self::no_space(_), with = lit_macro)]
pub struct Word(String);

#[typekin::text(domain = {"on", "off"}, lit_name = switch_state)]
pub struct Switch(String);

#[typekin::text(std = false, len = 1..=4)]
pub struct Short(String);

#[typekin::text(with = lit_macro)]
pub struct Note(String);

// Each `macro_rules!` below takes its text type's literal macro name, which
// fails to compile if typekin also generated that macro.
#[typekin::text(domain = self::even_len(_))]
pub struct EvenRuntime(String);

macro_rules! even_runtime {
    () => {
        "caller's even_runtime!"
    };
}

pub(crate) use even_runtime;

#[typekin::text(len = 1.., without = lit_macro)]
pub struct UnlistedText(String);

macro_rules! unlisted_text {
    () => {
        "caller's unlisted_text!"
    };
}

pub(crate) use unlisted_text;

#[typekin::text(len = 1.., konst = false)]
pub struct RuntimeText(String);

macro_rules! runtime_text {
    () => {
        "caller's runtime_text!"
    };
}

pub(crate) use runtime_text;

#[cfg(not(feature = "nightly"))]
#[typekin::text(parsed = u8)]
pub struct ParsedText(String);

#[cfg(not(feature = "nightly"))]
macro_rules! parsed_text {
    () => {
        "caller's parsed_text!"
    };
}

#[cfg(not(feature = "nightly"))]
pub(crate) use parsed_text;

#[typekin::text]
pub struct PlainText(String);

macro_rules! plain_text {
    () => {
        "caller's plain_text!"
    };
}

pub(crate) use plain_text;
