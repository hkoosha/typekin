//! Declarations whose names meet the names typekin generates: types
//! named like a generic parameter or a protocol trait;
//! callbacks named like a local; lowercase constants, statics, and unit
//! structs, and a primitive's alias, in scope, also where `lit!` is
//! called and beside the proof calls of `Within` and
//! `Rescale` targets; and an `error = Name` named like a generic parameter or
//! a protocol trait. Each row's module holds one declaration per family, and
//! compiling is its main assertion.

#![allow(non_camel_case_types, non_upper_case_globals)]

/// Types named `T`.
pub(crate) mod backed_t {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct T(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct T(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct T(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct T(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct T(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum T {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct T(String);
    }
}

/// Types named `I`.
pub(crate) mod backed_i {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct I(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct I(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct I(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct I(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct I(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum I {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct I(String);
    }
}

/// Types named `E`.
pub(crate) mod backed_e {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct E(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct E(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct E(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct E(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct E(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum E {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct E(String);
    }
}

/// Types named `A`.
pub(crate) mod backed_a {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct A(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct A(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct A(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct A(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct A(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum A {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct A(String);
    }
}

/// Types named `F`.
pub(crate) mod backed_f {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct F(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct F(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct F(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct F(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct F(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum F {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct F(String);
    }
}

/// Types named `Bit`.
pub(crate) mod backed_bit {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Bit(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Bit(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Bit(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Bit(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Bit(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Bit {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Bit(String);
    }
}

/// Types named `Make`.
pub(crate) mod backed_make {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Make(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Make(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Make(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Make(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Make(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Make {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Make(String);
    }
}

/// Types named `Math`.
pub(crate) mod backed_math {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Math(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Math(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Math(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Math(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Math(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Math {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Math(String);
    }
}

/// Types named `Rel`.
pub(crate) mod backed_rel {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Rel(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Rel(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Rel(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Rel(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Rel(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Rel {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Rel(String);
    }
}

/// Types named `Seal`.
pub(crate) mod backed_seal {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Seal(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Seal(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Seal(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Seal(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Seal(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Seal {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Seal(String);
    }
}

/// Types named `AddRhs`.
pub(crate) mod backed_add_rhs {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct AddRhs(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct AddRhs(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct AddRhs(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct AddRhs(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct AddRhs(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum AddRhs {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct AddRhs(String);
    }
}

/// Types named `TextMake`.
pub(crate) mod backed_text_make {
    pub(crate) mod integral {
        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct TextMake(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct TextMake(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct TextMake(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct TextMake(f64);
    }

    pub(crate) mod nominal {
        #[typekin::nominal(overlay = serde)]
        pub(crate) struct TextMake(u16);
    }

    pub(crate) mod bitflag {
        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum TextMake {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct TextMake(String);
    }
}

/// Callbacks named `value`.
pub(crate) mod callback_value {
    pub(crate) mod integral {
        pub(crate) const fn value(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            domain = 1..=100 & self::value(_), overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const fn value(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100 & self::value(_),
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const fn value(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::ieee_float(
            domain = 0.0..=1.0 & self::value(_), overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const fn value(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0 & self::value(_),
            friend = Math for f32,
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
            friend = Bit for u8,
            integral = [domain = self::value(_)],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn value(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::value(_),
            overlay = serde,
            mapped = Make for source_text(Source),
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
            domain = 1..=100 & self::bits(_), overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const fn bits(raw: u8) -> bool {
            return raw != 7;
        }

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100 & self::bits(_),
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const fn bits(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::ieee_float(
            domain = 0.0..=1.0 & self::bits(_), overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const fn bits(raw: f64) -> bool {
            return raw != 0.5;
        }

        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0 & self::bits(_),
            friend = Math for f32,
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
            friend = Bit for u8,
            integral = [domain = self::bits(_)],
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const fn bits(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::bits(_),
            overlay = serde,
            mapped = Make for source_text(Source),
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
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const raw: u8 = 3;

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const raw: u8 = 3;

        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const raw: u8 = 3;

        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) const raw: u8 = 3;

        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) const raw: u8 = 3;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const raw: u8 = 3;

        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// `const it` in scope.
pub(crate) mod const_it {
    pub(crate) mod integral {
        pub(crate) const it: u8 = 3;

        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) const it: u8 = 3;

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) const it: u8 = 3;

        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) const it: u8 = 3;

        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) const it: u8 = 3;

        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) const it: u8 = 3;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) const it: u8 = 3;

        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// `static raw` in scope.
pub(crate) mod static_raw {
    pub(crate) mod integral {
        pub(crate) static raw: u8 = 3;

        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) static raw: u8 = 3;

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) static raw: u8 = 3;

        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) static raw: u8 = 3;

        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) static raw: u8 = 3;

        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) static raw: u8 = 3;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) static raw: u8 = 3;

        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// a unit `struct value` in scope.
pub(crate) mod struct_value {
    pub(crate) mod integral {
        pub(crate) struct value;

        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) struct value;

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) struct value;

        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) struct value;

        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) struct value;

        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) struct value;

        #[typekin::bitflag(
            repr = u8,
            serde = auto,
            friend = Bit for u8,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) struct value;

        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// `type u8 = u16` in scope.
pub(crate) mod type_u8 {
    pub(crate) mod integral {
        pub(crate) type u8 = u16;

        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u32);
    }

    pub(crate) mod checked {
        pub(crate) type u8 = u16;

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u32);
    }

    pub(crate) mod float {
        pub(crate) type u8 = u16;

        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        pub(crate) type u8 = u16;

        #[typekin::ieee_float(
            overlay = [checked, serde],
            domain = 0.0..=1.0,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod nominal {
        pub(crate) type u8 = u16;

        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) type u8 = u16;

        #[typekin::bitflag(
            repr = u16,
            serde = auto,
            friend = Bit for u16,
        )]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod text {
        pub(crate) type u8 = u16;

        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_),
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// `error = F`.
pub(crate) mod error_f {
    pub(crate) mod integral {
        #[typekin::integral(domain = 1..=100, error = F, overlay = serde)]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = checked,
            domain = 1..=100,
            error = F,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(domain = 0.0..=1.0, error = F, overlay = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(overlay = [checked, serde], domain = 0.0..=1.0, error = F)]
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

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_), error = F,
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// `error = T`.
pub(crate) mod error_t {
    pub(crate) mod integral {
        #[typekin::integral(domain = 1..=100, error = T, overlay = serde)]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = checked,
            domain = 1..=100,
            error = T,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(domain = 0.0..=1.0, error = T, overlay = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(overlay = [checked, serde], domain = 0.0..=1.0, error = T)]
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

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_), error = T,
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// `error = Seal`.
pub(crate) mod error_seal {
    pub(crate) mod integral {
        #[typekin::integral(domain = 1..=100, error = Seal, overlay = serde)]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        #[typekin::integral(
            overlay = checked,
            domain = 1..=100,
            error = Seal,
            friend = Make for u16,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        #[typekin::ieee_float(domain = 0.0..=1.0, error = Seal, overlay = serde)]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod checked_float {
        #[typekin::ieee_float(overlay = [checked, serde], domain = 0.0..=1.0, error = Seal)]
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

    pub(crate) mod text {
        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        pub(crate) struct Source(pub(crate) String);

        pub(crate) const fn source_text(source: Source) -> String {
            return source.0;
        }

        #[typekin::text(
            domain = self::is_slug(_), error = Seal,
            overlay = serde,
            mapped = Make for source_text(Source),
        )]
        pub(crate) struct Level(String);
    }
}

/// `lit!` where a lowercase `const value` and `type u16 = u8` are in scope.
pub(crate) mod literal_scope {
    pub(crate) const value: u8 = 3;
    pub(crate) type u16 = u8;

    #[typekin::integral(domain = 1..=1000)]
    pub(crate) struct Port(u32);

    #[typekin::text(domain = {"draft", "final"})]
    pub(crate) struct Stage(&'static str);

    pub(crate) fn port() -> Port {
        return typekin::lit!(443 as Port);
    }

    pub(crate) fn port_inline() -> Port {
        return typekin::lit!(const 443 as Port);
    }

    pub(crate) fn stage() -> Stage {
        return typekin::lit!("draft" as Stage);
    }
}

/// `Within` and `Rescale` targets beside lowercase constants, a static, and
/// a unit struct named like locals in their proofs, and beside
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
            friend = Within for super::source::Byte,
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
            friend = Rescale for super::source::Byte,
        )]
        pub(crate) struct Permille(u16);
    }
}

/// Caller items named like the names typekin writes without `__` inside the
/// hidden module (`Seal`, `Make`, `Token`, `AddRhs`, `T`, the bindings
/// `value` and `raw`, the proof engine's `Verdict`) beside typekin types whose
/// attribute and item name none of them: no caller name reaches the module,
/// so the generated names meet none of them.
pub(crate) mod caller_items {
    pub(crate) mod integral {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) trait AddRhs {}
        pub(crate) struct T;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        #[typekin::integral(
            domain = 1..=100,
            overlay = serde,
            friend = Math for u8,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod checked {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) trait AddRhs {}
        pub(crate) struct T;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        #[typekin::integral(
            overlay = [checked, serde],
            domain = 1..=100,
            friend = Math for u8,
        )]
        pub(crate) struct Level(u8);
    }

    pub(crate) mod float {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) trait AddRhs {}
        pub(crate) struct T;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        #[typekin::ieee_float(
            domain = 0.0..=1.0,
            overlay = serde,
            friend = Math for f32,
        )]
        pub(crate) struct Level(f64);
    }

    pub(crate) mod within {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) struct Verdict;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        #[typekin::integral(
            domain = 1..=200,
            friend = Within for super::integral::Level,
        )]
        pub(crate) struct Wide(u16);
    }

    pub(crate) mod nominal {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) trait AddRhs {}
        pub(crate) struct T;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        #[typekin::nominal(overlay = serde)]
        pub(crate) struct Level(u16);
    }

    pub(crate) mod bitflag {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) trait AddRhs {}
        pub(crate) struct T;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        #[typekin::bitflag(repr = u8, serde = auto)]
        pub(crate) enum Level {
            Read = 1,
            Write = 2,
        }
    }

    pub(crate) mod packed {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) trait AddRhs {}
        pub(crate) struct T;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        #[typekin::packed(repr = u16)]
        pub(crate) struct Rgb {
            #[bits(0..8)]
            pub(crate) r: u8,
            #[bits(8..16)]
            pub(crate) g: u8,
        }
    }

    pub(crate) mod text {
        pub(crate) trait Seal {}
        pub(crate) trait Make {}
        pub(crate) struct Token;
        pub(crate) trait AddRhs {}
        pub(crate) struct T;
        pub(crate) const value: u8 = 3;
        pub(crate) static raw: u8 = 3;

        pub(crate) const fn is_slug(text: &str) -> bool {
            return !text.is_empty()
                && crate::every_byte(text, const |byte| {
                    byte.is_ascii_lowercase()
                });
        }

        #[typekin::text(domain = self::is_slug(_), overlay = serde)]
        pub(crate) struct Level(String);
    }
}
