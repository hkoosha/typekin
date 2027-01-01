//! Text over each owner (ADR 0031): `String`, `Box<str>`, `Arc<str>`, and
//! `&'static str`.

use std::sync::Arc;

/// A `Box<str>` text with declarative constraints.
#[typekin::text(len = 1..=8, chars = ascii_lowercase, with = serde)]
pub(crate) struct BoxTag(Box<str>);

/// An `Arc<str>` text with declarative constraints.
#[typekin::text(len = 1..=8, chars = ascii_lowercase, with = serde)]
pub(crate) struct ArcTag(Arc<str>);

/// A `&'static str` text with declarative constraints: `try_make` is
/// `const` on stable. It vouches for its values.
#[typekin::text(
    len = 1..=8,
    chars = ascii_lowercase,
    with = serde,
    overlay = unsafe,
)]
pub(crate) struct StaticTag(&'static str);

/// A `String` text with the same constraints, a friend source. It vouches for
/// its values.
#[typekin::text(len = 1..=8, chars = ascii_lowercase, overlay = unsafe)]
pub(crate) struct StringTag(String);

/// `StaticTag` without the promise.
#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub(crate) struct LooseStaticTag(&'static str);

/// `StringTag` without the promise.
#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub(crate) struct LooseStringTag(String);

/// A literal domain over `&'static str`, with a named error.
#[typekin::text(domain = {"tcp", "udp"}, error = StaticProtoError)]
pub(crate) struct StaticProto(&'static str);

/// A literal domain over `Box<str>`, with a named error.
#[typekin::text(domain = {"tcp", "udp"}, error = BoxProtoError)]
pub(crate) struct BoxProto(Box<str>);

/// A constraint error enum over `Arc<str>`.
#[typekin::text(len = 1..=4, error = ArcCodeError)]
pub(crate) struct ArcCode(Arc<str>);

/// Unvalidated owners: `Default` (`EMPTY` only where the empty text is a
/// constant) and the infallible conversions.
#[typekin::text]
#[derive(Default)]
pub(crate) struct StaticNote(&'static str);

#[typekin::text]
#[derive(Default)]
pub(crate) struct BoxNote(Box<str>);

#[typekin::text]
#[derive(Default)]
pub(crate) struct ArcNote(Arc<str>);

/// Friends across owners: `String` and `&'static str` sources into a `Box<str>`
/// target whose constraints they imply.
#[typekin::text(
    len = 1..=16,
    chars = ascii_lowercase,
    friend = [
        Make for StringTag,
        Make for StaticTag,
        Make for LooseStringTag,
        Make for LooseStaticTag,
    ],
)]
pub(crate) struct BoxLabel(Box<str>);

/// A `StringTag` outside its constraints, as `unsafe` code may build one.
pub(crate) fn string_tag_outside(text: &str) -> StringTag {
    // SAFETY: `StringTag` is a transparent `String`; the value breaks only
    // its constraints, which these tests probe.
    return unsafe {
        ::core::mem::transmute::<String, StringTag>(String::from(text))
    };
}

/// A `StaticTag` outside its constraints, as `unsafe` code may build one.
pub(crate) fn static_tag_outside(text: &'static str) -> StaticTag {
    // SAFETY: `StaticTag` is a transparent `&'static str`; the value breaks
    // only its constraints, which these tests probe.
    return unsafe { ::core::mem::transmute::<&'static str, StaticTag>(text) };
}

/// The same for `LooseStringTag`.
pub(crate) fn loose_string_tag_outside(text: &str) -> LooseStringTag {
    // SAFETY: as in `string_tag_outside`.
    return unsafe {
        ::core::mem::transmute::<String, LooseStringTag>(String::from(text))
    };
}

/// The same for `LooseStaticTag`.
pub(crate) fn loose_static_tag_outside(text: &'static str) -> LooseStaticTag {
    // SAFETY: as in `static_tag_outside`.
    return unsafe {
        ::core::mem::transmute::<&'static str, LooseStaticTag>(text)
    };
}

/// A `&'static str` source into an `Arc<str>` target, and an `Arc<str>`
/// source into a `String` target, both validated.
#[typekin::text(
    len = 2..=16,
    friend = [Make for StaticTag, Make for ArcTag],
)]
pub(crate) struct ArcLabel(Arc<str>);

#[typekin::text(len = 2..=16, friend = Make for ArcTag)]
pub(crate) struct StringLabel(String);

/// A `&'static str` target of a `&'static str` source.
#[typekin::text(len = 1..=16, friend = Make for StaticTag)]
pub(crate) struct StaticLabel(&'static str);

/// A callback `Make` friend returns the target's owner.
pub(crate) struct Headline(pub(crate) &'static str);

pub(crate) const fn headline_tag(headline: Headline) -> &'static str {
    return headline.0;
}

#[typekin::text(len = 1..=8, mapped = Make for headline_tag(Headline))]
pub(crate) struct StaticHeadline(&'static str);

/// Built by the literal macro in a constant.
pub(crate) const HTTP: StaticTag = static_tag!("http");

/// Built by `try_make` in a constant.
pub(crate) const FTP: Option<StaticTag> = match StaticTag::try_make("ftp") {
    Ok(it) => Some(it),
    Err(_) => None,
};

/// Rejected by `try_make` in a constant.
pub(crate) const REJECTED: bool = StaticTag::try_make("FTP").is_err();

/// The empty `&'static str` text in a constant.
pub(crate) const BLANK: StaticNote = StaticNote::EMPTY;

/// The facet crate's traits over each owner.
#[typekin::text(len = 1..=8)]
pub(crate) struct FacetString(String);

#[typekin::text(len = 1..=8)]
pub(crate) struct FacetBox(Box<str>);

#[typekin::text(len = 1..=8)]
pub(crate) struct FacetArc(Arc<str>);

#[typekin::text(len = 1..=8)]
pub(crate) struct FacetStatic(&'static str);

/// The length of any text, through the facet crate's `Text` alone.
pub(crate) fn facet_length<T: typekin::facet::Text>(it: &T) -> usize {
    return it.len();
}

/// The default `konst` over each owner: what the owner can make `const` is, the
/// rest silently is not.
#[typekin::text(
    len = ..=8,
    without = external,
    friend = Make for StaticTag,
)]
#[derive(Default)]
pub(crate) struct NightlyBox(Box<str>);

#[typekin::text(
    len = ..=8,
    without = external,
    friend = [Make for StringTag, Make for StaticTag],
)]
pub(crate) struct NightlyString(String);

#[typekin::text(len = 1..=8, with = serde, without = external)]
pub(crate) struct NightlyArc(Arc<str>);

#[typekin::text(
    len = ..=8,
    without = external,
    friend = Make for StaticTag,
)]
#[derive(Default)]
pub(crate) struct NightlyStatic(&'static str);

/// A `&'static str` friend in a constant.
#[cfg(feature = "nightly")]
pub(crate) const NIGHTLY_HTTP: NightlyStatic = NightlyStatic::of(HTTP);

/// The `Default` of a `&'static str` text in a constant.
#[cfg(feature = "nightly")]
pub(crate) const NIGHTLY_BLANK: NightlyStatic =
    <NightlyStatic as Default>::default();
