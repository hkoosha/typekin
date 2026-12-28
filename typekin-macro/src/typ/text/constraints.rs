//! The rules of a text type (ADR 0032, ADR 0033):
//!
//! - `len = 1..=8`: how many bytes the text can have.
//! - `chars = [ascii_digit, '-']`: only these characters.
//! - `forbid = ['/', ascii_control]`: none of these characters.
//! - `allow = '-'`: exceptions to `forbid`.
//! - `case = lower`: no `A` to `Z`.
//! - `parsed = IpAddr`: it must be possible to read the text as this type.
//!
//! `chars`, `forbid`, `allow` and `case` all say something about characters. So
//! the macro combines them to a single set of allowed characters (`accepted`).
//! Rules that make no sense are an error, for example `forbid = 'b'` if `chars`
//! doesn't contain `b` anyway.
//!
//! # How characters are checked
//!
//! The generated code looks at each byte once. A table with 256 entries says
//! what to do with it: go on, stop, or look closer. The last one is only needed
//! for characters that are not ASCII, because they have several bytes.

use std::cell::OnceCell;
use std::collections::HashMap;

use proc_macro2::{
    Ident,
    Literal,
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
use crate::zmachinery::hide::{
    anchor_type,
    as_written,
};
use crate::zmachinery::lib::{
    self as zz,
    Key,
    Named,
    assert_in_order,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
};
use crate::zmachinery::values::{
    F,
    Int,
    N,
};

/// The largest `char`.
const CHAR_MAX: u32 = 0x10_FFFF;

/// A named group of characters. Each one is named like the method of `char`:
/// `ascii_digit` is `char::is_ascii_digit`.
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

assert_in_order!(CharClass::TABLE, 0);

impl CharClass {
    /// Whether the character is in the group.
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

    /// The characters of the group.
    fn set(self) -> CharSet {
        let points = (0..=0x7F_u8).filter(|it| self.holds(*it));
        return CharSet::of(points.map(|it| (u32::from(it), u32::from(it))));
    }
}

/// `case = lower` or `case = upper`.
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

assert_in_order!(Case::TABLE, 0);

impl Case {
    /// The letters that are not allowed. For `lower` these are `A` to `Z`.
    fn rejected(self) -> CharSet {
        return match self {
            Self::Lower => CharClass::AsciiUppercase.set(),
            Self::Upper => CharClass::AsciiLowercase.set(),
        };
    }
}

/// A set of characters, stored as ranges of numbers. They are sorted and don't
/// touch. Some numbers are not a valid `char`, but that doesn't matter here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CharSet(Vec<(u32, u32)>);

impl CharSet {
    /// The set of these ranges. They can overlap and be in any order.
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

    /// No character.
    fn empty() -> Self {
        return Self(Vec::new());
    }

    /// Every character.
    fn full() -> Self {
        return Self(vec![(0, CHAR_MAX)]);
    }

    /// Every character that is not ASCII.
    fn above_ascii() -> Self {
        return Self(vec![(0x80, CHAR_MAX)]);
    }

    /// Characters in one of them.
    fn union(
        &self,
        that: &Self,
    ) -> Self {
        return Self::of(self.0.iter().chain(&that.0).copied());
    }

    /// Characters that are not in it.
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

    /// Characters that are only in the first one.
    fn minus(
        &self,
        that: &Self,
    ) -> Self {
        return self.complement().union(that).complement();
    }

    /// Characters in both.
    fn intersect(
        &self,
        that: &Self,
    ) -> Self {
        return self.complement().union(&that.complement()).complement();
    }

    /// Whether there is no character in it.
    fn is_empty(&self) -> bool {
        return self.0.is_empty();
    }

    /// Whether all of them are in `that` too.
    fn is_subset(
        &self,
        that: &Self,
    ) -> bool {
        return self.minus(that).is_empty();
    }

    /// Whether some of them are in `that` too.
    fn intersects(
        &self,
        that: &Self,
    ) -> bool {
        return !self.intersect(that).is_empty();
    }

    /// Whether the character is in it.
    fn holds(
        &self,
        point: u32,
    ) -> bool {
        return self.0.iter().any(|&(lo, hi)| lo <= point && point <= hi);
    }

    /// The code that tests a character. `code` is its number.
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

    /// The ranges as code, for the domain that the type publishes.
    fn published(&self) -> TokenStream {
        let ranges = self.0.iter().map(|&(lo, hi)| {
            let (lo, hi) = (hex(lo), hex(hi));
            return quote! { #lo..=#hi };
        });
        return quote! { &[#(#ranges),*] };
    }
}

/// A number as `0x2F`.
fn hex(point: u32) -> Literal {
    let text = format!("0x{point:X}");
    return text.parse().expect("a hexadecimal literal");
}

/// An entry of `chars`, `forbid` or `allow`: a character or a named group.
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
    /// Its characters.
    fn set(&self) -> CharSet {
        return match self {
            Self::Char(it) => {
                let point = u32::from(it.value());
                CharSet::of([(point, point)])
            }
            Self::Class(class, _) => class.set(),
        };
    }

    /// Where it was written.
    fn span(&self) -> Span {
        return match self {
            Self::Char(it) => it.span(),
            Self::Class(_, span) => *span,
        };
    }

    /// The entry as you wrote it.
    fn spelled(&self) -> String {
        return match self {
            Self::Char(it) => it.to_token_stream().to_string(),
            Self::Class(class, _) => class.name().to_string(),
        };
    }
}

/// The value of `chars`, `forbid` or `allow`.
#[derive(Clone)]
struct CharList {
    /// Where it was written, for errors.
    span: Span,
    members: Vec<Member>,
    set: CharSet,
}

impl CharList {
    /// Reads `'a'` or `['a', ascii_digit]`. It is an error if an entry says
    /// nothing new, or if there is none.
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

    /// The characters of a list. None if there is no list.
    fn set_of(list: &Option<Self>) -> CharSet {
        return list
            .as_ref()
            .map_or_else(CharSet::empty, |it| it.set.clone());
    }

    /// The list as you wrote it.
    fn spelled(&self) -> String {
        let members = self.members.iter().map(Member::spelled).vec();
        return match &members[..] {
            [member] => member.clone(),
            _ => format!("[{}]", members.join(", ")),
        };
    }

    /// Looks for an entry that says nothing new, such as `'a'` in
    /// `['a', ascii]`. Returns its position, and that of the entry that already
    /// contains it.
    fn first_held(
        members: &[Member],
        sets: &[CharSet],
    ) -> Option<(usize, usize)> {
        let mut first_char = HashMap::<u32, usize>::new();
        // Each group, and where it is first.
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

/// `len = …`
#[derive(Clone)]
pub(crate) struct LenRange {
    /// The smallest length.
    lo: u64,
    /// The largest length. `None` if there is no limit.
    hi: Option<u64>,
    /// The range as you wrote it.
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
    /// Reads one end of the range.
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

    /// Whether this length is allowed.
    fn admits(
        &self,
        length: u64,
    ) -> bool {
        return self.lo <= length && self.hi.is_none_or(|hi| length <= hi);
    }

    /// The code that tests a length. It compares with an `u64`, because on a
    /// 32-bit computer the limit may not fit into a `usize`.
    fn condition(
        &self,
        length: &TokenStream,
    ) -> TokenStream {
        let length = quote! { (#length as ::core::primitive::u64) };
        let lo = (self.lo > 0).then(|| {
            let lo = Literal::u64_suffixed(self.lo);
            return quote! { #lo <= #length };
        });
        let hi = self.hi.map(|hi| {
            let hi = Literal::u64_suffixed(hi);
            return quote! { #length <= #hi };
        });
        return lo
            .into_iter()
            .chain(hi)
            .reduce(|left, right| quote! { #left && #right })
            .expect("`len` admits not every length");
    }
}

/// A rule about characters. If a character breaks several of them, the first
/// one here is reported.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CharRule {
    Chars,
    Forbid,
    Case,
}

impl CharRule {
    /// The setting it belongs to.
    pub(crate) fn key(self) -> Key {
        return match self {
            Self::Chars => Key::Chars,
            Self::Forbid => Key::Forbid,
            Self::Case => Key::Case,
        };
    }

    /// Its name in the error type.
    pub(crate) fn variant(self) -> Ident {
        return match self {
            Self::Chars => format_ident!("Chars"),
            Self::Forbid => format_ident!("Forbid"),
            Self::Case => format_ident!("Case"),
        };
    }

    /// A number for it, which the generated code uses.
    fn code(self) -> u8 {
        return self as u8;
    }
}

/// `parsed = …` (ADR 0033)
#[derive(Clone)]
pub(crate) struct Parsed {
    pub(crate) ty: Type,
    /// The type without its path, for error messages.
    name: String,
    /// The type as you wrote it.
    written: String,
}

impl Parse for Parsed {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ty = input.parse::<Type>()?;
        let names = match zz::peeled(&ty) {
            Type::Path(path) if path.qself.is_none() => {
                path.path.segments.last().map(|it| {
                    let name = it.ident.unraw().to_string();
                    return (name, as_written(&path.path));
                })
            }
            _ => None,
        };
        let Some((name, written)) = names
        else {
            return ty.fail("`parsed` takes the path of a `FromStr` type");
        };
        return Ok(Self { ty, name, written });
    }
}

impl Parsed {
    /// What is wrong with a text that can't be read: `not a SocketAddr` or
    /// `not an Ipv4Addr`.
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

    /// The code that reads the text.
    pub(crate) fn parse_call(
        &self,
        text: &TokenStream,
    ) -> TokenStream {
        let ty = self.anchored();
        return quote! { <#ty as ::core::str::FromStr>::from_str(#text) };
    }

    /// The error type of that code.
    pub(crate) fn error(&self) -> TokenStream {
        let ty = self.anchored();
        return quote! { <#ty as ::core::str::FromStr>::Err };
    }

    /// The type as the generated code has to write it. The path can differ if
    /// the code is in another module.
    pub(crate) fn anchored(&self) -> Type {
        return anchor_type(&self.ty);
    }
}

/// Why a text is not valid, with the code for the details.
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

/// All rules of a text type.
#[derive(Clone, Default)]
pub(crate) struct Constraints {
    len: Option<LenRange>,
    chars: Option<CharList>,
    forbid: Option<CharList>,
    allow: Option<CharList>,
    case: Option<(Case, Span)>,
    pub(crate) parsed: Option<Parsed>,
    /// The result of `rules()`, once it is known.
    rules: OnceCell<Vec<(CharRule, CharSet)>>,
    /// The result of `accepted()`, once it is known.
    accepted: OnceCell<Option<CharSet>>,
}

impl Constraints {
    /// Reads one setting. `false` if it is not one of these.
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

    /// All rules as you wrote them.
    pub(crate) fn written(&self) -> Vec<String> {
        let list = |it: &Option<CharList>| it.as_ref().map(CharList::spelled);
        let case = self.case.as_ref().map(|(it, _)| it.name().to_string());
        let values = [
            (Key::Len, self.len.as_ref().map(|it| it.text.clone())),
            (Key::Chars, list(&self.chars)),
            (Key::Forbid, list(&self.forbid)),
            (Key::Allow, list(&self.allow)),
            (Key::Case, case),
            (
                Key::Parsed,
                self.parsed.as_ref().map(|it| it.written.clone()),
            ),
        ];
        return values
            .into_iter()
            .filter_map(|(key, value)| {
                return value.map(|it| format!("{} = {it}", key.name()));
            })
            .collect();
    }

    /// Whether this setting is one of the rules.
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

    /// Stops the build if a rule changes nothing, or if no character is left.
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

    /// The same for each entry of `forbid`. `admitted` are the characters of
    /// `chars`.
    fn check_forbid_members(
        &self,
        forbid: &CharList,
        admitted: &CharSet,
    ) -> syn::Result<()> {
        let allowed = CharList::set_of(&self.allow);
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

    /// The same for each entry of `chars`.
    fn check_chars_members(&self) -> syn::Result<()> {
        let Some(chars) = &self.chars
        else {
            return Ok(());
        };
        let forbidden = self.forbidden();
        let case = self.case.as_ref().map(|(case, _)| case);
        let other_case = case.map_or_else(CharSet::empty, |it| it.rejected());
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

    /// The characters of `forbid` without those of `allow`.
    fn forbidden(&self) -> CharSet {
        return CharList::set_of(&self.forbid)
            .minus(&CharList::set_of(&self.allow));
    }

    /// Where the first rule about characters was written.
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

    /// The rules about characters, and what each of them rejects.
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

    /// All characters that are allowed. `None` if there is no rule about them.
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

    /// Whether there is any rule except `parsed`.
    pub(crate) fn declares(&self) -> bool {
        return self.len.is_some() || !self.rules().is_empty();
    }

    /// Whether there is any rule.
    pub(crate) fn any(&self) -> bool {
        return self.declares() || self.parsed.is_some();
    }

    /// Whether `""` is valid. Only `len` can reject it, because there is no
    /// character in it.
    pub(crate) fn admits_empty(&self) -> bool {
        return self.len.as_ref().is_none_or(|it| it.admits(0));
    }

    /// The settings that can reject a text, for error messages. `allow` can't,
    /// and `parsed` has its own message.
    pub(crate) fn rejecting_keys(&self) -> Vec<Key> {
        let len = self.len.as_ref().map(|_| Key::Len);
        let rules = self.rules().iter().map(|(rule, _)| rule.key());
        return len.into_iter().chain(rules).collect();
    }

    /// What is wrong with a length: `not in 3..=30`.
    pub(crate) fn length_verdict(&self) -> Option<String> {
        return self.len.as_ref().map(|it| format!("not in {}", it.text));
    }

    /// The rules about characters, without what they reject.
    pub(crate) fn char_rules(&self) -> Vec<CharRule> {
        return self.rules().iter().map(|(rule, _)| *rule).collect();
    }

    /// Two functions, if there is a rule about characters:
    ///
    /// - The first one looks for a character that is not allowed. It starts at
    ///   `from`, and returns the position.
    /// - The second one is only called if there is an error. It returns that
    ///   character and the number of the rule.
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
        // If every other character is allowed, it can only be an ASCII one.
        // Then the byte is the character.
        let named = match above == CharSet::above_ascii() {
            true => quote! {
                let __code = __byte as ::core::primitive::u32;
                return (__byte as ::core::primitive::char, #classify);
            },
            false => quote! {
                // The first byte says how many there are: it starts with as many
                // ones. Each of the others adds six bits to the number.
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

            #[cold]
            const fn #report(__value: &::core::primitive::str, __offset: ::core::primitive::usize) -> (::core::primitive::char, ::core::primitive::u8) {
                let __bytes = __value.as_bytes();
                let __byte = __bytes[__offset];
                #named
            }
        };
    }

    /// The table for the first function: 0 is allowed, 1 is not, and 2 means
    /// that the whole character has to be read. It is a byte string, because
    /// that is much shorter in the generated code than a list of 256 numbers.
    fn byte_table(
        accepted: &CharSet,
        above: &CharSet,
        decodes: bool,
    ) -> Literal {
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
        return Literal::byte_string(&entries);
    }

    /// The code that reads a whole character: its number, and how many bytes it
    /// has.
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

    /// The code that finds the rule a character breaks.
    fn classify(
        &self,
        code: &TokenStream,
    ) -> TokenStream {
        let rules = self.rules();
        let ((last, _), rest) = rules.split_last().expect("a character rule");
        let last = Literal::u8_unsuffixed(last.code());
        return rest.iter().rev().fold(
            quote! { #last },
            |otherwise, (rule, set)| {
                let condition = set.condition(code);
                let rule = Literal::u8_unsuffixed(rule.code());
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

    /// The conditions for a valid text, except for `parsed`. Everything before
    /// `from` is already known to be valid.
    pub(crate) fn declared_conditions(
        &self,
        scan: &TokenStream,
        value: &TokenStream,
        from: &TokenStream,
    ) -> Vec<TokenStream> {
        let length = self
            .len
            .as_ref()
            .map(|it| it.condition(&quote! { (#value).len() }));
        let characters = self.accepted().map(|_| {
            return quote! {
                ::core::option::Option::is_none(&#scan(#value, #from))
            };
        });
        return length.into_iter().chain(characters).collect();
    }

    /// The condition for `parsed`.
    pub(crate) fn parsed_condition(
        &self,
        value: &TokenStream,
    ) -> Option<TokenStream> {
        let parsed = self.parsed.as_ref()?;
        let from_str = parsed.parse_call(value);
        return Some(quote! { ::core::result::Result::is_ok(&#from_str) });
    }

    /// The code that checks a text and returns the first error. `fail` makes
    /// that error.
    pub(crate) fn rejections(
        &self,
        (scan, report): (&TokenStream, &TokenStream),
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
                        let code = Literal::u8_unsuffixed(rule.code());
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
                if let ::core::option::Option::Some(__offset @ _) = #scan(#value, #from) {
                    let __found = #report(#value, __offset);
                    return #failed;
                }
            };
        });
        let parsed = self.parsed_rejection(value, &fail);
        return length.into_iter().chain(characters).chain(parsed).collect();
    }

    /// The same, only for `parsed`.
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

    /// The rules as code, for the domain that the type publishes.
    pub(crate) fn domain_builders(&self) -> TokenStream {
        let length = self.len.as_ref().map(|len| {
            let lo = len.lo;
            let hi = match len.hi {
                Some(hi) => hi.into_token_stream(),
                None => quote! {
                    ::core::primitive::usize::MAX as ::core::primitive::u64
                },
            };
            return quote! { .with_length(#lo, #hi) };
        });
        let chars = self.accepted().map(|set| {
            let ranges = set.published();
            return quote! { .with_chars(#ranges) };
        });
        return quote! { #length #chars };
    }
}
