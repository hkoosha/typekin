use crate::*;

// Private items of the defining module, used from inside the hidden module.
const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

struct Source(u8);

impl Source {
    fn into_raw(self) -> u8 {
        return self.0;
    }
}

#[typekin::integral(
    without = konst,
    domain = self::is_even(_),
    mapped = Make for Source::into_raw(Source),
)]
pub struct Even(u8);

/// Converts `raw` through `Even`'s friend, the private `Source::into_raw`.
pub(crate) fn even_of_source(raw: u8) -> Even {
    return Even::of(Source(raw));
}

#[typekin::integral(
    without = konst,
    produce = Self::into_wide(_) -> Wide,
)]
pub(crate) struct Narrow(u8);

impl Narrow {
    fn into_wide(raw: u8) -> Wide {
        return Wide::make(u16::from(raw));
    }
}

#[typekin::integral(without = konst)]
pub(crate) struct Wide(u16);

#[typekin::integral(
    without = konst,
    tree = Unit {
        Meters,
        Feet,
    },
)]
pub(crate) struct Length<U: Unit>(u32);

#[typekin::integral(without = konst)]
pub(crate) struct PageHeader(u8);

/// Makes a `PageHeader` through its hidden module, private to this
/// module.
pub(crate) fn page_header_in_default_module(raw: u8) -> PageHeader {
    return __page_header::PageHeader::make(raw);
}

#[typekin::integral(without = konst)]
pub(crate) struct HTTPCode(u16);

/// Makes an `HTTPCode` through its hidden module, private to this
/// module.
pub(crate) fn http_code_in_default_module(raw: u16) -> HTTPCode {
    return __http_code::HTTPCode::make(raw);
}

#[typekin::text(without = konst)]
pub(crate) struct r#Type(String);

/// Parses a `Type` through its hidden module, private to this
/// module.
pub(crate) fn type_in_default_module(raw: &str) -> Result<r#Type, ()> {
    return __type::Type::try_from_str(raw);
}

#[typekin::integral(without = konst, domain = self::is_even(_))]
pub(crate) struct SelfChecked(u8);

#[typekin::integral(without = konst, domain = crate::fx_hide::is_even(_))]
pub(crate) struct CrateChecked(u8);

#[typekin::bitflag(repr = u8)]
pub(crate) enum Access {
    Read = 0b01,
    Write = 0b10,
}

#[typekin::text(domain = {"draft", "final"})]
pub(crate) struct Stage(String);

pub(crate) mod nested {
    pub(super) const fn is_small(raw: u8) -> bool {
        return raw < 10;
    }

    #[typekin::integral(without = konst, domain = super::nested::is_small(_))]
    pub(super) struct Small(u8);

    /// Validates `raw` as a `Small`, which is visible only in the parent.
    pub(crate) fn try_make_small(raw: u8) -> Result<u8, u8> {
        return Small::try_make(raw).map(Small::raw);
    }

    #[typekin::integral(
        without = konst,
        mapped = Make for super::Source::into_raw(super::Source),
    )]
    pub(super) struct Relayed(u8);

    /// Converts `raw` through `Relayed`'s friend, the parent's private
    /// `Source::into_raw`, and reads the result back.
    pub(crate) fn relayed_of_source(raw: u8) -> u8 {
        return Relayed::of(super::Source(raw)).raw();
    }

    /// Items restricted by a path that resolves only from `deeper` itself:
    /// `super::super::nested` is this module, but re-anchored one module
    /// too many it names a missing `crate::nested`.
    pub(crate) mod deeper {
        #[typekin::integral(
            without = konst,
            tree = pub(in super::super::nested) Reach {
                Far,
            },
        )]
        pub(super) struct Reached(u8);

        #[typekin::packed(repr = u8)]
        pub(super) struct Shelf {
            #[bits(0..8)]
            pub(in super::super::nested) item: u8,
        }
    }

    fn accepts_reach<T: deeper::Reach>() {}

    /// Names `Far` here, where `Reach`'s restriction reaches.
    pub(crate) fn far_has_the_reach_visibility() {
        accepts_reach::<deeper::Far>();
    }

    /// Stores and reads `raw` through `Shelf`'s field, whose restriction
    /// reaches here.
    pub(crate) fn shelf_item(raw: u8) -> u8 {
        return deeper::Shelf::make(deeper::ShelfValues { item: raw }).item();
    }
}

/// Caller paths the hidden module names through `super::` (ADR 0013):
/// renamed and glob imports, a caller alias shadowing a prelude name
/// written `self::`, and a dependency crate written `::core::…`.
pub(crate) mod anchored {
    mod renamed {
        pub(crate) struct Origin(pub(crate) u8);

        impl From<Origin> for u8 {
            fn from(it: Origin) -> u8 {
                return it.0;
            }
        }
    }

    mod globbed {
        pub(crate) struct Globbed(pub(crate) u8);

        impl From<Globbed> for u8 {
            fn from(it: Globbed) -> u8 {
                return it.0;
            }
        }
    }

    use globbed::*;
    use renamed::Origin as Renamed;

    #[typekin::integral(
        without = konst,
        mapped = [Make for u8::from(Renamed), Make for u8::from(Globbed)],
    )]
    pub(crate) struct Imported(u8);

    /// `raw` through the renamed and the glob-imported friend.
    pub(crate) fn imported_of(raw: u8) -> (u8, u8) {
        let renamed = Imported::of(Renamed(raw)).raw();
        let globbed = Imported::of(Globbed(raw)).raw();
        return (renamed, globbed);
    }

    #[derive(Debug, PartialEq, Eq)]
    pub(crate) struct Overflow;

    /// Shadows the prelude's `Result`: the hidden module reaches it only as
    /// `self::Result`, written at the call site.
    pub(crate) type Result<T> = core::result::Result<T, Overflow>;

    fn bounded(raw: u16) -> self::Result<u16> {
        return match raw <= 100 {
            true => Ok(raw),
            false => Err(Overflow),
        };
    }

    #[typekin::integral(without = konst, produce = bounded(_) -> self::Result<u16>)]
    pub(crate) struct Bounded(u16);

    #[typekin::integral(
        without = konst,
        mapped = Make for ::core::num::NonZeroU8::get(::core::num::NonZeroU8),
    )]
    pub(crate) struct Nonzero(u8);
}
