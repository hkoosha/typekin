//! Declarations whose names meet the names typekin generates: wrappers
//! named like a generic parameter, a protocol trait, or a private helper;
//! callbacks named like a local; lowercase constants, statics, and unit
//! structs, and a primitive's alias, in scope, also where literal macros are
//! declared and called and beside the proof engines of `Within` and
//! `Rescale` targets; and an `error = Name` named like a generic parameter or
//! a protocol trait. Each row's module holds one declaration per family, and
//! compiling is its main assertion.

#![allow(non_camel_case_types, non_upper_case_globals)]

/// Wrappers named `T`.
pub(crate) mod wrapper_t {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct T(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct T(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct T(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct T(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct T(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum T {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct T([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct T(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct T(Duration);
    }
}

/// Wrappers named `I`.
pub(crate) mod wrapper_i {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct I(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct I(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct I(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct I(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct I(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum I {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct I([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct I(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct I(Duration);
    }
}

/// Wrappers named `E`.
pub(crate) mod wrapper_e {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct E(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct E(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct E(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct E(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct E(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum E {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct E([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct E(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct E(Duration);
    }
}

/// Wrappers named `A`.
pub(crate) mod wrapper_a {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct A(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct A(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct A(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct A(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct A(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum A {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct A([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct A(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct A(Duration);
    }
}

/// Wrappers named `Bit`.
pub(crate) mod wrapper_bit {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Bit(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Bit(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Bit(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Bit(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct Bit(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Bit {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Bit([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Bit(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Bit(Duration);
    }
}

/// Wrappers named `Make`.
pub(crate) mod wrapper_make {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Make(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Make(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Make(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Make(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct Make(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Make {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Make([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Make(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Make(Duration);
    }
}

/// Wrappers named `Math`.
pub(crate) mod wrapper_math {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Math(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Math(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Math(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Math(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct Math(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Math {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Math([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Math(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Math(Duration);
    }
}

/// Wrappers named `Rel`.
pub(crate) mod wrapper_rel {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Rel(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Rel(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Rel(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Rel(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct Rel(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Rel {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Rel([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Rel(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Rel(Duration);
    }
}

/// Wrappers named `Seal`.
pub(crate) mod wrapper_seal {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Seal(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Seal(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Seal(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Seal(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct Seal(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Seal {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Seal([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Seal(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Seal(Duration);
    }
}

/// Wrappers named `AddRhs`.
pub(crate) mod wrapper_add_rhs {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct AddRhs(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct AddRhs(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct AddRhs(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct AddRhs(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct AddRhs(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum AddRhs {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct AddRhs([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct AddRhs(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct AddRhs(Duration);
    }
}

/// Wrappers named `TextMake`.
pub(crate) mod wrapper_text_make {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct TextMake(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct TextMake(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct TextMake(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct TextMake(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct TextMake(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum TextMake {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct TextMake([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct TextMake(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct TextMake(Duration);
    }
}

/// Wrappers named `Hex`.
pub(crate) mod wrapper_hex {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Hex(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Hex(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Hex(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Hex(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct Hex(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Hex {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Hex([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Hex(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Hex(Duration);
    }
}

/// Wrappers named `Rejection`.
pub(crate) mod wrapper_rejection {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Rejection(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Rejection(u8);
    }

    pub(crate) mod float {
        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Rejection(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Rejection(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(with = serde)]
        pub(crate) struct Rejection(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Rejection {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Rejection([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Rejection(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Rejection(Duration);
    }
}

/// Callbacks named `value`.
pub(crate) mod callback_value {
    pub(crate) mod integral {
        pub(crate) const fn value(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            domain = 1..=100,
            without = domain_consts,
            valid = value, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const fn value(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            without = domain_consts,
            valid = value, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const fn value(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = value, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const fn value(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = value, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        pub(crate) const fn value(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
            integral = [valid = value],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn value(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = value,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn value(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = value,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }
}

/// Callbacks named `bits`.
pub(crate) mod callback_bits {
    pub(crate) mod integral {
        pub(crate) const fn bits(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            domain = 1..=100,
            without = domain_consts,
            valid = bits, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const fn bits(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            without = domain_consts,
            valid = bits, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const fn bits(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = bits, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const fn bits(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = bits, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        pub(crate) const fn bits(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
            integral = [valid = bits],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn bits(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = bits,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn bits(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = bits,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }
}

/// Callbacks named `encode`.
pub(crate) mod callback_encode {
    pub(crate) mod integral {
        pub(crate) const fn encode(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            domain = 1..=100,
            without = domain_consts,
            valid = encode, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const fn encode(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            without = domain_consts,
            valid = encode, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const fn encode(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = encode, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const fn encode(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = encode, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        pub(crate) const fn encode(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
            integral = [valid = encode],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn encode(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = encode,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn encode(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = encode,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }
}

/// Callbacks named `decode`.
pub(crate) mod callback_decode {
    pub(crate) mod integral {
        pub(crate) const fn decode(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            domain = 1..=100,
            without = domain_consts,
            valid = decode, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const fn decode(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            without = domain_consts,
            valid = decode, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const fn decode(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = decode, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const fn decode(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = decode, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        pub(crate) const fn decode(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
            integral = [valid = decode],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn decode(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = decode,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn decode(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = decode,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }
}

/// Callbacks named `admit`.
pub(crate) mod callback_admit {
    pub(crate) mod integral {
        pub(crate) const fn admit(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            domain = 1..=100,
            without = domain_consts,
            valid = admit, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const fn admit(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            without = domain_consts,
            valid = admit, with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const fn admit(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = admit, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const fn admit(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            without = domain_consts,
            valid = admit, with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        pub(crate) const fn admit(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
            integral = [valid = admit],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn admit(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = admit,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn admit(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = admit,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }
}

/// `const raw` in scope.
pub(crate) mod const_raw {
    pub(crate) mod integral {
        pub(crate) const raw: u8 = 3;

        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const raw: u8 = 3;

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const raw: u8 = 3;

        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const raw: u8 = 3;

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) const raw: u8 = 3;

        #[typekin::nominal(with = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) const raw: u8 = 3;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const raw: u8 = 3;

        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) const raw: u8 = 3;

        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        pub(crate) const raw: u8 = 3;

        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Level(Duration);
    }
}

/// `const it` in scope.
pub(crate) mod const_it {
    pub(crate) mod integral {
        pub(crate) const it: u8 = 3;

        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const it: u8 = 3;

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const it: u8 = 3;

        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const it: u8 = 3;

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) const it: u8 = 3;

        #[typekin::nominal(with = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) const it: u8 = 3;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const it: u8 = 3;

        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) const it: u8 = 3;

        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        pub(crate) const it: u8 = 3;

        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Level(Duration);
    }
}

/// `static raw` in scope.
pub(crate) mod static_raw {
    pub(crate) mod integral {
        pub(crate) static raw: u8 = 3;

        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) static raw: u8 = 3;

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) static raw: u8 = 3;

        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) static raw: u8 = 3;

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) static raw: u8 = 3;

        #[typekin::nominal(with = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) static raw: u8 = 3;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) static raw: u8 = 3;

        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) static raw: u8 = 3;

        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        pub(crate) static raw: u8 = 3;

        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Level(Duration);
    }
}

/// a unit `struct value` in scope.
pub(crate) mod struct_value {
    pub(crate) mod integral {
        pub(crate) struct value;

        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) struct value;

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) struct value;

        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) struct value;

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) struct value;

        #[typekin::nominal(with = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) struct value;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = self(u8) -> Bit,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) struct value;

        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            with = [serde, from_str, display],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) struct value;

        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        pub(crate) struct value;

        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Level(Duration);
    }
}

/// `type u8 = u16` in scope.
pub(crate) mod type_u8 {
    pub(crate) mod integral {
        pub(crate) type u8 = u16;

        #[typekin::integral(
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u32);
    }

    pub(crate) mod checked {
        pub(crate) type u8 = u16;

        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            with = serde,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u32);
    }

    pub(crate) mod float {
        pub(crate) type u8 = u16;

        #[typekin::float(
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) type u8 = u16;

        #[typekin::float(
            profile = checked,
            domain = 0.0..=1.0,
            with = serde,
            friend = _(f32) -> Math,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) type u8 = u16;

        #[typekin::nominal(with = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) type u8 = u16;

        #[typekin::bitflag(
            repr = u16,
            serde = auto,
            friend = self(u16) -> Bit,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) type u8 = u16;

        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        pub(crate) type u8 = u16;

        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            with = [serde, math_add],
            friend = _(Duration) -> [Make, Rel],
        )]
        pub(crate) struct Level(Duration);
    }
}

/// `error = F`.
pub(crate) mod error_f {
    pub(crate) mod integral {
        #[typekin::integral(domain = 1..=100, error = F, with = serde)]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            error = F,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        #[typekin::float(domain = 0.0..=1.0, error = F, with = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(profile = checked, domain = 0.0..=1.0, error = F, with = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            integral = [domain = ..=3, error = F],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            error = F,
            with = [serde, from_str],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug, error = F,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            error = F,
            with = serde,
            friend = _(Duration) -> Make,
        )]
        pub(crate) struct Level(Duration);
    }
}

/// `error = T`.
pub(crate) mod error_t {
    pub(crate) mod integral {
        #[typekin::integral(domain = 1..=100, error = T, with = serde)]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            error = T,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        #[typekin::float(domain = 0.0..=1.0, error = T, with = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(profile = checked, domain = 0.0..=1.0, error = T, with = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            integral = [domain = ..=3, error = T],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            error = T,
            with = [serde, from_str],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug, error = T,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            error = T,
            with = serde,
            friend = _(Duration) -> Make,
        )]
        pub(crate) struct Level(Duration);
    }
}

/// `error = Seal`.
pub(crate) mod error_seal {
    pub(crate) mod integral {
        #[typekin::integral(domain = 1..=100, error = Seal, with = serde)]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            profile = checked,
            domain = 1..=100,
            error = Seal,
            friend = _(u16) -> Make,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        #[typekin::float(domain = 0.0..=1.0, error = Seal, with = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::float(profile = checked, domain = 0.0..=1.0, error = Seal, with = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            integral = [domain = ..=3, error = Seal],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod bytes {
        pub(crate) const fn not_zero(bytes: &[u8; 4]) -> bool {
            return !matches!(
                bytes,
                [
                    0,
                    0,
                    0,
                    0
                ]
            );
        }

        #[typekin::bytes(
            valid = not_zero,
            error = Seal,
            with = [serde, from_str],
        )]
        pub(crate) struct Level([u8; 4]);
    }

    pub(crate) mod text {
        pub(crate) fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && text.bytes().all(|byte| byte.is_ascii_lowercase());
        }

        pub(crate) struct Source(pub(crate) &'static str);

        pub(crate) fn source_text(source: Source) -> String {
            return String::from(source.0);
        }

        #[typekin::text(
            valid = is_slug, error = Seal,
            with = serde,
            friend = source_text(Source) -> Make,
        )]
        pub(crate) struct Level(String);
    }

    pub(crate) mod duration {
        use core::time::Duration;

        #[typekin::duration(
            unit = secs,
            domain = 1..=60,
            error = Seal,
            with = serde,
            friend = _(Duration) -> Make,
        )]
        pub(crate) struct Level(Duration);
    }
}

/// Literal macros where a lowercase `const value` and `type u16 = u8` are in
/// scope: at the declaration, and at the call site (`call_site`).
pub(crate) mod literal_scope {
    pub(crate) mod integral {
        pub(crate) const value: u8 = 3;
        pub(crate) type u16 = u8;

        #[typekin::integral(domain = 1..=1000)]
        pub(crate) struct Port(u32);

        pub(crate) fn declared() -> Port {
            return port!(443);
        }

        pub(crate) fn declared_inline() -> Port {
            return port!(const 443);
        }
    }

    /// `lit_path`'s check beside the type takes the value as a parameter.
    pub(crate) mod lit_path {
        pub(crate) const value: u8 = 3;
        pub(crate) const it: u8 = 3;
        pub(crate) type u16 = u8;

        #[typekin::integral(
            domain = 1..=1000,
            lit_path = crate::fx_hygiene::literal_scope::lit_path::Port,
        )]
        pub(crate) struct Port(u32);

        pub(crate) fn declared() -> Port {
            return port!(443);
        }
    }

    /// Text builds its literal from a proof.
    pub(crate) mod text {
        pub(crate) const value: u8 = 3;
        pub(crate) const proof: u8 = 3;
        pub(crate) type u16 = u8;

        #[typekin::text(domain = {"draft", "final"})]
        pub(crate) struct Stage(String);

        pub(crate) fn declared() -> Stage {
            return stage!("draft");
        }
    }

    /// The macros name the type as written, so it is in scope here too;
    /// `lit_path`'s names its path.
    pub(crate) mod call_site {
        use super::integral::Port;
        use super::text::Stage;

        pub(crate) const value: u8 = 3;
        pub(crate) const proof: u8 = 3;
        pub(crate) type u16 = u8;

        pub(crate) fn port() -> Port {
            return super::integral::port!(443);
        }

        pub(crate) fn port_inline() -> Port {
            return super::integral::port!(const 443);
        }

        pub(crate) fn path_port() -> super::lit_path::Port {
            return super::lit_path::port!(443);
        }

        pub(crate) fn stage() -> Stage {
            return super::text::stage!("final");
        }
    }
}

/// `Within` and `Rescale` targets beside lowercase constants, a static, and
/// a unit struct named like the locals of the proof engines they emit
/// (`domain/within_const.rs`, `integral/rescale_const.rs`), and beside
/// `type u8 = u16` and `type u128 = u64`.
pub(crate) mod engine_scope {
    pub(crate) mod source {
        #[typekin::integral(domain = 1..=100)]
        pub(crate) struct Byte(u8);
    }

    pub(crate) mod within {
        pub(crate) const lo: u8 = 0;
        pub(crate) const hi: u8 = 0;
        pub(crate) const step: u8 = 0;
        pub(crate) const min: u8 = 0;
        pub(crate) const negative: u8 = 0;
        pub(crate) static least: u8 = 0;
        pub(crate) struct index;
        pub(crate) type u8 = u16;
        pub(crate) type u128 = u64;

        #[typekin::integral(
            domain = 1..=200,
            friend = _(super::source::Byte) -> Within,
        )]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod rescale {
        pub(crate) const lo: u8 = 0;
        pub(crate) const span: u8 = 0;
        pub(crate) const value: u8 = 0;
        pub(crate) const hulls: u8 = 0;
        pub(crate) static least: u8 = 0;
        pub(crate) struct index;
        pub(crate) type u8 = u16;
        pub(crate) type u128 = u64;

        #[typekin::integral(
            domain = 0..=1000,
            friend = _(super::source::Byte) -> Rescale,
        )]
        pub(crate) struct Permille(u16);
    }
}
