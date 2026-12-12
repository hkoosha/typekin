//! Declarations whose types arrive as `macro_rules!` `$t:ty` fragments,
//! which rustc hands typekin wrapped in an invisible group.

use core::time::Duration;

use crate::*;

/// An integral wrapper over the fragment `$raw`.
macro_rules! integral_of {
    ($name:ident, $raw:ty) => {
        #[typekin::integral(domain = 1..)]
        pub(crate) struct $name($raw);
    };
}

integral_of!(Count, u32);

/// A float wrapper over the fragment `$raw`.
macro_rules! float_of {
    ($name:ident, $raw:ty) => {
        #[typekin::float(domain = 0.0..=1.0)]
        pub(crate) struct $name($raw);
    };
}

float_of!(Ratio, f64);

/// A text wrapper owning the fragment `$owner`.
macro_rules! text_of {
    ($name:ident, $owner:ty) => {
        #[typekin::text(len = 1..)]
        pub(crate) struct $name($owner);
    };
}

text_of!(Label, String);
text_of!(StaticLabel, &'static str);
text_of!(BoxedLabel, Box<str>);

/// A text wrapper parsed as the fragment `$parsed`.
macro_rules! parsed_text_of {
    ($name:ident, $parsed:ty) => {
        #[typekin::text(parsed = $parsed)]
        pub(crate) struct $name(String);
    };
}

parsed_text_of!(Digits, u16);

/// Bytes over the fragment `$array`.
macro_rules! bytes_of {
    ($name:ident, $array:ty) => {
        #[typekin::bytes(fmt = hex_lower)]
        pub(crate) struct $name($array);
    };
}

bytes_of!(Tag4, [u8; 4]);

/// A duration over the fragment `$duration`.
macro_rules! duration_of {
    ($name:ident, $duration:ty) => {
        #[typekin::duration(unit = secs)]
        pub(crate) struct $name($duration);
    };
}

duration_of!(Seconds, Duration);

/// A packed record with fields of the fragments `$wrapper`, `$flag`, and
/// `$byte`.
macro_rules! packed_of {
    ($name:ident, $wrapper:ty, $flag:ty, $byte:ty) => {
        #[typekin::packed(repr = u16)]
        pub(crate) struct $name {
            #[bits(0..3)]
            pub(crate) level: $wrapper,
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

/// An integral wrapper with the fragment `$friend` as a `Make` friend.
macro_rules! befriended {
    ($name:ident, $friend:ty) => {
        #[typekin::integral(domain = 1.., friend = _($friend) -> Make)]
        pub(crate) struct $name(u32);
    };
}

befriended!(Befriended, u16);

/// An integral wrapper whose `error` is the fragment `$error`.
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
