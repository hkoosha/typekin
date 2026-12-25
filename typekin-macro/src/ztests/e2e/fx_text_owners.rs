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
/// `const` on stable.
#[typekin::text(len = 1..=8, chars = ascii_lowercase, with = serde)]
pub(crate) struct StaticTag(&'static str);

/// A `String` text with the same constraints, a friend source.
#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub(crate) struct StringTag(String);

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

/// `typekin` friends across owners: a `String` and a `Box<str>` source
/// into a `Box<str>` target whose constraints they imply.
#[typekin::text(
    len = 1..=16,
    chars = ascii_lowercase,
    friend = [typekin _(StringTag) -> Make, typekin _(StaticTag) -> Make],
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

/// A `&'static str` source into an `Arc<str>` target, and an `Arc<str>`
/// source into a `String` target, both validated.
#[typekin::text(
    len = 2..=16,
    friend = [typekin _(StaticTag) -> Make, typekin _(ArcTag) -> Make],
)]
pub(crate) struct ArcLabel(Arc<str>);

#[typekin::text(len = 2..=16, friend = typekin _(ArcTag) -> Make)]
pub(crate) struct StringLabel(String);

/// A `&'static str` target of a `&'static str` source.
#[typekin::text(len = 1..=16, friend = typekin _(StaticTag) -> Make)]
pub(crate) struct StaticLabel(&'static str);

/// A callback `Make` friend returns the target's owner.
pub(crate) struct Headline(pub(crate) &'static str);

pub(crate) fn headline_tag(headline: Headline) -> &'static str {
    return headline.0;
}

#[typekin::text(len = 1..=8, friend = headline_tag(Headline) -> Make)]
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

/// `konst = nightly` over each owner: what the owner can make `const` is,
/// the rest silently is not.
#[typekin::text(
    len = ..=8,
    konst = nightly,
    without = external,
    friend = typekin _(StaticTag) -> Make,
)]
#[derive(Default)]
pub(crate) struct NightlyBox(Box<str>);

#[typekin::text(
    len = ..=8,
    konst = nightly,
    without = external,
    friend = [typekin _(StringTag) -> Make, typekin _(StaticTag) -> Make],
)]
pub(crate) struct NightlyString(String);

#[typekin::text(len = 1..=8, konst = nightly, with = serde, without = external)]
pub(crate) struct NightlyArc(Arc<str>);

#[typekin::text(
    len = ..=8,
    konst = nightly,
    without = external,
    friend = typekin _(StaticTag) -> Make,
)]
#[derive(Default)]
pub(crate) struct NightlyStatic(&'static str);

/// A `&'static str` friend in a constant, under `konst = nightly`.
pub(crate) const NIGHTLY_HTTP: NightlyStatic = NightlyStatic::of(HTTP);

/// The `Default` of a `&'static str` text in a constant, under
/// `konst = nightly`.
pub(crate) const NIGHTLY_BLANK: NightlyStatic =
    <NightlyStatic as Default>::default();
