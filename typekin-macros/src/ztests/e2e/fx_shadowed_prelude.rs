//! Typekin items of every family declared where caller items shadow the
//! names of the Rust 2024 prelude, the standard macros, and the `core`,
//! `std`, and `alloc` crates: the generated code names each of them by its
//! full path, so this file compiles only if no expansion resolves a bare
//! prelude name. The default `hide_in` module re-imports the scope with
//! `use super::*`, so the shadows reach both expansions.

use crate::*;

macro_rules! assert {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `assert!`")
    };
}

macro_rules! assert_eq {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `assert_eq!`")
    };
}

macro_rules! assert_ne {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `assert_ne!`")
    };
}

macro_rules! concat {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `concat!`")
    };
}

macro_rules! debug_assert {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `debug_assert!`")
    };
}

macro_rules! debug_assert_eq {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `debug_assert_eq!`")
    };
}

macro_rules! format {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `format!`")
    };
}

macro_rules! format_args {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `format_args!`")
    };
}

macro_rules! matches {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `matches!`")
    };
}

macro_rules! panic {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `panic!`")
    };
}

macro_rules! stringify {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `stringify!`")
    };
}

macro_rules! todo {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `todo!`")
    };
}

macro_rules! unimplemented {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `unimplemented!`")
    };
}

macro_rules! unreachable {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `unreachable!`")
    };
}

macro_rules! vec {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `vec!`")
    };
}

macro_rules! write {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `write!`")
    };
}

macro_rules! writeln {
    ($($tokens:tt)*) => {
        ::core::compile_error!("shadowed `writeln!`")
    };
}

/// Declares an item for every prelude name except `String`, which a text
/// item's field must name unqualified. Each trait has a required method, so
/// an impl of the shadow fails to compile; the derive macros are shadowed by
/// an attribute macro, which `derive` rejects, and so is `derive` itself,
/// which then rejects a bare derive's list. Caller items here derive by
/// full path; a `#[derive(Default)]` below a typekin attribute is consumed
/// before it resolves.
macro_rules! shadow_prelude_except_string {
    () => {
        mod alloc {}
        mod core {}
        mod std {}

        struct Box;
        struct Err;
        struct None;
        struct Ok;
        struct Option;
        struct Result;
        struct Some;
        struct Vec;

        trait AsMut {
            fn shadowed(&self);
        }
        trait AsRef {
            fn shadowed(&self);
        }
        trait AsyncFn {
            fn shadowed(&self);
        }
        trait AsyncFnMut {
            fn shadowed(&self);
        }
        trait AsyncFnOnce {
            fn shadowed(&self);
        }
        trait Clone {
            fn shadowed(&self);
        }
        trait Copy {
            fn shadowed(&self);
        }
        trait Default {
            fn shadowed(&self);
        }
        trait DoubleEndedIterator {
            fn shadowed(&self);
        }
        trait Drop {
            fn shadowed(&self);
        }
        trait Eq {
            fn shadowed(&self);
        }
        trait ExactSizeIterator {
            fn shadowed(&self);
        }
        trait Extend {
            fn shadowed(&self);
        }
        trait Fn {
            fn shadowed(&self);
        }
        trait FnMut {
            fn shadowed(&self);
        }
        trait FnOnce {
            fn shadowed(&self);
        }
        trait From {
            fn shadowed(&self);
        }
        trait FromIterator {
            fn shadowed(&self);
        }
        trait Future {
            fn shadowed(&self);
        }
        trait Into {
            fn shadowed(&self);
        }
        trait IntoFuture {
            fn shadowed(&self);
        }
        trait IntoIterator {
            fn shadowed(&self);
        }
        trait Iterator {
            fn shadowed(&self);
        }
        trait Ord {
            fn shadowed(&self);
        }
        trait PartialEq {
            fn shadowed(&self);
        }
        trait PartialOrd {
            fn shadowed(&self);
        }
        trait Send {
            fn shadowed(&self);
        }
        trait Sized {
            fn shadowed(&self);
        }
        trait Sync {
            fn shadowed(&self);
        }
        trait ToOwned {
            fn shadowed(&self);
        }
        trait ToString {
            fn shadowed(&self);
        }
        trait TryFrom {
            fn shadowed(&self);
        }
        trait TryInto {
            fn shadowed(&self);
        }
        trait Unpin {
            fn shadowed(&self);
        }

        use ::typekin::{
            integral as Clone,
            integral as derive,
            integral as Copy,
            integral as Debug,
            integral as Default,
            integral as Eq,
            integral as Hash,
            integral as Ord,
            integral as PartialEq,
            integral as PartialOrd,
        };

        fn align_of() {}
        fn align_of_val() {}
        fn drop() {}
        fn size_of() {}
        fn size_of_val() {}
    };
}

