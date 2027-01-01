use typekin::proof::{
    TextDomain,
    TextKin,
    TextOwner,
};

use crate::*;

/// A display name: a length range and allowed characters.
#[typekin::text(
    without = external,
    len = 3..=30,
    chars = [ascii_alphanumeric, ' ', '-', '_'],
    error = DisplayNameError,
    with = serde,
)]
pub(crate) struct DisplayName(String);

/// An identifier from an external tool: printable ASCII without `/` or `"`.
#[typekin::text(
    without = external,
    len = 1..,
    chars = ascii_graphic,
    forbid = ['/', '"'],
    error = ToolIdError,
)]
pub(crate) struct ToolId(String);

/// Free text from a device: at most 16 bytes, no NUL.
#[typekin::text(len = ..=16, forbid = '\0', error = DeviceTextError)]
#[derive(Default)]
pub(crate) struct DeviceText(String);

/// A header-like value: no control characters except tab.
#[typekin::text(
    without = external,
    forbid = ascii_control,
    allow = '\t',
    error = FieldValueError,
)]
pub(crate) struct FieldValue(String);

/// A lower-case token.
#[typekin::text(
    without = external,
    len = 1..,
    chars = [ascii_alphanumeric, '-'],
    case = lower,
    error = TokenError,
)]
pub(crate) struct Token(String);

/// Upper case alone: every character but an ASCII lower-case letter.
#[typekin::text(case = upper, error = ShoutError)]
pub(crate) struct Shout(String);

/// A member above ASCII: the scan decodes characters above ASCII.
#[typekin::text(
    without = external,
    chars = [ascii_lowercase, 'é', '€'],
    error = AccentedError,
)]
pub(crate) struct Accented(String);

/// An exclusive length range.
#[typekin::text(len = 2..4)]
pub(crate) struct Pair(String);

/// Validation and `try_make` are `const` with the feature `nightly`.
#[typekin::text(
    without = external,
    len = 1..=4,
    chars = [ascii_digit, '€'],
    error = ConstPinError,
)]
pub(crate) struct ConstPin(String);

/// The default `error = ()`.
#[typekin::text(len = 1..=8, chars = ascii_digit, with = serde, without = external)]
pub(crate) struct Digits(String);

pub(crate) const fn not_admin(value: &str) -> bool {
    return value != "admin";
}

/// Constraints beside a function.
#[typekin::text(
    len = 3..=10,
    chars = ascii_lowercase,
    domain = self::not_admin(_),
    error = UserError,
    with = serde,
)]
pub(crate) struct User(String);

/// The consumer's noun replaces the type's name.
#[typekin::text(len = 1..=4, chars = ascii_digit, noun = "pin code")]
pub(crate) struct Pin(String);

/// The consumer's message replaces every ingress message.
#[typekin::text(
    len = 1..=4,
    chars = ascii_digit,
    message = "not a pin",
    error = PinCodeError,
)]
pub(crate) struct PinCode(String);

// Friends between declarative types.

/// A source: short lower-case words. It vouches for them.
#[typekin::text(
    len = 1..=8,
    chars = ascii_lowercase,
    without = external,
    overlay = unsafe,
)]
pub(crate) struct Word(String);

/// `Word` without the promise.
#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub(crate) struct LooseWord(String);

/// Every `Word` and every `LooseWord` is a `Phrase`. Only `Word` vouches for
/// that, so only its values are not checked again.
#[typekin::text(
    len = 1..=64,
    chars = [ascii_lowercase, ' '],
    friend = [Make for Word, Make for LooseWord],
)]
pub(crate) struct Phrase(String);

/// A source whose characters `Initials` does not all allow.
#[typekin::text(len = 1..=2, chars = ascii_alphabetic)]
pub(crate) struct Letters(String);

/// Wider in length than `Letters`, narrower in characters: its
/// construction validates.
#[typekin::text(
    len = 1..=10,
    chars = ascii_uppercase,
    friend = Make for Letters,
)]
pub(crate) struct Initials(String);

pub(crate) const fn not_stop(value: &str) -> bool {
    return value != "stop";
}

/// The declarative part is implied, the callback still runs.
#[typekin::text(
    len = 1..=64,
    chars = [ascii_lowercase, ' '],
    domain = self::not_stop(_),
    friend = Make for Word,
)]
pub(crate) struct Command(String);

/// A literal-domain source whose literals all pass `Tint`'s constraints. It
/// vouches for them.
#[typekin::text(domain = {"red", "green"}, overlay = unsafe)]
pub(crate) struct Hue(String);

/// `Hue` without the promise.
#[typekin::text(domain = {"red", "green"})]
pub(crate) struct LooseHue(String);

/// Every `Hue` and every `LooseHue` is a `Tint`. Only `Hue` vouches for that, so
/// only its values are not checked again.
#[typekin::text(
    len = 1..=8,
    chars = ascii_lowercase,
    friend = [Make for Hue, Make for LooseHue],
    without = external,
)]
pub(crate) struct Tint(String);

/// A source whose field code outside it can write: it publishes every
/// length and character.
#[typekin::text(len = 1..=8, chars = ascii_lowercase, overlay = unsafe)]
pub(crate) struct OpenWord(pub String);

