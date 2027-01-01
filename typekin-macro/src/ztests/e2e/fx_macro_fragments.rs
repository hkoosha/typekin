//! Declarations whose types arrive as `macro_rules!` `$t:ty` fragments,
//! which rustc hands typekin wrapped in an invisible group.

use crate::*;

/// An integer-backed type over the fragment `$raw`.
macro_rules! integral_of {
    ($name:ident, $raw:ty) => {
        #[typekin::integral(domain = 1..)]
        pub(crate) struct $name($raw);
    };
}

integral_of!(Count, u32);

/// A float-backed type over the fragment `$raw`.
macro_rules! float_of {
    ($name:ident, $raw:ty) => {
        #[typekin::ieee_float(domain = 0.0..=1.0)]
        pub(crate) struct $name($raw);
    };
}

float_of!(Ratio, f64);

/// A nominal type over the fragment `$raw`.
macro_rules! nominal_of {
    ($name:ident, $raw:ty) => {
        #[typekin::nominal]
        pub(crate) struct $name($raw);
    };
}

nominal_of!(Id, u32);

/// A text-backed type owning the fragment `$owner`.
macro_rules! text_of {
    ($name:ident, $owner:ty) => {
        #[typekin::text(len = 1..)]
        pub(crate) struct $name($owner);
    };
}

text_of!(Label, String);
text_of!(StaticLabel, &'static str);
text_of!(BoxedLabel, Box<str>);

/// A text-backed type parsed as the fragment `$parsed`.
macro_rules! parsed_text_of {
    ($name:ident, $parsed:ty) => {
        #[typekin::text(without = konst, parsed = $parsed)]
        pub(crate) struct $name(String);
    };
}

parsed_text_of!(Digits, u16);

/// A packed record with fields of the fragments `$backed`, `$flag`, and
/// `$byte`.
macro_rules! packed_of {
    ($name:ident, $backed:ty, $flag:ty, $byte:ty) => {
        #[typekin::packed(repr = u16)]
        pub(crate) struct $name {
            #[bits(0..3)]
            pub(crate) level: $backed,
            #[bit(3)]
            pub(crate) flag: $flag,
            #[bits(8..16)]
            pub(crate) byte: $byte,
        }
    };
}

#[typekin::integral(domain = 1..=5)]
pub(crate) struct Level(u8);

packed_of!(Record, Level, bool, u8);

/// An integer-backed type with the fragment `$friend` as a `Make` friend.
macro_rules! befriended {
    ($name:ident, $friend:ty) => {
        #[typekin::integral(domain = 1.., friend = Make for $friend)]
        pub(crate) struct $name(u32);
    };
}

befriended!(Befriended, u16);

/// An integer-backed type whose `error` is the fragment `$error`.
macro_rules! errored {
    ($name:ident, $error:ty) => {
        #[typekin::integral(domain = 1.., error = $error)]
        pub(crate) struct $name(u32);
    };
}

errored!(Errored, ErroredError);

/// A bitflag over the fragment `$repr`.
macro_rules! bitflag_of {
    ($name:ident, $repr:ty) => {
        #[typekin::bitflag(repr = $repr)]
        pub(crate) enum $name {
            Read = 0b01,
            Write = 0b10,
        }
    };
}

bitflag_of!(Mode, u8);