macro_rules! shadow_prelude {
    () => {
        shadow_prelude_except_string!();

        struct String;
    };
}

/// Integral, float, bitflag, packed, friends, and tree items.
pub(crate) mod shadowed {
    shadow_prelude!();

    #[typekin::integral(domain = ..=100)]
    pub(crate) struct Percent(u8);

    #[typekin::integral(domain = 1..=10)]
    pub(crate) struct Small(u8);

    #[::core::prelude::v1::derive(::core::clone::Clone, ::core::marker::Copy)]
    pub(crate) struct Source(pub(crate) u16);

    pub(crate) const fn source_raw(source: Source) -> u16 {
        return source.0;
    }

    #[typekin::integral(
        domain = ..=1000,
        error = ScoreError,
        with = [serde, display, checked_all, fmt_binary, fmt_hex_lower],
        friend = [
            _(Percent) -> Within,
            typekin _(Small) -> Make,
            self(u16) -> [Math, Rel],
            source_raw(Source) -> [Math, Rel],
        ],
    )]
    pub(crate) struct Score(u16);

    #[typekin::integral(
        konst = none,
        panic_at = nothing,
        domain = ..=1000,
        error = GaugeError,
        with = serde,
        friend = _(Percent) -> Within,
    )]
    pub(crate) struct Gauge(u16);

    #[typekin::integral(konst = nightly, with = range)]
    #[derive(Default)]
    pub(crate) struct Nightly(u32);

    pub(crate) const fn is_even(raw: u8) -> bool {
        return raw % 2 == 0;
    }

    #[typekin::integral(valid = is_even, with = default_or_panic)]
    pub(crate) struct Even(u8);

    #[typekin::integral(
        domain = -100..=100,
        enforcement = strict,
        unsafe_code = deny,
    )]
    pub(crate) struct Offset(i16);

    #[typekin::integral(domain = 1..=200, storage = narrow)]
    pub(crate) struct Narrowed(u32);

    #[typekin::integral(konst = none, hide_in = none, panic_at = arithmetic)]
    pub(crate) struct Visible(i32);

    #[typekin::integral(
        konst = none,
        panic_at = overflow,
        domain = -1000..=1000,
        with = map,
    )]
    pub(crate) struct Total(i32);

    #[typekin::integral(domain = ..=100, prove = [math_div, math_rem])]
    pub(crate) struct Enumerated(u32);

    pub(crate) const FIVE: Score = score!(5);

    #[typekin::integral(konst = none, hide_in = custom_hidden)]
    pub(crate) struct Renamed(u8);

    #[typekin::tree(
        pub(crate) Direction {
            type Rev = In <-> Out,
        },
    )]
    trait MakerSeal {}

    #[typekin::integral(
        konst = none,
        profile = [circular, point],
        produce = Self::into_offset(_) -> SeqOffset<D>,
        facet = circular {
            with = [math_add, assign_add],
            friend = Self::offset_raw(SeqOffset<D>) -> Math,
            produce = Self,
        },
    )]
    pub(crate) struct SeqPoint<D: Direction>(u32);

    impl<D: Direction> SeqPoint<D> {
        fn into_offset(difference: u32) -> SeqOffset<D> {
            return SeqOffset::make(difference as i32);
        }

        fn offset_raw(offset: SeqOffset<D>) -> u32 {
            return offset.raw() as u32;
        }
    }

    #[typekin::delta(konst = none)]
    pub(crate) struct SeqOffset<D: Direction>(i32);

    #[typekin::integral(
        tree = Unit {
            Byte,
            Word,
        },
        domain = 1..,
    )]
    pub(crate) struct Packet<U: Unit>(u32);

    pub(crate) const FIRST_PACKET: Packet<Byte> = packet!(const 1);

    #[typekin::counter(domain = 1..=3)]
    pub(crate) struct Retry(u8);

    #[typekin::counter(panic_at = nothing, domain = ..=3)]
    pub(crate) struct Attempt(u8);

    #[typekin::limit(domain = 1..=65535)]
    pub(crate) struct PayloadLimit(usize);

    #[typekin::point(konst = none, produce = i64)]
    pub(crate) struct Instant(i64);

    #[typekin::nominal(with = display)]
    pub(crate) struct Port(u16);

    #[typekin::sequential(konst = none, domain = ..=200)]
    pub(crate) struct Step(u8);

    #[typekin::wrapping(konst = none, domain = 1..)]
    pub(crate) struct Serial(u32);

    #[typekin::integral(konst = none, with = core_ascii)]
    pub(crate) struct Ascii(u8);

    #[typekin::float(domain = 0.0..=1.0, with = [display, serde])]
    pub(crate) struct Ratio(f64);

    #[typekin::float(
        konst = none,
        panic_at = nothing,
        domain = !is_nan,
        error = MetersError,
        friend = _(u16) -> Math,
    )]
    pub(crate) struct Meters(f32);

    #[typekin::point(konst = none, produce = f64)]
    pub(crate) struct Position(f64);

    #[typekin::bitflag(
        repr = u8,
        serde = auto,
        with = display,
        friend = self(u8) -> Bit,
        tree = FlagState {
            Enabled,
            Disabled,
        },
        integral = [
            domain = ..=0b111,
            error = AccessError,
            friend = self(u8) -> [Math, Rel],
        ],
    )]
    pub(crate) enum Access {
        Read = 0b001,
        Write = 0b010,
        Execute = 0b100,
    }

    #[typekin::bitflag(repr = u8, serde = name)]
    pub(crate) enum Named {
        Low = 1,
        High = 2,
    }

    #[typekin::bitflag(repr = u16, konst = nightly, hide_in = none)]
    pub(crate) enum Mode {
        Fast = 1,
        Safe = 2,
    }

    #[typekin::packed(repr = u16, with = [ord, serde])]
    pub(crate) struct Inner {
        #[bits(0..4)]
        pub(crate) small: Small,
        #[bits(4..12)]
        pub(crate) byte: i8,
        #[bit(15)]
        pub(crate) flag: bool,
    }

    #[typekin::packed(repr = u32, with = non_zero, error = HeaderError)]
    pub(crate) struct Header {
        #[bits(16..32)]
        pub(crate) inner: Inner,
        #[bits(0..3)]
        pub(crate) access: AccessValue,
        #[bits(3..7)]
        pub(crate) small: Small,
        #[bits(8..16)]
        pub(crate) percent: Percent,
    }

    #[::core::prelude::v1::derive(::core::clone::Clone, ::core::marker::Copy)]
    pub(crate) struct Reader(pub(crate) u16);

    pub(crate) fn reader_parts(reader: Reader) -> (u32, u8) {
        return (::core::primitive::u32::from(reader.0), 1);
    }

    pub(crate) fn document_parts(document: Document) -> (u32, u8) {
        return (document.id, document.access);
    }

    #[typekin::friends(
        relation = (u32, u8),
        friend = [
            document_parts(Self) -> [],
            reader_parts(Reader) -> [Make, Inspector],
        ],
        scope = document_protocol,
    )]
    #[::core::prelude::v1::derive(::core::clone::Clone, ::core::marker::Copy)]
    pub(crate) struct Document {
        pub(crate) id: u32,
        pub(crate) access: u8,
    }

    #[typekin::friends(
        relation = (u32, u8),
        scope = declared_protocol,
        extra_caps = [Declared],
    )]
    pub(crate) struct DeclaredProtocol;

    impl DeclaredProtocol {
        fn of_parts(_: (u32, u8)) -> Self {
            return Self;
        }
    }

    impl Document {
        fn of_parts(parts: (u32, u8)) -> Self {
            return Self {
                id: parts.0,
                access: parts.1,
            };
        }
    }
}