/// A literal-domain source whose field code outside it can write: it
/// publishes no literal domain.
#[typekin::text(domain = {"red", "green"}, overlay = unsafe)]
pub(crate) struct OpenHue(pub String);

/// Would imply a private `OpenWord`'s or `OpenHue`'s constraints.
#[typekin::text(
    len = 1..=64,
    chars = [ascii_lowercase, ' '],
    friend = [Make for OpenWord, Make for OpenHue],
)]
pub(crate) struct Sentence(String);

/// A literal superset of `Hue`, but not of the writable `OpenHue`.
#[typekin::text(
    domain = {"red", "green", "blue"},
    friend = [Make for Hue, Make for LooseHue, Make for OpenHue],
)]
pub(crate) struct Paint(String);

/// The field can hold any text, but ingress still requires `green`.
#[typekin::text(domain = {"green"}, friend = Make for Hue)]
pub(crate) struct OpenPaint(pub String);

/// Literals with two-, three- and four-byte Unicode scalars.
#[typekin::text(domain = {"é", "€", "𐀀"})]
pub(crate) struct Symbols(&'static str);

/// The last scalar in `Symbols` is just outside the allowed set.
#[typekin::text(chars = ['é', '€', '𐀁'], friend = Make for Symbols)]
pub(crate) struct OtherSymbols(&'static str);

/// An `OpenWord` whose field was written outside its constraints.
pub(crate) fn written_word(text: &str) -> OpenWord {
    let mut word = OpenWord::try_from_str("hello").unwrap();
    word.0 = String::from(text);
    return word;
}

/// An `OpenHue` whose field was written outside its domain.
pub(crate) fn written_hue(text: &str) -> OpenHue {
    let mut hue = OpenHue::try_from_str("red").unwrap();
    hue.0 = String::from(text);
    return hue;
}

/// A `Word` outside its constraints, as `unsafe` code may build one.
pub(crate) fn word_outside(text: &str) -> Word {
    // SAFETY: `Word` is a transparent `String`; the value breaks only its
    // constraints, which these tests probe.
    return unsafe {
        ::core::mem::transmute::<String, Word>(String::from(text))
    };
}

/// A `Hue` outside its domain, as `unsafe` code may build one.
pub(crate) fn hue_outside(text: &str) -> Hue {
    // SAFETY: `Hue` is a transparent `String`; the value breaks only its
    // domain, which these tests probe.
    return unsafe {
        ::core::mem::transmute::<String, Hue>(String::from(text))
    };
}

/// The same for `LooseWord`.
pub(crate) fn loose_word_outside(text: &str) -> LooseWord {
    // SAFETY: as in `word_outside`.
    return unsafe {
        ::core::mem::transmute::<String, LooseWord>(String::from(text))
    };
}

/// The same for `LooseHue`.
pub(crate) fn loose_hue_outside(text: &str) -> LooseHue {
    // SAFETY: as in `hue_outside`.
    return unsafe {
        ::core::mem::transmute::<String, LooseHue>(String::from(text))
    };
}

/// A hand-written type that claims `Word`'s shape but makes no unsafe
/// promise. The target must check its actual text.
pub(crate) struct WordLookalike(pub(crate) String);

impl WordLookalike {
    pub const fn into_inner(self) -> String {
        return self.0;
    }
}

impl TextKin for WordLookalike {
    const DOMAIN: TextDomain<Self> = TextDomain::new(TextOwner::String)
        .with_length(1, 8)
        .with_chars(Word::DOMAIN.chars());
}

/// Takes `WordLookalike`, whose values it checks.
#[typekin::text(
    len = 1..=64,
    chars = [ascii_lowercase, ' '],
    friend = Make for WordLookalike,
)]
pub(crate) struct Caption(String);

/// `DisplayName` in the default mode: the facet crate's `TextEdit` appends.
#[typekin::text(
    len = 3..=30,
    chars = [ascii_alphanumeric, ' ', '-', '_'],
    error = FacetDisplayNameError,
)]
pub(crate) struct FacetDisplayName(String);

/// `ToolId` in the default mode.
#[typekin::text(
    len = 1..,
    chars = ascii_graphic,
    forbid = ['/', '"'],
    error = FacetToolIdError,
)]
pub(crate) struct FacetToolId(String);

/// `FieldValue` in the default mode.
#[typekin::text(
    forbid = ascii_control,
    allow = '\t',
    error = FacetFieldValueError,
)]
pub(crate) struct FacetFieldValue(String);

/// `Token` in the default mode.
#[typekin::text(
    len = 1..,
    chars = [ascii_alphanumeric, '-'],
    case = lower,
    error = FacetTokenError,
)]
pub(crate) struct FacetToken(String);

/// `Accented` in the default mode.
#[typekin::text(
    chars = [ascii_lowercase, 'é', '€'],
    error = FacetAccentedError,
)]
pub(crate) struct FacetAccented(String);

/// `Digits` in the default mode.
#[typekin::text(len = 1..=8, chars = ascii_digit)]
pub(crate) struct FacetDigits(String);
