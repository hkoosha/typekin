//! Text's declarative constraints, `len`, `chars`, `forbid`, `allow`, and
//! `case` (ADR 0032), and `parsed = T` (ADR 0033): their grammar, the
//! character sets typekin computes at expansion, and the checks, the
//! published constants, and the implication test it emits from them.
//!
//! A text's characters pass when they lie in its accepted set: `chars` (every
//! character without it), minus what `forbid` lists and `allow` does not,
//! minus the other case under `case`. Typekin computes that set once, as
//! sorted ranges of code points, and emits one pass over the bytes, each
//! looked up in a 256-entry table: ASCII bytes pass or reject, other
//! characters are skipped, rejected, or decoded and matched, as the set's
//! part above ASCII decides.

use std::cell::OnceCell;
use std::collections::HashMap;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    ToTokens as _,
    format_ident,
};
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::{
    LitChar,
    Type,
};

use crate::domain::syntax::{
    Atom,
    Const,
    ConstKind,
    Domain,
    Node,
    Test,
};
use crate::zmachinery::zz_lib::{
    self as zz,
    Key,
    Named,
};
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::{
    MkErr,
    ToCollection,
};
use crate::zmachinery::zz_values::{
    F,
    Int,
    N,
};

/// The largest code point.
const CHAR_MAX: u32 = 0x10_FFFF;

/// A named character class: a `char::is_ascii_*` method without `is_`, or
/// `ascii` (`char::is_ascii`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CharClass {
    Ascii,
    AsciiAlphabetic,
    AsciiUppercase,
    AsciiLowercase,
    AsciiAlphanumeric,
    AsciiDigit,
    AsciiHexdigit,
    AsciiPunctuation,
    AsciiGraphic,
    AsciiWhitespace,
    AsciiControl,
}

impl Named for CharClass {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Ascii, "ascii"),
        (Self::AsciiAlphabetic, "ascii_alphabetic"),
        (Self::AsciiUppercase, "ascii_uppercase"),
        (Self::AsciiLowercase, "ascii_lowercase"),
        (Self::AsciiAlphanumeric, "ascii_alphanumeric"),
        (Self::AsciiDigit, "ascii_digit"),
        (Self::AsciiHexdigit, "ascii_hexdigit"),
        (Self::AsciiPunctuation, "ascii_punctuation"),
        (Self::AsciiGraphic, "ascii_graphic"),
        (Self::AsciiWhitespace, "ascii_whitespace"),
        (Self::AsciiControl, "ascii_control"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = CharClass::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl CharClass {
    /// Whether the class holds `byte`, by `u8`'s method of the class's
    /// name, which `char`'s agrees with: every class is ASCII.
    fn holds(
        self,
        byte: u8,
    ) -> bool {
        return match self {
            Self::Ascii => byte.is_ascii(),
            Self::AsciiAlphabetic => byte.is_ascii_alphabetic(),
            Self::AsciiUppercase => byte.is_ascii_uppercase(),
            Self::AsciiLowercase => byte.is_ascii_lowercase(),
            Self::AsciiAlphanumeric => byte.is_ascii_alphanumeric(),
            Self::AsciiDigit => byte.is_ascii_digit(),
            Self::AsciiHexdigit => byte.is_ascii_hexdigit(),
            Self::AsciiPunctuation => byte.is_ascii_punctuation(),
            Self::AsciiGraphic => byte.is_ascii_graphic(),
            Self::AsciiWhitespace => byte.is_ascii_whitespace(),
            Self::AsciiControl => byte.is_ascii_control(),
        };
    }

    fn set(self) -> CharSet {
        let points = (0..=0x7F_u8).filter(|it| self.holds(*it));
        return CharSet::of(points.map(|it| (u32::from(it), u32::from(it))));
    }
}

/// `case = lower | upper`: no ASCII letter of the other case.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Case {
    Lower,
    Upper,
}