/// Text items: their field names `String` unqualified, so this scope
/// shadows everything else.
pub(crate) mod shadowed_text {
    shadow_prelude_except_string!();

    pub(crate) fn is_slug(value: &str) -> bool {
        return !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'-');
    }

    pub(crate) struct Headline(pub(crate) &'static str);

    pub(crate) fn headline_tag(headline: Headline) -> String {
        return headline.0.to_ascii_lowercase();
    }

    #[typekin::text(
        domain = {"draft", "published"},
        with = serde,
        tree = TextState {
            Checked,
            Unchecked,
        },
        friend = headline_tag(Headline) -> Make,
    )]
    pub(crate) struct Tag(String);

    #[typekin::text(
        valid = is_slug,
        error = SlugError,
        enforcement = strict,
        with = [serde, default_or_panic],
        friend = typekin _(Tag) -> Make,
    )]
    pub(crate) struct Slug(String);

    #[typekin::text(domain = {"", "draft", "published"}, friend = typekin _(Tag) -> Make)]
    #[derive(Default)]
    pub(crate) struct Note(String);

    pub(crate) const fn is_short(value: &str) -> bool {
        return value.len() < 4;
    }

    #[typekin::text(
        valid = is_short,
        with = [default_or_panic, konst_default],
    )]
    pub(crate) struct Short(String);

    #[typekin::text(konst = nightly, hide_in = none)]
    #[derive(Default)]
    pub(crate) struct Plain(String);

    #[typekin::text(enforcement = lax, valid = is_slug)]
    pub(crate) struct LaxSlug(String);

    #[typekin::text(std = false, valid = is_slug, with = serde)]
    pub(crate) struct AllocSlug(String);
}