impl Named for Case {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Lower, "lower"),
        (Self::Upper, "upper"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Case::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl Case {
    /// The letters of the other case, which the case rejects.
    fn rejected(self) -> CharSet {
        return match self {
            Self::Lower => CharClass::AsciiUppercase.set(),
            Self::Upper => CharClass::AsciiLowercase.set(),
        };
    }
}

/// A set of characters: sorted, disjoint, non-adjacent inclusive ranges of
/// code points. Surrogates are ordinary points here; no `char` is one, so
/// they never decide a membership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CharSet(Vec<(u32, u32)>);

impl CharSet {
    /// The set of `ranges`, in any order, overlapping or not.
    fn of(ranges: impl IntoIterator<Item = (u32, u32)>) -> Self {
        let mut ranges = ranges.into_iter().collect::<Vec<_>>();
        ranges.sort_unstable();
        let mut merged: Vec<(u32, u32)> = Vec::with_capacity(ranges.len());
        for (lo, hi) in ranges {
            match merged.last_mut() {
                Some(last) if lo <= last.1.saturating_add(1) => {
                    last.1 = last.1.max(hi);
                }
                _ => merged.push((lo, hi)),
            }
        }
        return Self(merged);
    }

    fn full() -> Self {
        return Self(vec![(0, CHAR_MAX)]);
    }

    fn above_ascii() -> Self {
        return Self(vec![(0x80, CHAR_MAX)]);
    }

    fn union(
        &self,
        that: &Self,
    ) -> Self {
        return Self::of(self.0.iter().chain(&that.0).copied());
    }

    fn complement(&self) -> Self {
        let mut ranges = Vec::with_capacity(self.0.len() + 1);
        let mut next = 0;
        for &(lo, hi) in &self.0 {
            if lo > next {
                ranges.push((next, lo - 1));
            }
            next = hi + 1;
        }
        if next <= CHAR_MAX {
            ranges.push((next, CHAR_MAX));
        }
        return Self(ranges);
    }

    fn minus(
        &self,
        that: &Self,
    ) -> Self {
        return self.complement().union(that).complement();
    }

    fn intersect(
        &self,
        that: &Self,
    ) -> Self {
        return self.complement().union(&that.complement()).complement();
    }

    fn is_empty(&self) -> bool {
        return self.0.is_empty();
    }

    fn is_subset(
        &self,
        that: &Self,
    ) -> bool {
        return self.minus(that).is_empty();
    }

    fn intersects(
        &self,
        that: &Self,
    ) -> bool {
        return !self.intersect(that).is_empty();
    }

    fn holds(
        &self,
        point: u32,
    ) -> bool {
        return self.0.iter().any(|&(lo, hi)| lo <= point && point <= hi);
    }

    /// `matches!(#code, ...)`: whether `code`, a `u32` code point, lies in
    /// the set; `false` for the empty set.
    fn condition(
        &self,
        code: &TokenStream,
    ) -> TokenStream {
        if self.is_empty() {
            return quote! { false };
        }
        let ranges = self.0.iter().map(|&(lo, hi)| {
            let (lo_literal, hi_literal) = (hex(lo), hex(hi));
            return match lo == hi {
                true => quote! { #lo_literal },
                false => quote! { #lo_literal..=#hi_literal },
            };
        });
        return quote! { ::core::matches!(#code, #(#ranges)|*) };
    }

    /// `&[(lo, hi), ...]`: the ranges as a `&'static [(u32, u32)]`.
    fn published(&self) -> TokenStream {
        let ranges = self.0.iter().map(|&(lo, hi)| {
            let (lo, hi) = (hex(lo), hex(hi));
            return quote! { (#lo, #hi) };
        });
        return quote! { &[#(#ranges),*] };
    }
}

/// `0x2F_u32`-style code point literals, unsuffixed.
fn hex(point: u32) -> proc_macro2::Literal {
    let text = format!("0x{point:X}");
    return text.parse().expect("a hexadecimal literal");
}

/// A member of `chars`, `forbid`, or `allow`: a `char` literal or a class.
#[derive(Clone)]
enum Member {
    Char(LitChar),
    Class(CharClass, Span),
}

impl Parse for Member {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(LitChar) {
            return Ok(Self::Char(input.parse()?));
        }
        let (class, span) = zz::parse_spanned_choice(input)?;
        return Ok(Self::Class(class, span));
    }
}

impl Member {
    fn set(&self) -> CharSet {
        return match self {
            Self::Char(it) => {
                let point = u32::from(it.value());
                CharSet::of([(point, point)])
            }
            Self::Class(class, _) => class.set(),
        };
    }

    fn span(&self) -> Span {
        return match self {
            Self::Char(it) => it.span(),
            Self::Class(_, span) => *span,
        };
    }

    /// The member as written, for diagnostics.
    fn spelled(&self) -> String {
        return match self {
            Self::Char(it) => it.to_token_stream().to_string(),
            Self::Class(class, _) => class.name().to_string(),
        };
    }
}

/// The members of `chars`, `forbid`, or `allow`, and the set they make.
#[derive(Clone)]
struct CharList {
    /// The span of the value after `key =`.
    span: Span,
    members: Vec<Member>,
    set: CharSet,
}

impl CharList {
    /// `member` or `[member, ...]`. Every member adds a character: a
    /// member another one already holds, a duplicate included, is an error
    /// at the later one, and so is an empty list.
    fn parse(
        key: Key,
        input: ParseStream,
    ) -> syn::Result<Self> {
        let span = input.span();
        let members = zz::one_or_list::<Member>(input)?.vec();
        if members.is_empty() {
            return span.fail(format!(
                "`{}` lists at least one character or class",
                key.name(),
            ));
        }
        let sets = members.iter().map(Member::set).vec();
        if let Some((index, holder)) = Self::first_held(&members, &sets) {
            let (member, holder) = (&members[index], &members[holder]);
            let message = match sets[index] == holder.set() {
                true => format!("duplicated `{}`", member.spelled()),
                false => format!(
                    "`{}` is already in `{}`",
                    member.spelled(),
                    holder.spelled(),
                ),
            };
            return member.span().fail(message);
        }
        let set = CharSet::of(sets.iter().flat_map(|it| it.0.iter().copied()));
        return Ok(Self { span, members, set });
    }

    /// The first member another one holds, and the first member holding
    /// it, by index: `j` holds `i` when `sets[i] ⊆ sets[j]`, an equal set
    /// only when `j` comes first. A character is held by a class with it
    /// or by an earlier equal character, and a class by another class
    /// (every class has more than one character), so each member is
    /// compared with the distinct classes and the first index of its
    /// character, not with every other member.
    fn first_held(
        members: &[Member],
        sets: &[CharSet],
    ) -> Option<(usize, usize)> {
        let mut first_char = HashMap::<u32, usize>::new();
        // Each class listed, at its first index.
        let mut classes = Vec::<(CharClass, usize)>::new();
        for (index, member) in members.iter().enumerate() {
            match member {
                Member::Char(it) => {
                    first_char.entry(u32::from(it.value())).or_insert(index);
                }
                Member::Class(class, _) => {
                    if !classes.iter().any(|it| it.0 == *class) {
                        classes.push((*class, index));
                    }
                }
            }
        }
        let classes = classes
            .into_iter()
            .map(|(class, first)| (class.set(), first))
            .vec();
        return members.iter().zip(sets).enumerate().find_map(
            |(index, (member, set))| {
                let by_char = match member {
                    Member::Char(it) => first_char
                        .get(&u32::from(it.value()))
                        .copied()
                        .filter(|first| *first < index),
                    Member::Class(..) => None,
                };
                let by_class = classes.iter().filter_map(|(them, first)| {
                    let held =
                        set.is_subset(them) && (set != them || *first < index);
                    return held.then_some(*first);
                });
                let holder = by_char.into_iter().chain(by_class).min()?;
                return Some((index, holder));
            },
        );
    }
}

/// `len = RANGE`: the byte lengths a text may have, one range of the
/// integral domain grammar.
#[derive(Clone)]
pub(crate) struct LenRange {
    lo: u64,
    /// The inclusive upper bound; `None` when open.
    hi: Option<u64>,
    /// The range as written, for messages.
    text: String,
}

impl Parse for LenRange {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let domain = input.parse::<Domain>()?;
        let span = domain.span;
        let text = domain.text().to_string();
        let Node::Atom(Atom {
            lens: None,
            test: Test::Range { lo, hi, inclusive },
            ..
        }) = &domain.root
        else {
            return span.fail(
                "`len` is one range of byte lengths, such as `1..=64` or `..256`",
            );
        };
        let lo = lo.as_ref().map(Self::bound).transpose()?.unwrap_or(0);
        let hi = match (hi, inclusive) {
            (None, _) => None,
            (Some(hi), true) => Some(Self::bound(hi)?),
            (Some(hi), false) => match Self::bound(hi)?.checked_sub(1) {
                Some(hi) => Some(hi),
                None => {
                    return span
                        .fail(format!("`len = {text}` admits no length"));
                }
            },
        };
        if hi.is_some_and(|hi| hi < lo) {
            return span.fail(format!("`len = {text}` admits no length"));
        }
        if lo == 0 && hi.is_none() {
            return span.fail(format!(
                "`len = {text}` admits every length; remove it"
            ));
        }
        return Ok(Self { lo, hi, text });
    }
}

impl LenRange {
    /// A bound: an integer literal, unsuffixed or `usize`, that fits `u64`.
    fn bound(bound: &Const) -> syn::Result<u64> {
        let message = "a `len` bound is a non-negative integer literal";
        let ConstKind::Int { value, suffix } = &bound.kind
        else {
            return bound.span.fail(message);
        };
        if !suffix.is_empty() && N::of(suffix) != Some(N::USIZ) {
            return bound.span.fail(message);
        }
        return match value {
            Int::NonNegative(value) => u64::try_from(*value)
                .or_else(|_| bound.span.fail("a `len` bound fits a `u64`")),
            Int::Negative(_) => bound.span.fail(message),
        };
    }

    fn admits(
        &self,
        length: u64,
    ) -> bool {
        return self.lo <= length && self.hi.is_none_or(|hi| length <= hi);
    }

    /// Whether `length`, a `usize` expression, lies in the range: the
    /// bounds that restrict, compared explicitly (`contains` is not
    /// `const`) and as `u64`, so a bound above a 32-bit `usize::MAX`
    /// compares as written.
    fn condition(
        &self,
        length: &TokenStream,
    ) -> TokenStream {
        let length = quote! { (#length as ::core::primitive::u64) };
        let lo = (self.lo > 0).then(|| {
            let lo = proc_macro2::Literal::u64_suffixed(self.lo);
            return quote! { #lo <= #length };
        });
        let hi = self.hi.map(|hi| {
            let hi = proc_macro2::Literal::u64_suffixed(hi);
            return quote! { #length <= #hi };
        });
        return lo
            .into_iter()
            .chain(hi)
            .reduce(|left, right| quote! { #left && #right })
            .expect("`len` admits not every length");
    }
}

/// A character constraint, in the order a rejected character is
/// attributed to them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CharRule {
    Chars,
    Forbid,
    Case,
}

impl CharRule {
    /// The key that writes it, which messages name.
    pub(crate) fn key(self) -> Key {
        return match self {
            Self::Chars => Key::Chars,
            Self::Forbid => Key::Forbid,
            Self::Case => Key::Case,
        };
    }

    /// Its variant in the generated error of `error = Name`.
    pub(crate) fn variant(self) -> Ident {
        return match self {
            Self::Chars => format_ident!("Chars"),
            Self::Forbid => format_ident!("Forbid"),
            Self::Case => format_ident!("Case"),
        };
    }

    /// The number the character scan returns for it.
    fn code(self) -> u8 {
        return self as u8;
    }
}

/// `parsed = T`: the text parses as `T` by `FromStr` (ADR 0033).
#[derive(Clone)]
pub(crate) struct Parsed {
    pub(crate) ty: Type,
    /// `T`'s last segment, which messages name.
    name: String,
}

impl Parse for Parsed {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ty = input.parse::<Type>()?;
        let name = match zz::peeled(&ty) {
            Type::Path(path) if path.qself.is_none() => path
                .path
                .segments
                .last()
                .map(|it| it.ident.unraw().to_string()),
            _ => None,
        };
        let Some(name) = name
        else {
            return ty.fail("`parsed` takes the path of a `FromStr` type");
        };
        return Ok(Self { ty, name });
    }
}

impl Parsed {
    /// `not a SocketAddr`, `not an Ipv4Addr`, `not an f64`.
    pub(crate) fn verdict(&self) -> String {
        let name = &self.name;
        let vowel = name.starts_with([
            'A',
            'E',
            'I',
            'O',
            'a',
            'e',
            'i',
            'o',
        ]);
        let article = match vowel || F::of(name).is_some() {
            true => "an",
            false => "a",
        };
        return format!("not {article} {name}");
    }

    /// `<T as FromStr>::from_str(#text)`.
    pub(crate) fn parse_call(
        &self,
        text: &TokenStream,
    ) -> TokenStream {
        let ty = &self.ty;
        return quote! { <#ty as ::core::str::FromStr>::from_str(#text) };
    }

    /// `<T as FromStr>::Err`.
    pub(crate) fn error(&self) -> TokenStream {
        let ty = &self.ty;
        return quote! { <#ty as ::core::str::FromStr>::Err };
    }
}

/// What failed, for the code that reports it, with its context as
/// expressions: the length found, the rejected character and its byte
/// offset, or the `FromStr` error.
pub(crate) enum Rejection {
    Length {
        length: TokenStream,
    },
    Character {
        rule: CharRule,
        character: TokenStream,
        offset: TokenStream,
    },
    Parsed {
        error: TokenStream,
    },
}

/// The declarative constraints of a text and its `parsed` type.
#[derive(Clone, Default)]
pub(crate) struct Constraints {
    len: Option<LenRange>,
    chars: Option<CharList>,
    forbid: Option<CharList>,
    allow: Option<CharList>,
    case: Option<(Case, Span)>,
    pub(crate) parsed: Option<Parsed>,
    /// `rules()`, computed at its first use.
    rules: OnceCell<Vec<(CharRule, CharSet)>>,
    /// `accepted()`, computed at its first use.
    accepted: OnceCell<Option<CharSet>>,
}

impl Constraints {
    /// Parses the value of one of the keys; `false` for any other key.
    pub(crate) fn parse_attr(
        &mut self,
        key: Key,
        input: ParseStream,
    ) -> syn::Result<bool> {
        match key {
            Key::Len => self.len = Some(input.parse()?),
            Key::Chars => self.chars = Some(CharList::parse(key, input)?),
            Key::Forbid => self.forbid = Some(CharList::parse(key, input)?),
            Key::Allow => self.allow = Some(CharList::parse(key, input)?),
            Key::Case => self.case = Some(zz::parse_spanned_choice(input)?),
            Key::Parsed => self.parsed = Some(input.parse()?),
            _ => return Ok(false),
        }
        self.rules.take();
        self.accepted.take();
        return Ok(true);
    }

    /// Whether `key` is one of the keys.
    pub(crate) fn takes(key: Key) -> bool {
        return matches!(
            key,
            Key::Len
                | Key::Chars
                | Key::Forbid
                | Key::Allow
                | Key::Case
                | Key::Parsed
        );
    }

    /// The checks across keys: every key and every `chars` and `forbid`
    /// member changes what the others admit, and `allow` lists only
    /// exceptions to `forbid`.
    pub(crate) fn check(&self) -> syn::Result<()> {
        if let Some(allow) = &self.allow {
            let Some(forbid) = &self.forbid
            else {
                return allow.span.fail(
                    "`allow` lists exceptions to `forbid`; add `forbid` or \
                    remove `allow`",
                );
            };
            for member in &allow.members {
                if !member.set().is_subset(&forbid.set) {
                    return member.span().fail(format!(
                        "`{}` is not in `forbid`; `allow` lists exceptions \
                        to it",
                        member.spelled(),
                    ));
                }
            }
        }
        let admitted = self.chars.as_ref().map_or_else(CharSet::full, |it| {
            return it.set.clone();
        });
        if let Some(forbid) = &self.forbid {
            if let Some(chars) = &self.chars {
                for member in &forbid.members {
                    if !member.set().intersects(&chars.set) {
                        return member.span().fail(format!(
                            "`{}` is not in `chars`; `forbid` would reject \
                            nothing",
                            member.spelled(),
                        ));
                    }
                }
            }
            if !self.forbidden().intersects(&admitted) {
                return forbid.span.fail(
                    "`forbid` rejects nothing the other constraints admit; \
                    remove it",
                );
            }
            self.check_forbid_members(forbid, &admitted)?;
        }
        let admitted = admitted.minus(&self.forbidden());
        if let Some((case, span)) = &self.case
            && !case.rejected().intersects(&admitted)
        {
            return span.fail(format!(
                "`case = {}` rejects nothing the other constraints admit; \
                remove it",
                case.name(),
            ));
        }
        if let Some(accepted) = self.accepted()
            && accepted.is_empty()
        {
            let span = self.rule_span().expect("a character constraint");
            return span.fail(
                "the character constraints admit no character, only the \
                empty text",
            );
        }
        return self.check_chars_members();
    }

    /// Every `forbid` member rejects a character `chars` admits and
    /// `allow` does not except; `admitted` is what `chars` admits.
    fn check_forbid_members(
        &self,
        forbid: &CharList,
        admitted: &CharSet,
    ) -> syn::Result<()> {
        let allowed = self
            .allow
            .as_ref()
            .map_or_else(|| CharSet::of([]), |it| it.set.clone());
        for member in &forbid.members {
            let set = member.set();
            if set.minus(&allowed).intersects(admitted) {
                continue;
            }
            let place = match set.is_subset(&allowed) {
                true => "in `allow`",
                false => "in `allow` wherever `chars` admits it",
            };
            return member.span().fail(format!(
                "`{}` is {place}; `forbid` would reject nothing",
                member.spelled(),
            ));
        }
        return Ok(());
    }

    /// Every `chars` member admits a character that `forbid` (without
    /// `allow`) and `case` do not reject.
    fn check_chars_members(&self) -> syn::Result<()> {
        let Some(chars) = &self.chars
        else {
            return Ok(());
        };
        let forbidden = self.forbidden();
        let case = self.case.as_ref().map(|(case, _)| case);
        let other_case = case.map_or_else(
            || CharSet::of([]),
            |it| {
                return it.rejected();
            },
        );
        for member in &chars.members {
            let set = member.set();
            if !set.minus(&forbidden).minus(&other_case).is_empty() {
                continue;
            }
            let case = case.map(|it| format!("`case = {}`", it.name()));
            let by = match (set.is_subset(&forbidden), case) {
                (true, _) => "`forbid`".to_string(),
                (false, Some(case)) if set.is_subset(&other_case) => case,
                (false, Some(case)) => format!("`forbid` and {case} together"),
                (false, None) => {
                    unreachable!("only `forbid` and `case` reject")
                }
            };
            return member.span().fail(format!(
                "`{}` is rejected by {by}; `chars` would admit nothing by it",
                member.spelled(),
            ));
        }
        return Ok(());
    }

    /// What `forbid` rejects: its members without `allow`'s.
    fn forbidden(&self) -> CharSet {
        let forbid = self
            .forbid
            .as_ref()
            .map_or_else(|| CharSet::of([]), |it| it.set.clone());
        return match &self.allow {
            Some(allow) => forbid.minus(&allow.set),
            None => forbid,
        };
    }

    /// The span of the first character constraint, for diagnostics.
    fn rule_span(&self) -> Option<Span> {
        let lists = [
            &self.chars,
            &self.forbid,
        ];
        return lists
            .into_iter()
            .flatten()
            .map(|it| it.span)
            .chain(self.case.as_ref().map(|(_, span)| *span))
            .next();
    }

    /// The character constraints present, in attribution order, each
    /// with the characters it rejects.
    fn rules(&self) -> &[(CharRule, CharSet)] {
        return self.rules.get_or_init(|| {
            let chars = self
                .chars
                .as_ref()
                .map(|it| (CharRule::Chars, it.set.complement()));
            let forbid = self
                .forbid
                .as_ref()
                .map(|_| (CharRule::Forbid, self.forbidden()));
            let case = self
                .case
                .as_ref()
                .map(|(case, _)| (CharRule::Case, case.rejected()));
            return chars.into_iter().chain(forbid).chain(case).collect();
        });
    }

    /// The characters a text may hold; `None` without a character
    /// constraint, where it may hold every one.
    pub(crate) fn accepted(&self) -> Option<&CharSet> {
        return self
            .accepted
            .get_or_init(|| {
                let rules = self.rules();
                if rules.is_empty() {
                    return None;
                }
                let rejected = CharSet::of(
                    rules.iter().flat_map(|(_, it)| it.0.iter().copied()),
                );
                return Some(rejected.complement());
            })
            .as_ref();
    }

    /// Whether a key constrains the text itself: `len` or a character
    /// constraint, everything but `parsed`.
    pub(crate) fn declares(&self) -> bool {
        return self.len.is_some() || !self.rules().is_empty();
    }

    /// Whether any key is given.
    pub(crate) fn any(&self) -> bool {
        return self.declares() || self.parsed.is_some();
    }

    /// Whether the declarative constraints admit `""`: every character
    /// constraint does, so `len` decides.
    pub(crate) fn admits_empty(&self) -> bool {
        return self.len.as_ref().is_none_or(|it| it.admits(0));
    }

    /// The keys that reject, in message order: `len`, then the character
    /// constraints. `allow` rejects nothing, and `parsed` has its own
    /// verdict.
    pub(crate) fn rejecting_keys(&self) -> Vec<Key> {
        let len = self.len.as_ref().map(|_| Key::Len);
        let rules = self.rules().iter().map(|(rule, _)| rule.key());
        return len.into_iter().chain(rules).collect();
    }

    /// The verdict of a length rejection: `not in 3..=30`.
    pub(crate) fn length_verdict(&self) -> Option<String> {
        return self.len.as_ref().map(|it| format!("not in {}", it.text));
    }

    /// The character constraints present, in attribution order.
    pub(crate) fn char_rules(&self) -> Vec<CharRule> {
        return self.rules().iter().map(|(rule, _)| *rule).collect();
    }

    /// The private character scan and its cold report; nothing without a
    /// character constraint.
    ///
    /// - `const fn #scan(value: &str, from: usize) -> Option<usize>`: the
    ///   byte offset of the first character from `from` on (a character
    ///   boundary) that the character constraints reject. One pass over
    ///   the bytes, each looked up in a `const` table of 256 entries
    ///   (`byte_table`): pass, reject, or (a leading byte above ASCII
    ///   where the accepted set holds some characters there and not
    ///   others) decode the character and match its code point.
    /// - `const fn #report(value: &str, offset: usize) -> (char, u8)`,
    ///   `#[cold]`: the character at a rejected offset and the code of the
    ///   rule that rejects it (`CharRule::code`), for an error that names
    ///   them. It decodes only where a character above ASCII can be
    ///   rejected.
    pub(crate) fn scan_fns(
        &self,
        scan: &Ident,
        report: &Ident,
    ) -> TokenStream {
        let Some(accepted) = self.accepted()
        else {
            return TokenStream::new();
        };
        let above = accepted.intersect(&CharSet::above_ascii());
        let decodes = !above.is_empty() && above != CharSet::above_ascii();
        let table = Self::byte_table(accepted, &above, decodes);
        let some_offset = quote! {
            return ::core::option::Option::Some(__offset);
        };
        let step = match decodes {
            false => quote! {
                if TABLE[__byte as ::core::primitive::usize] != 0 {
                    #some_offset
                }
                __offset += 1;
            },
            true => {
                let decode = Self::decode();
                let admitted = above.condition(&quote! { __code });
                quote! {
                    match TABLE[__byte as ::core::primitive::usize] {
                        0 => __offset += 1,
                        1 => {
                            #some_offset
                        }
                        _ => {
                            let (__code, __width) = #decode;
                            if !#admitted {
                                #some_offset
                            }
                            __offset += __width;
                        }
                    }
                }
            }
        };
        let classify = self.classify(&quote! { __code });
        // A rejected character above ASCII is decoded, unless every one
        // there passes.
        let named = match above == CharSet::above_ascii() {
            true => quote! {
                let __code = __byte as ::core::primitive::u32;
                return (__byte as ::core::primitive::char, #classify);
            },
            false => quote! {
                // Cold, so decoded by a short loop: the leading byte's
                // ones count the bytes, its bits after them start the code
                // point, and each continuation byte adds six bits.
                let mut __code = __byte as ::core::primitive::u32;
                if __byte >= 0x80 {
                    let __width = __byte.leading_ones() as ::core::primitive::usize;
                    __code &= 0x7F >> __width;
                    let mut __index = 1;
                    while __index < __width {
                        __code = (__code << 6) | (__bytes[__offset + __index] as ::core::primitive::u32 & 0x3F);
                        __index += 1;
                    }
                }
                let __character = match ::core::char::from_u32(__code) {
                    ::core::option::Option::Some(__character @ _) => __character,
                    ::core::option::Option::None => {
                        ::core::panic!("typekin text decoding invariant violated")
                    }
                };
                return (__character, #classify);
            },
        };
        return quote! {
            /// The byte offset of the first character from the offset on
            /// that the character constraints reject.
            #[inline]
            const fn #scan(__value: &::core::primitive::str, mut __offset: ::core::primitive::usize) -> ::core::option::Option<::core::primitive::usize> {
                const TABLE: [::core::primitive::u8; 256] = *#table;
                let __bytes = __value.as_bytes();
                while __offset < __bytes.len() {
                    let __byte = __bytes[__offset];
                    #step
                }
                return ::core::option::Option::None;
            }

            /// The character at the offset the scan rejected, and
            /// the constraint that rejects it (`0` chars, `1` forbid, `2`
            /// case).
            #[cold]
            const fn #report(__value: &::core::primitive::str, __offset: ::core::primitive::usize) -> (::core::primitive::char, ::core::primitive::u8) {
                let __bytes = __value.as_bytes();
                let __byte = __bytes[__offset];
                #named
            }
        };
    }

    /// The scan's table, `[u8; 256]` by byte as one byte string literal
    /// (one token, not 256): `0` passes, `1` rejects, `2` (only where it
    /// `decodes`) decodes. An ASCII byte is its character; a byte above
    /// ASCII passes where every character there does, and rejects where
    /// none does.
    fn byte_table(
        accepted: &CharSet,
        above: &CharSet,
        decodes: bool,
    ) -> proc_macro2::Literal {
        let high = match (decodes, above.is_empty()) {
            (true, _) => 2_u8,
            (false, true) => 1,
            (false, false) => 0,
        };
        let entries = (0..=0xFF_u32)
            .map(|byte| {
                return match byte < 0x80 {
                    true => u8::from(!accepted.holds(byte)),
                    false => high,
                };
            })
            .vec();
        return proc_macro2::Literal::byte_string(&entries);
    }

    /// `(code, width)`: the code point and byte width of the character
    /// whose leading byte, above ASCII, is `__byte` at `__offset` in
    /// `__bytes`.
    fn decode() -> TokenStream {
        return quote! {
            if __byte < 0xE0 {
                (
                    ((__byte as ::core::primitive::u32 & 0x1F) << 6)
                        | (__bytes[__offset + 1] as ::core::primitive::u32 & 0x3F),
                    2,
                )
            }
            else if __byte < 0xF0 {
                (
                    ((__byte as ::core::primitive::u32 & 0x0F) << 12)
                        | ((__bytes[__offset + 1] as ::core::primitive::u32 & 0x3F) << 6)
                        | (__bytes[__offset + 2] as ::core::primitive::u32 & 0x3F),
                    3,
                )
            }
            else {
                (
                    ((__byte as ::core::primitive::u32 & 0x07) << 18)
                        | ((__bytes[__offset + 1] as ::core::primitive::u32 & 0x3F) << 12)
                        | ((__bytes[__offset + 2] as ::core::primitive::u32 & 0x3F) << 6)
                        | (__bytes[__offset + 3] as ::core::primitive::u32 & 0x3F),
                    4,
                )
            }
        };
    }

    /// The code of the rule that rejects `code`, a rejected code point:
    /// the first rule in attribution order whose set holds it.
    fn classify(
        &self,
        code: &TokenStream,
    ) -> TokenStream {
        let rules = self.rules();
        let ((last, _), rest) = rules.split_last().expect("a character rule");
        let last = proc_macro2::Literal::u8_unsuffixed(last.code());
        return rest.iter().rev().fold(
            quote! { #last },
            |otherwise, (rule, set)| {
                let condition = set.condition(code);
                let rule = proc_macro2::Literal::u8_unsuffixed(rule.code());
                return quote! {
                    if #condition {
                        #rule
                    }
                    else {
                        #otherwise
                    }
                };
            },
        );
    }

    /// The declarative conjuncts on `value`, a `&str` whose characters
    /// before the byte offset `from` are known to pass: the length, then
    /// no rejected character from `from` on.
    pub(crate) fn declared_conditions(
        &self,
        scan: &Ident,
        value: &TokenStream,
        from: &TokenStream,
    ) -> Vec<TokenStream> {
        let length = self
            .len
            .as_ref()
            .map(|it| it.condition(&quote! { (#value).len() }));
        let characters = self.accepted().map(|_| {
            return quote! {
                ::core::option::Option::is_none(&Self::#scan(#value, #from))
            };
        });
        return length.into_iter().chain(characters).collect();
    }

    /// `parsed`'s conjunct on `value`, a `&str`.
    pub(crate) fn parsed_condition(
        &self,
        value: &TokenStream,
    ) -> Option<TokenStream> {
        let parsed = self.parsed.as_ref()?;
        let from_str = parsed.parse_call(value);
        return Some(quote! { ::core::result::Result::is_ok(&#from_str) });
    }

    /// Statements that check `value`, a `&str` whose characters before
    /// the byte offset `from` are known to pass, in order (length,
    /// characters from `from` on, `parsed`) and return `fail(rejection)`
    /// at the first rejection. `scan` and `report` are `scan_fns`'.
    pub(crate) fn rejections(
        &self,
        (scan, report): (&Ident, &Ident),
        value: &TokenStream,
        from: &TokenStream,
        fail: impl Fn(Rejection) -> TokenStream,
    ) -> TokenStream {
        let length = self.len.as_ref().map(|it| {
            let length = quote! { (#value).len() };
            let condition = it.condition(&length);
            let fail = fail(Rejection::Length { length });
            return quote! {
                if !(#condition) {
                    return #fail;
                }
            };
        });
        let characters = self.accepted().map(|_| {
            let found = |rule| {
                return fail(Rejection::Character {
                    rule,
                    character: quote! { __found.0 },
                    offset: quote! { __offset },
                });
            };
            let rules = self.char_rules();
            let failed = match rules.as_slice() {
                [only] => found(*only),
                [rest @ .., last] => {
                    let arms = rest.iter().map(|rule| {
                        let code = proc_macro2::Literal::u8_unsuffixed(rule.code());
                        let fail = found(*rule);
                        return quote! { #code => #fail, };
                    });
                    let last = found(*last);
                    quote! {
                        match __found.1 {
                            #(#arms)*
                            _ => #last,
                        }
                    }
                }
                [] => unreachable!("a character constraint is present"),
            };
            return quote! {
                if let ::core::option::Option::Some(__offset @ _) = Self::#scan(#value, #from) {
                    let __found = Self::#report(#value, __offset);
                    return #failed;
                }
            };
        });
        let parsed = self.parsed_rejection(value, &fail);
        return length.into_iter().chain(characters).chain(parsed).collect();
    }

    /// The statement that checks `parsed` on `value`, a `&str`, and
    /// returns `fail(rejection)` where it does not parse.
    pub(crate) fn parsed_rejection(
        &self,
        value: &TokenStream,
        fail: impl Fn(Rejection) -> TokenStream,
    ) -> Option<TokenStream> {
        let parsed = self.parsed.as_ref()?;
        let from_str = parsed.parse_call(value);
        let fail = fail(Rejection::Parsed {
            error: quote! { __error },
        });
        return Some(quote! {
            if let ::core::result::Result::Err(__error @ _) = #from_str {
                return #fail;
            }
        });
    }

    /// The inclusive length bounds a text's values have, as published in
    /// `TEXT_LENGTH: (u64, u64)`: a bound above a 32-bit `usize::MAX`
    /// stays as written.
    pub(crate) fn published_length(&self) -> TokenStream {
        let (lo, hi) = match &self.len {
            Some(len) => (len.lo, len.hi),
            None => (0, None),
        };
        let lo = proc_macro2::Literal::u64_suffixed(lo);
        let hi = match hi {
            Some(hi) => {
                proc_macro2::Literal::u64_suffixed(hi).into_token_stream()
            }
            None => {
                quote! { ::core::primitive::usize::MAX as ::core::primitive::u64 }
            }
        };
        return quote! { (#lo, #hi) };
    }

    /// The characters a text's values hold, as published in
    /// `__TYPEKIN_TEXT_V1_CHARS: &[(u32, u32)]`.
    pub(crate) fn published_chars(&self) -> TokenStream {
        return self
            .accepted()
            .map_or_else(|| CharSet::full().published(), CharSet::published);
    }

    /// Whether the published length and characters of `source` lie in
    /// these constraints, as a constant expression; `true` for what is
    /// unconstrained here. `length` and `chars` are the source's
    /// published constants.
    pub(crate) fn implied_shape(
        &self,
        length: &TokenStream,
        chars: &TokenStream,
    ) -> TokenStream {
        let length = self.len.as_ref().map(|len| {
            let lo = (len.lo > 0).then(|| {
                let lo = proc_macro2::Literal::u64_suffixed(len.lo);
                return quote! { #lo <= #length.0 };
            });
            let hi = len.hi.map(|hi| {
                let hi = proc_macro2::Literal::u64_suffixed(hi);
                return quote! { #length.1 <= #hi };
            });
            return lo
                .into_iter()
                .chain(hi)
                .reduce(|left, right| quote! { #left && #right })
                .expect("`len` admits not every length");
        });
        let chars = self.accepted().map(|accepted| {
            let accepted = accepted.published();
            return quote! {
                {
                    // Each source range lies in one target range: the
                    // target's are maximal, so their union holds it only
                    // then.
                    const fn covered(
                        __source: &[(::core::primitive::u32, ::core::primitive::u32)],
                        __target: &[(::core::primitive::u32, ::core::primitive::u32)],
                    ) -> ::core::primitive::bool {
                        let mut __index = 0;
                        while __index < __source.len() {
                            let (lo, hi) = __source[__index];
                            let mut __inner = 0;
                            let mut __found = false;
                            while __inner < __target.len() {
                                if __target[__inner].0 <= lo && hi <= __target[__inner].1 {
                                    __found = true;
                                }
                                __inner += 1;
                            }
                            if !__found {
                                return false;
                            }
                            __index += 1;
                        }
                        return true;
                    }
                    covered(#chars, #accepted)
                }
            };
        });
        return length
            .into_iter()
            .chain(chars)
            .reduce(|left, right| quote! { (#left) && (#right) })
            .unwrap_or_else(|| quote! { true });
    }
}
