use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::LazyLock;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
    TokenTree,
};
use quote::ToTokens;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    Attribute,
    Path,
    Token,
    Type,
    Visibility,
    braced,
    bracketed,
    parenthesized,
};

use crate::domain::float::{
    MathProvider,
    ResolvedFloatDomain,
};
use crate::domain::int::ResolvedDomain;
use crate::domain::syntax::{
    Condition,
    Domain,
    Function,
};
use crate::domain::within::{
    Form as Values,
    check_refines,
    refine_escapes,
};
use crate::zmachinery::flags::{
    Flag,
    Flags,
};
use crate::zmachinery::hide::Hideable;
use crate::zmachinery::quote::{
    quote,
    quote_spanned,
};
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
    spelled,
};
use crate::zmachinery::values::{
    Int,
    Num,
    Width,
};

#[derive(Clone)]
pub(crate) struct PathIdentity {
    path: Path,
    identity: String,
}

impl PathIdentity {
    pub(crate) fn new(path: Path) -> Self {
        return Self {
            identity: path.to_token_stream().to_string(),
            path,
        };
    }

    pub(crate) fn path(&self) -> &Path {
        return &self.path;
    }

    pub(crate) fn identity(&self) -> &str {
        return &self.identity;
    }
}

impl Eq for PathIdentity {}

impl PartialEq for PathIdentity {
    fn eq(
        &self,
        that: &Self,
    ) -> bool {
        return self.identity == that.identity;
    }
}

impl PartialOrd for PathIdentity {
    fn partial_cmp(
        &self,
        that: &Self,
    ) -> Option<Ordering> {
        return Some(self.cmp(that));
    }
}

impl Ord for PathIdentity {
    fn cmp(
        &self,
        that: &Self,
    ) -> Ordering {
        return self.identity.cmp(&that.identity);
    }
}

/// A family of names that logic compares, matches, or looks up: an enum
/// whose text lives in one row table. `of` is the parse boundary.
pub(crate) trait Named: Copy + 'static {
    /// Every variant with its text, in declaration order:
    /// `TABLE[i].0 as usize == i`, which each enum asserts at compile time.
    const TABLE: &'static [(Self, &'static str)];

    /// `self as usize`: the position in `TABLE`.
    fn index(self) -> usize;

    fn name(self) -> &'static str {
        return Self::TABLE[self.index()].1;
    }

    fn of(name: &str) -> Option<Self> {
        return Self::TABLE
            .iter()
            .find(|(_, text)| *text == name)
            .map(|(it, _)| *it);
    }

    /// Every variant, in `TABLE` order.
    fn items() -> impl Iterator<Item = Self> {
        return Self::TABLE.iter().map(|(it, _)| *it);
    }
}

/// "expected `a`, `b`, or `c`": the names of `T`, in `TABLE` order.
pub(crate) fn expected_choice<T: Named>() -> String {
    let names = T::TABLE
        .iter()
        .map(|(_, name)| format!("`{name}`"))
        .collect::<Vec<_>>();
    return match names.as_slice() {
        [] => String::from("expected nothing"),
        [only] => format!("expected {only}"),
        [
            first,
            second,
        ] => format!("expected {first} or {second}"),
        [
            rest @ ..,
            last,
        ] => {
            format!("expected {}, or {last}", rest.join(", "))
        }
    };
}

/// One name of `T`, which may be a keyword (`storage = enum`). Any other
/// name is "expected `a`, `b`, or `c`" at the name; a token that is no
/// identifier is syn's "expected identifier".
pub(crate) fn parse_choice<T: Named>(input: ParseStream) -> syn::Result<T> {
    let name = input.call(<Ident as syn::ext::IdentExt>::parse_any)?;
    return match T::of(&name.to_string()) {
        Some(it) => Ok(it),
        None => name.span().fail(expected_choice::<T>()),
    };
}

/// `parse_choice` with the span of its name, for diagnostics at the key's
/// value.
pub(crate) fn parse_spanned_choice<T: Named>(
    input: ParseStream
) -> syn::Result<(T, Span)> {
    let span = input.span();
    return Ok((parse_choice(input)?, span));
}

/// Shared const requirements (ADR 0010). An operation may have alternative
/// routes to a const implementation, each with its own prerequisites.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Konsts {
    Add,
    And,
    Bit,
    Clone,
    Comparison,
    Conversion,
    CoreFloat,
    CoreInt,
    Default,
    Div,
    Eq,
    Friendship,
    From,
    Funnel,
    Into,
    Iterator,
    Map,
    Math,
    Mul,
    Neg,
    Not,
    Of,
    Or,
    Ord,
    PartialEq,
    PartialOrd,
    Rem,
    /// The impls of the facet traits (`with = external`, ADR 0038): `const impl`
    /// needs nightly.
    Facet,
    Shl,
    Shr,
    Sub,
    Text,
    TextAccess,
    TotalCmp,
    TryInto,
    TryMake,
    UnsignedBigint,
    Value,
    Xor,
}

/// The first compiler level supporting a shared requirement.
struct KonstRow {
    konst: Konsts,
    since: Konst,
}

impl KonstRow {
    const fn nightly(konst: Konsts) -> Self {
        return Self::since(konst, Konst::Nightly);
    }

    const fn since(
        konst: Konsts,
        since: Konst,
    ) -> Self {
        return Self { konst, since };
    }
}

impl Konsts {
    /// Every variant's row, in declaration order:
    /// `ROWS[i].konst as usize == i`.
    const ROWS: &[KonstRow] = &[
        KonstRow::nightly(Self::Add),
        KonstRow::nightly(Self::And),
        KonstRow::nightly(Self::Bit),
        KonstRow::nightly(Self::Clone),
        KonstRow::nightly(Self::Comparison),
        KonstRow::nightly(Self::Conversion),
        KonstRow::since(Self::CoreFloat, Konst::Stable1_97),
        KonstRow::since(Self::CoreInt, Konst::Stable1_97),
        KonstRow::nightly(Self::Default),
        KonstRow::nightly(Self::Div),
        KonstRow::nightly(Self::Eq),
        KonstRow::nightly(Self::Friendship),
        KonstRow::nightly(Self::From),
        KonstRow::nightly(Self::Funnel),
        KonstRow::nightly(Self::Into),
        KonstRow::nightly(Self::Iterator),
        KonstRow::nightly(Self::Map),
        KonstRow::nightly(Self::Math),
        KonstRow::nightly(Self::Mul),
        KonstRow::nightly(Self::Neg),
        KonstRow::nightly(Self::Not),
        KonstRow::nightly(Self::Of),
        KonstRow::nightly(Self::Or),
        KonstRow::nightly(Self::Ord),
        KonstRow::nightly(Self::PartialEq),
        KonstRow::nightly(Self::PartialOrd),
        KonstRow::nightly(Self::Rem),
        KonstRow::nightly(Self::Facet),
        KonstRow::nightly(Self::Shl),
        KonstRow::nightly(Self::Shr),
        KonstRow::nightly(Self::Sub),
        KonstRow::nightly(Self::Text),
        KonstRow::since(Self::TextAccess, Konst::Stable1_97),
        KonstRow::nightly(Self::TotalCmp),
        KonstRow::nightly(Self::TryInto),
        KonstRow::since(Self::TryMake, Konst::Stable1_97),
        KonstRow::nightly(Self::UnsignedBigint),
        KonstRow::since(Self::Value, Konst::Stable1_97),
        KonstRow::nightly(Self::Xor),
    ];
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = Konsts::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].konst as usize == index);
        index += 1;
    }
};

/// In increasing capability order. Only registered names are parsed; the
/// workspace MSRV selects a level only when the key is omitted.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Konst {
    None,
    Stable1_97,
    Nightly,
}

impl Named for Konst {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::None, "none"),
        (Self::Stable1_97, "stable_1_97"),
        (Self::Nightly, "nightly"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Konst::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl Default for Konst {
    fn default() -> Self {
        // Cargo sets this when compiling typekin-macro, not its consumer.
        static DEFAULT: LazyLock<Konst> = LazyLock::new(|| {
            let mut parts = env!("CARGO_PKG_RUST_VERSION").split('.');
            let mut number = || parts.next().unwrap().parse::<u32>().unwrap();
            return Konst::for_rust((number(), number()));
        });
        return *DEFAULT;
    }
}

impl Parse for Konst {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if !input.peek(syn::Ident) {
            return input.span().fail(expected_choice::<Self>());
        }

        return parse_choice(input);
    }
}

impl Konst {
    /// Resolve the default numerically, using the registered spellings as
    /// the single source of version numbers. Never round an explicit pin.
    pub(crate) fn for_rust(version: (u32, u32)) -> Self {
        return Self::TABLE
            .iter()
            .rev()
            .find_map(|&(level, name)| {
                let suffix = name.strip_prefix("stable_")?;
                let (major, minor) = suffix.split_once('_').unwrap();
                let minimum = (major.parse().unwrap(), minor.parse().unwrap());
                return (minimum <= version).then_some(level);
            })
            .expect("typekin MSRV must support a registered konst level");
    }

    /// Any one of these routes suffices. Check independent prerequisites
    /// separately, e.g. both the forward and its primitive must be const.
    pub(crate) fn enables(
        self,
        flags: &[Konsts],
    ) -> bool {
        return flags
            .iter()
            .any(|&flag| self >= Konsts::ROWS[flag as usize].since);
    }

    pub(crate) fn bonst(is_const: bool) -> Option<TokenStream> {
        return match is_const {
            true => Some(quote! { [const] }),
            false => None,
        };
    }

    pub(crate) fn konst(is_const: bool) -> Option<TokenStream> {
        return match is_const {
            true => Some(quote! { const }),
            false => None,
        };
    }

    pub(crate) fn destruct(is_const: bool) -> Option<TokenStream> {
        return match is_const {
            true => Some(quote! { + [const] ::core::marker::Destruct }),
            false => None,
        };
    }

    /// `[const] #bound + [const] Destruct` when `is_const`, else `#bound`.
    pub(crate) fn bound(
        is_const: bool,
        bound: TokenStream,
    ) -> TokenStream {
        let bonst = Self::bonst(is_const);
        let destruct = Self::destruct(is_const);
        return quote! { #bonst #bound #destruct };
    }

    /// Derived and hand-written `Clone` have the same requirement.
    pub(crate) fn derive_clone(self) -> TokenStream {
        return Self::derive_when(
            self.enables(&[Konsts::Clone]),
            quote! { ::core::clone::Clone },
        );
    }

    /// `#[derive_const(traits)]` when `is_konst`, else `#[derive(traits)]`,
    /// by full path as `derive_attr`.
    pub(crate) fn derive_when(
        is_konst: bool,
        traits: TokenStream,
    ) -> TokenStream {
        let meta = Self::derive_meta(is_konst, traits);
        return quote! { #[#meta] };
    }

    /// `derive_when`'s attribute without its brackets, for a `cfg_attr`.
    pub(crate) fn derive_meta(
        is_konst: bool,
        traits: TokenStream,
    ) -> TokenStream {
        return match is_konst {
            true => quote! { ::core::prelude::v1::derive_const(#traits) },
            false => quote! { ::core::prelude::v1::derive(#traits) },
        };
    }
}

/// `#[derive(traits)]` by its full path: `derive` is a prelude macro, which
/// a caller's item of that name would shadow (built-in attributes such as
/// `inline`, `repr` and `doc` cannot be shadowed).
pub(crate) fn derive_attr(traits: impl ToTokens) -> TokenStream {
    return quote! { #[::core::prelude::v1::derive(#traits)] };
}

/// `#[repr(transparent)]`: every typekin type's layout is its field's.
pub(crate) fn repr_transparent() -> TokenStream {
    return quote! { #[repr(transparent)] };
}

/// `Serialize` for `ty` around `serialize`'s body (of `self` and
/// `serializer`), and `Deserialize` around `deserialize`'s (of
/// `deserializer`) where there is one. Every Serde function typekin
/// generates is `#[inline(always)]`.
pub(crate) fn serde_impls(
    ty: &impl ToTokens,
    serialize: &TokenStream,
    deserialize: Option<&TokenStream>,
) -> TokenStream {
    let deserialize = deserialize.map(|body| {
        return quote! {
            impl<'__de> ::serde::Deserialize<'__de> for #ty {
                #[inline(always)]
                fn deserialize<__D>(
                    __deserializer: __D,
                ) -> ::core::result::Result<Self, __D::Error>
                where
                    __D: ::serde::Deserializer<'__de>,
                {
                    #body
                }
            }
        };
    });
    return quote! {
        impl ::serde::Serialize for #ty {
            #[inline(always)]
            fn serialize<__S>(
                &self,
                __serializer: __S,
            ) -> ::core::result::Result<__S::Ok, __S::Error>
            where
                __S: ::serde::Serializer,
            {
                #serialize
            }
        }

        #deserialize
    };
}

/// What a generated function returns, as far as `#[must_use]` goes.
#[derive(Clone, Copy)]
pub(crate) enum Output {
    /// A trait method's output, which is the trait's to mark, or nothing.
    Unmarked,
    /// An inherent function's value.
    Value,
    /// An inherent function's value of a type that is `#[must_use]` itself
    /// (`Result`, `impl Iterator`): a second attribute adds nothing, and
    /// `clippy::double_must_use` reports it in expanded source.
    MustUseType,
}

/// The attributes one rule gives every generated function, from two facts:
/// whether its body can panic, and what it returns.
pub(crate) struct FnAttrs {
    /// `#[must_use]` on an inherent function that returns a value; written
    /// before `#[inline(always)]`.
    pub(crate) must_use: Option<TokenStream>,
    /// `#[track_caller]` on a function or trait method whose body can
    /// panic, so that the panic reports the caller; written after
    /// `#[inline(always)]`. A function that calls one that can panic can
    /// panic: the location passes only through an unbroken chain.
    pub(crate) track_caller: Option<TokenStream>,
}

impl FnAttrs {
    pub(crate) fn of(
        panics: bool,
        output: Output,
    ) -> Self {
        return Self {
            must_use: matches!(output, Output::Value)
                .then(|| quote! { #[must_use] }),
            track_caller: panics.then(|| quote! { #[track_caller] }),
        };
    }
}

/// A lint a family allows on the `const _` scope of its generated code,
/// and on any generated item it declares outside that scope.
#[derive(Clone, Copy)]
pub(crate) enum ScopeLint {
    DeadCode,
    UnusedQualifications,
    PrivateBounds,
    UnnecessaryCast,
    /// Domain checks compare bounds explicitly: `RangeInclusive::contains`
    /// is not `const`.
    ManualRangeContains,
    /// Generated bindings in refutable patterns are written `__name @ _`,
    /// so that a caller's constant of the name is an error, not a pattern
    /// (ADR 0013).
    RedundantPattern,
    /// Validation and `next` match an `Option` with `let ... else`, which
    /// `?` cannot write in a `const fn` on the `rust-version`.
    QuestionMark,
    /// A generated function may share its name with a type the caller
    /// named (`make`, `or_panic`); the name is typekin's, the type's is theirs.
    SelfNamedConstructors,
    /// Code `with = nightly` asks for uses items stable after the
    /// `rust-version`; it compiles on nightly only, and the `rust-version`
    /// lane (`xscript/msrv.sh`) checks the default output on it.
    IncompatibleMsrv,
    /// A proof that fails at compile time is a `panic!` inside the `const`
    /// expression it guards.
    DivergingSubExpression,
    /// Generated impls repeat the caller's generics as written, a bound
    /// both inline and in the `where` clause included.
    MultipleBoundLocations,
    /// A NaN-free float derives `PartialOrd` and writes `Ord` (no float
    /// has a derivable `Ord`); both order as its domain's raw values do.
    DeriveOrdXorPartialOrd,
}

impl ScopeLint {
    fn path(self) -> TokenStream {
        return match self {
            Self::DeadCode => quote! { dead_code },
            Self::UnusedQualifications => quote! { unused_qualifications },
            Self::PrivateBounds => quote! { private_bounds },
            Self::UnnecessaryCast => quote! { clippy::unnecessary_cast },
            Self::ManualRangeContains => {
                quote! { clippy::manual_range_contains }
            }
            Self::RedundantPattern => quote! { clippy::redundant_pattern },
            Self::QuestionMark => quote! { clippy::question_mark },
            Self::SelfNamedConstructors => {
                quote! { clippy::self_named_constructors }
            }
            Self::IncompatibleMsrv => quote! { clippy::incompatible_msrv },
            Self::DivergingSubExpression => {
                quote! { clippy::diverging_sub_expression }
            }
            Self::MultipleBoundLocations => {
                quote! { clippy::multiple_bound_locations }
            }
            Self::DeriveOrdXorPartialOrd => {
                quote! { clippy::derive_ord_xor_partial_ord }
            }
        };
    }
}

/// The scope lints of the numeric families (integral, float, bitflag).
pub(crate) const NUMERIC_LINTS: &[ScopeLint] = &[
    ScopeLint::DeadCode,
    ScopeLint::UnusedQualifications,
    ScopeLint::PrivateBounds,
    ScopeLint::UnnecessaryCast,
    ScopeLint::ManualRangeContains,
    ScopeLint::RedundantPattern,
    ScopeLint::QuestionMark,
    ScopeLint::SelfNamedConstructors,
    ScopeLint::IncompatibleMsrv,
    ScopeLint::DivergingSubExpression,
    ScopeLint::MultipleBoundLocations,
    ScopeLint::DeriveOrdXorPartialOrd,
];

/// The scope lints of text.
pub(crate) const TEXT_LINTS: &[ScopeLint] = &[
    ScopeLint::DeadCode,
    ScopeLint::UnusedQualifications,
    ScopeLint::RedundantPattern,
    ScopeLint::SelfNamedConstructors,
    ScopeLint::DivergingSubExpression,
    ScopeLint::MultipleBoundLocations,
];

/// One `#[allow(..)]` per lint, in order.
pub(crate) fn lint_allows(lints: &[ScopeLint]) -> TokenStream {
    let lints = lints.iter().map(|it| it.path());
    return quote! { #(#[allow(#lints)])* };
}

/// `const _: () = { items };` under `lint_allows(lints)`.
pub(crate) fn lint_scope(
    lints: &[ScopeLint],
    items: TokenStream,
) -> TokenStream {
    let allows = lint_allows(lints);
    return quote! {
        #allows
        const _: () = {
            #items
        };
    };
}

/// `unsafe { body }` with the keyword and the braces at `span`, the
/// annotated type's name (ADR 0011): rustc's `unsafe_code` lint, which
/// skips what an external macro's own spans cover, reports typekin's
/// `unsafe` there, so `#![forbid(unsafe_code)]` rejects it. `body` keeps
/// its spans.
pub(crate) fn unsafe_block(
    span: Span,
    body: TokenStream,
) -> TokenStream {
    return quote_spanned! { span=> unsafe { #body } };
}

/// `::core::panic!` with `message`, a literal built at expansion, as a
/// format string with its braces escaped: the code is the code of a
/// literal `panic!`, which `"{}"` with an argument is not. The invocation
/// carries the macro's own edition (`mixed_site`), whose `panic!` always
/// formats, so the escapes hold in a 2015 or 2018 caller too.
pub(crate) fn panic_with(message: &str) -> TokenStream {
    let escaped = message.replace('{', "{{").replace('}', "}}");
    return quote_spanned! { Span::mixed_site()=>
        ::core::panic!(#escaped)
    };
}

/// `expr`'s `Ok` value; its `Err` panics with `message`.
pub(crate) fn unwrap_or_panic(
    expr: TokenStream,
    message: &str,
) -> TokenStream {
    let panic = panic_with(message);
    return quote! {
        match #expr {
            ::core::result::Result::Ok(__value @ _) => __value,
            ::core::result::Result::Err(_) => {
                #panic
            }
        }
    };
}

/// `expr`'s `Some` value; `None` panics with `message`.
pub(crate) fn fail_on_none(
    expr: TokenStream,
    message: &str,
) -> TokenStream {
    let panic = panic_with(message);
    return quote! {
        match #expr {
            ::core::option::Option::Some(__value @ _) => __value,
            ::core::option::Option::None => {
                #panic
            }
        }
    };
}

/// What failed: the subject of a generated message, `{Type}: {subject}
/// {verdict}`. One message per type and kind (ADR 0007); `#[track_caller]`
/// already names the operation's line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Failure {
    /// Validation rejected a raw value on ingress (`or_panic`).
    Value,
    /// Validation rejected the result of a named operation
    /// (`result_or_panic`).
    Result,
    /// Validation rejected `map`'s value.
    Map,
    /// Validation rejected the default (`with = default_or_panic`).
    Default,
    /// `sequential`'s checked arithmetic overflowed.
    Overflow,
    /// `sequential`'s checked division (`/`, `%`) had a zero divisor.
    DivisionByZero,
    /// `NonZero` storage was handed zero.
    Zero,
    /// Enum storage was handed a value outside its hull.
    Unstorable,
    /// Validation rejected the result of text `+`.
    TextAdd,
    /// Validation rejected an untrusted text friend's value.
    TextFriend,
    /// The literal macro's constant, whose tokens follow the message.
    Literal,
    /// An operation has no result (`Name::Arithmetic`).
    Arithmetic,
    /// `FromStr` failed: the text does not parse, or validation rejected
    /// its value (`{Type}ParseError`).
    Parse,
    /// A bitflag value's `FromStr` or Serde read text that is no names and
    /// hex bits; the message names the syntax
    /// (`text not Perm names and hex bits`) and never the validation.
    Syntax,
    /// A bitflag enum's Serde read a name no variant has (ADR 0028).
    FlagName,
    /// A bitflag enum's Serde read a raw value no variant has (ADR 0028).
    FlagValue,
    /// A text's byte length lies outside its `len` (ADR 0032); its verdict
    /// is the range, given to `Messages::rejection`.
    TextLength,
    /// A text's character constraints (`chars`, `forbid`, `case`) reject
    /// one of its characters (ADR 0032); the verdict names the key.
    TextCharacter,
    /// A text does not parse as its `parsed = T` (ADR 0033); the verdict
    /// names `T`.
    TextParsed,
}

impl Named for Failure {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Value, "value"),
        (Self::Result, "operation result"),
        (Self::Map, "map result"),
        (Self::Default, "default value"),
        (Self::Overflow, "arithmetic overflow"),
        (Self::DivisionByZero, "division by zero"),
        (Self::Zero, "zero cannot be stored"),
        (Self::Unstorable, "value outside the stored range"),
        (Self::TextAdd, "text addition result"),
        (Self::TextFriend, "friend value"),
        (Self::Literal, "literal"),
        (
            Self::Arithmetic,
            "operation has no result (overflow or division by zero)",
        ),
        (Self::Parse, "text not"),
        (Self::Syntax, "text not"),
        (Self::FlagName, "unknown flag name"),
        (Self::FlagValue, "unknown flag value"),
        (Self::TextLength, "length"),
        (Self::TextCharacter, "character"),
        (Self::TextParsed, "text"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Failure::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl Failure {
    /// Whether the message ends in the type's verdict: not for failures
    /// that are not validation's.
    fn has_verdict(self) -> bool {
        return !matches!(
            self,
            Self::Overflow
                | Self::DivisionByZero
                | Self::Zero
                | Self::Unstorable
                | Self::Arithmetic
                | Self::Syntax
                | Self::FlagName
                | Self::FlagValue
        );
    }
}

/// `noun = "..."` and `message = "..."`: the consumer's words for the static
/// part of failure messages (ADR 0007). Both are literals checked at the
/// key: not blank, and without a quote or a backtick.
#[derive(Clone, Debug, Default)]
pub(crate) struct Wording {
    /// Replaces `{Type}: value` in the ingress message and `{Type}` in
    /// every other one.
    noun: Option<String>,
    /// Replaces the ingress message's whole static part.
    pub(crate) message: Option<String>,
}

impl Wording {
    /// Parses the value of `noun` or `message`; `false` for any other key.
    pub(crate) fn parse_attr(
        &mut self,
        key: Key,
        input: ParseStream,
    ) -> syn::Result<bool> {
        match key {
            Key::Noun => self.noun = Some(parse_words(input)?),
            Key::Message => self.message = Some(parse_words(input)?),
            _ => return Ok(false),
        }
        return Ok(true);
    }
}

/// A `noun` or `message` literal: it is written into failure messages as
/// it stands, so it holds no quote or backtick (ADR 0007) and some text.
fn parse_words(input: ParseStream) -> syn::Result<String> {
    let words: syn::LitStr = input.parse()?;
    let value = words.value();
    if value.trim().is_empty() {
        return words.fail("failure message words cannot be empty");
    }
    if let Some(quote) = value.chars().find(|it| matches!(it, '\'' | '"' | '`'))
    {
        return words.fail(format!(
            "failure messages never contain a quote or a backtick; remove \
            {quote:?}"
        ));
    }
    return Ok(value);
}

/// The failure messages of one type, built once from its name, its
/// validation's verdict, and its `noun` and `message`: string literals,
/// never formatted at run time. Context (the rejected value, a callback's
/// reason) is only ever appended after `: ` by the code that has it.
#[derive(Clone)]
pub(crate) struct Messages {
    ty: String,
    /// `not in 1..=9`, `rejected by is_even`, both, or `None` without
    /// validation.
    verdict: Option<String>,
    /// What `FromStr` reads: `a u32`, `Perm names and hex bits`.
    syntax: String,
    wording: Wording,
}

impl Messages {
    pub(crate) fn new(
        ty: &Ident,
        verdict: Option<String>,
        syntax: String,
        wording: &Wording,
    ) -> Self {
        return Self {
            ty: syn::ext::IdentExt::unraw(ty).to_string(),
            verdict,
            syntax,
            wording: wording.clone(),
        };
    }

    /// What leads every message but the ingress one: `noun`, else the
    /// type's name.
    pub(crate) fn lead(&self) -> &str {
        return self.wording.noun.as_deref().unwrap_or(&self.ty);
    }

    /// `syntax` for text that should hold a `raw`: `a u32`, `an i8`.
    pub(crate) fn raw_syntax(raw: Num) -> String {
        let name = raw.name();
        let article = match name.starts_with([
            'i',
            'f',
        ]) {
            true => "an",
            false => "a",
        };
        return format!("{article} {name}");
    }

    /// The verdict, or `rejected` where nothing validates.
    fn verdict(&self) -> &str {
        return self.verdict.as_deref().unwrap_or("rejected");
    }

    /// The literal a `failure` panics with, which is also the static part
    /// of every other message of that kind (an error's `message()`, the
    /// start of its `Display`, Serde's rejection, the literal macro's
    /// error): `IntervalMs: value not in 200..=60000`. `message` replaces
    /// the ingress (`Value`) literal, `noun` its `{Type}: value` and the
    /// `{Type}` of every other literal.
    pub(crate) fn panic(
        &self,
        failure: Failure,
    ) -> String {
        let lead = self.lead();
        let subject = failure.name();
        let verdict = self.verdict();
        let value = Failure::Value.name();
        return match failure {
            Failure::Value => match (&self.wording.message, &self.wording.noun)
            {
                (Some(message), _) => message.clone(),
                (None, Some(noun)) => format!("{noun} {verdict}"),
                (None, None) => format!("{}: {value} {verdict}", self.ty),
            },
            Failure::Parse => {
                let syntax = &self.syntax;
                match &self.verdict {
                    Some(verdict) => {
                        format!(
                            "{lead}: {subject} {syntax} or {value} {verdict}"
                        )
                    }
                    None => format!("{lead}: {subject} {syntax}"),
                }
            }
            Failure::Syntax => format!("{lead}: {subject} {}", self.syntax),
            _ if !failure.has_verdict() => format!("{lead}: {subject}"),
            _ => format!("{lead}: {subject} {verdict}"),
        };
    }

    /// The literal before appended context: `failure`'s message and `: `.
    pub(crate) fn head(
        &self,
        failure: Failure,
    ) -> String {
        return format!("{}: ", self.panic(failure));
    }

    /// The static part of one ingress rejection whose verdict is its own,
    /// not the type's: a text whose validation has several parts rejects
    /// with the part that failed (`DisplayName: length not in 3..=30`,
    /// `Username: value rejected by check`; ADR 0032). `message` replaces
    /// every such literal, as it replaces the ingress message; `noun`
    /// replaces `{Type}: value` for `Value` and `{Type}` otherwise, as in
    /// [`Messages::panic`].
    pub(crate) fn rejection(
        &self,
        failure: Failure,
        verdict: &str,
    ) -> String {
        let subject = failure.name();
        return match (&self.wording.message, &self.wording.noun, failure) {
            (Some(message), _, _) => message.clone(),
            (None, Some(noun), Failure::Value) => format!("{noun} {verdict}"),
            (None, noun, _) => {
                let lead = noun.as_deref().unwrap_or(&self.ty);
                format!("{lead}: {subject} {verdict}")
            }
        };
    }
}

/// `error = ...`: the error type of fallible results.
#[derive(Clone, Debug, Default)]
pub(crate) enum ErrorChoice {
    /// `error = ()`, the default: the raw value or `()`.
    #[default]
    Unit,
    /// `error = Name`: typekin generates `Name`.
    Named(Ident),
}

impl ErrorChoice {
    pub(crate) fn named(&self) -> Option<&Ident> {
        return match self {
            Self::Unit => None,
            Self::Named(name) => Some(name),
        };
    }
}

/// `()` or the identifier of the error type to generate.
pub(crate) fn parse_error(input: ParseStream) -> syn::Result<ErrorChoice> {
    let error: Type = input.parse()?;
    return match peeled(&error) {
        Type::Tuple(tuple) if tuple.elems.is_empty() => Ok(ErrorChoice::Unit),
        Type::Path(path) if path.qself.is_none() => {
            match path.path.get_ident() {
                Some(name) => Ok(ErrorChoice::Named(name.clone())),
                None => error.fail(
                    "`error` names the error type typekin generates: one \
                    identifier, not a path",
                ),
            }
        }
        _ => error.fail(
            "`error` takes `()` or the name of the error type to generate",
        ),
    };
}

/// Fails at `name` when nothing could be rejected: `error = Name` would
/// generate an error nothing returns.
pub(crate) fn reject_needless_error(
    error: &ErrorChoice,
    rejects: bool,
    remedy: &str,
) -> syn::Result<()> {
    return match error.named() {
        Some(name) if !rejects => name.fail(format!(
            "`error = {name}` needs something to reject: {remedy}"
        )),
        _ => Ok(()),
    };
}

/// What a generated error derives as far as its payload allows (ADR
/// 0007): `Clone`, `Copy`, `Debug`, `PartialEq`, and `Eq` where `eq` (a
/// float payload has no `Eq`); never `Hash`.
pub(crate) fn error_derive(eq: bool) -> TokenStream {
    let eq = eq.then(|| quote! { ::core::cmp::Eq, });
    return derive_attr(quote! {
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        #eq
    });
}

/// A zero-sized error with one fixed message (ADR 0007): the layout of
/// `()`, plus `message()`, `Display` and `core::error::Error`.
pub(crate) fn unit_error(
    name: &Ident,
    visibility: &impl ToTokens,
    doc: &str,
    message: &str,
    konst: bool,
) -> TokenStream {
    let konst = Konst::konst(konst);
    let derive = error_derive(true);
    return quote! {
        #[doc = #doc]
        #derive
        #visibility struct #name;

        impl #name {
            #[must_use]
            #[inline(always)]
            pub #konst fn message(&self) -> &'static ::core::primitive::str {
                return #message;
            }
        }

        impl ::core::fmt::Display for #name {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return __formatter.write_str(#message);
            }
        }

        impl ::core::error::Error for #name {}
    };
}

/// `{Type}ParseError`, `FromStr`'s zero-sized error under `error = Name`:
/// why text did not parse as `ty`, with its `Parse` message.
pub(crate) fn unit_parse_error(
    name: &Ident,
    visibility: &impl ToTokens,
    ty: &Ident,
    messages: &Messages,
    konst: bool,
) -> TokenStream {
    let ty = syn::ext::IdentExt::unraw(ty);
    let doc = format!(" Why text did not parse as a [`{ty}`].");
    let message = messages.panic(Failure::Parse);
    return unit_error(name, visibility, &doc, &message, konst);
}

/// One variant of a generated error enum.
#[derive(Clone)]
pub(crate) struct ErrorArm {
    /// The variant as declared, with its documentation.
    pub(crate) declaration: TokenStream,
    /// The pattern `message()` matches it by: `Self::Invalid(_)`.
    pub(crate) pattern: TokenStream,
    /// What `message()` returns for it.
    pub(crate) message: String,
    /// The pattern `Display` matches it by, binding what `context` reads:
    /// `Self::Invalid(value)`.
    pub(crate) display: TokenStream,
    /// What `Display` writes after the message and `: `; `None` writes the
    /// message alone.
    pub(crate) context: Option<TokenStream>,
    /// Where `Display` can say more than `message()`: the expression of a
    /// `&'static str` that replaces the message and `: `, over `display`'s
    /// bindings.
    pub(crate) head: Option<TokenStream>,
}

/// An error enum of `arms` (ADR 0007): `message()`, `Display` (the
/// message, then `: ` and the arm's context), and `core::error::Error`.
pub(crate) struct ErrorEnum<'a> {
    pub(crate) name: &'a Ident,
    pub(crate) visibility: &'a Visibility,
    pub(crate) doc: &'a str,
    /// `error_derive`'s, `None` where the payload allows none.
    pub(crate) derive: Option<TokenStream>,
    /// Whether `message()` is `const`.
    pub(crate) konst: bool,
    /// A hand-written `Debug` impl where nothing is derived.
    pub(crate) debug: Option<TokenStream>,
    /// Whether the impls match on `*self` rather than `self`.
    pub(crate) deref: bool,
    pub(crate) arms: Vec<ErrorArm>,
}

impl ErrorEnum<'_> {
    pub(crate) fn tokens(&self) -> TokenStream {
        let Self {
            name,
            visibility,
            doc,
            derive,
            konst,
            debug,
            deref,
            arms,
        } = self;
        let konst = Konst::konst(*konst);
        let scrutinee = match deref {
            true => quote! { *self },
            false => quote! { self },
        };
        let declarations = arms.iter().map(|it| &it.declaration);
        let messages = arms.iter().map(|it| {
            let (pattern, message) = (&it.pattern, &it.message);
            return quote! { #pattern => #message, };
        });
        let displays = arms.iter().map(|it| {
            let (display, message) = (&it.display, &it.message);
            let Some(context) = &it.context
            else {
                return quote! { #display => __formatter.write_str(#message), };
            };
            let head = format!("{message}: ");
            let head = it.head.clone().unwrap_or_else(|| quote! { #head });
            return quote! {
                #display => {
                    __formatter.write_str(#head)?;
                    #context
                }
            };
        });
        return quote! {
            #[doc = #doc]
            #derive
            #visibility enum #name {
                #(#declarations)*
            }

            impl #name {
                #[must_use]
                #[inline(always)]
                pub #konst fn message(&self) -> &'static ::core::primitive::str {
                    return match #scrutinee {
                        #(#messages)*
                    };
                }
            }

            #debug

            impl ::core::fmt::Display for #name {
                #[inline(always)]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return match #scrutinee {
                        #(#displays)*
                    };
                }
            }

            impl ::core::error::Error for #name {}
        };
    }
}

/// When a constructor evaluates its validation.
#[derive(Clone)]
pub(crate) enum Check {
    Validate,
    /// Only with `debug_assertions` (a clamped value, valid unless NaN):
    /// release builds construct unchecked, except for this test of an
    /// invalid value, which runs in every build (a NaN-free float's NaN).
    Guarded(TokenStream),
    /// In a `debug_assert!` with this message: a proof shows the value
    /// valid, so release builds construct unchecked.
    DebugOnly(&'static str),
}

/// The `debug_assert!` message of a clamped value outside the domain.
pub(crate) const CLAMP_VIOLATED: &str = "typekin clamp violated";

/// What a constructor returns for an invalid value; that also fixes how it
/// returns the valid one (`Ok`, `Some`, or the bare value).
pub(crate) enum OnInvalid {
    Err(TokenStream),
    None,
    /// A panic with this literal.
    Panic(String),
    /// This value instead; the valid one is returned bare.
    Else(TokenStream),
}

/// The validation of one raw value, an ordered list of conjuncts: the
/// domain's condition, then each callback's call. As tokens it is their
/// short-circuit conjunction (`true` without conjuncts), the callbacks
/// grouped as one operand beside the domain.
pub(crate) struct Validation {
    domain: Option<TokenStream>,
    callbacks: Vec<TokenStream>,
}

impl Validation {
    pub(crate) fn new(
        domain: Option<TokenStream>,
        callbacks: &[Path],
        value: &TokenStream,
    ) -> Self {
        let callbacks = callbacks.iter().map(|it| quote! { #it(#value) });
        return Self {
            domain,
            callbacks: callbacks.collect(),
        };
    }

    /// A validation without a domain whose callbacks' conditions the
    /// caller wrote, in order.
    pub(crate) fn calls(calls: Vec<TokenStream>) -> Self {
        return Self {
            domain: None,
            callbacks: calls,
        };
    }

    /// The statements ending a constructor's body: check the raw value,
    /// return `constructed` (built from it), else fail as `on_invalid`
    /// says. Without anything to check there is no invalid branch, whose
    /// error might name a variant the configuration leaves out (ADR 0019).
    /// `Check::Guarded` and `Check::DebugOnly` check only in debug builds,
    /// and only when there is something to check.
    pub(crate) fn construct(
        &self,
        check: Check,
        on_invalid: OnInvalid,
        constructed: TokenStream,
    ) -> TokenStream {
        let (valid, invalid, diverges) = on_invalid.branches(constructed);
        let checked = self.checks();
        return match check {
            Check::Validate if !checked => quote! { return #valid; },
            Check::Validate => quote! {
                return if #self {
                    #valid
                }
                else {
                    #invalid
                };
            },
            Check::Guarded(always) => {
                let fail = match diverges {
                    true => invalid,
                    false => quote! { return #invalid; },
                };
                let always = quote! {
                    if #always {
                        #fail
                    }
                };
                let guarded = checked.then(|| {
                    return quote! {
                        if ::core::cfg!(debug_assertions) && !(#self) {
                            #fail
                        }
                    };
                });
                quote! {
                    #always
                    #guarded
                    return #valid;
                }
            }
            Check::DebugOnly(message) => {
                let assertion = checked.then(|| {
                    return quote! {
                        ::core::debug_assert!(#self, #message,);
                    };
                });
                quote! {
                    #assertion
                    return #valid;
                }
            }
        };
    }

    /// Whether there is anything to check: a domain or a callback.
    pub(crate) fn checks(&self) -> bool {
        return self.domain.is_some() || !self.callbacks.is_empty();
    }

    /// `construct` under `Check::Validate` for a value the storage may
    /// still refuse: `stored` is the storage's safe constructor, an
    /// `Option`, and `constructed` is built from its `Some`, bound to
    /// `value`. Its `None` takes the one invalid branch with the values
    /// validation rejects, where LLVM merges the two tests, rather than
    /// panicking on its own. Only for a validation that `checks`.
    pub(crate) fn construct_stored(
        &self,
        on_invalid: OnInvalid,
        stored: TokenStream,
        constructed: TokenStream,
    ) -> TokenStream {
        assert!(self.checks(), "a refused write needs an invalid branch");
        let (valid, invalid, diverges) = on_invalid.branches(constructed);
        let fail = match diverges {
            true => invalid,
            false => quote! { return #invalid; },
        };
        return quote! {
            if #self {
                if let ::core::option::Option::Some(__value @ _) = #stored {
                    return #valid;
                }
            }
            #fail
        };
    }
}

impl OnInvalid {
    /// A constructor's valid and invalid results for `constructed`, and
    /// whether the invalid one diverges (a panic).
    fn branches(
        self,
        constructed: TokenStream,
    ) -> (TokenStream, TokenStream, bool) {
        let diverges = matches!(self, Self::Panic(_));
        let (valid, invalid) = match self {
            Self::Err(error) => (
                quote! { ::core::result::Result::Ok(#constructed) },
                quote! { ::core::result::Result::Err(#error) },
            ),
            Self::None => (
                quote! { ::core::option::Option::Some(#constructed) },
                quote! { ::core::option::Option::None },
            ),
            Self::Panic(message) => (constructed, panic_with(&message)),
            Self::Else(value) => (constructed, value),
        };
        return (valid, invalid, diverges);
    }
}

impl ToTokens for Validation {
    fn to_tokens(
        &self,
        tokens: &mut TokenStream,
    ) {
        let both = |left, right| quote! { (#left) && (#right) };
        let callbacks = self.callbacks.iter().cloned().reduce(both);
        let condition = self.domain.iter().cloned().chain(callbacks);
        tokens
            .extend(condition.reduce(both).unwrap_or_else(|| quote! { true }));
    }
}

/// The most tokens a validation condition has where the checks that run in
/// release builds repeat it (`inlines_validation`). Every domain of the
/// assembly cases stays below it (the largest, `(-5..12 | 87..) & !{10} &
/// !mul(3)`, has 45), where a call would lengthen optimized code (ADR
/// 0001); a domain above it, such as a roster of a dozen values or
/// more, costs more as copies than as one call.
const INLINE_VALIDATION_TOKENS: usize = 128;

/// Whether the checks that run in release builds repeat `condition`, a
/// validation (`ValidationCfg::emit`), rather than call the owner's function
/// holding it (`ValidationCfg::emit_call`): while it is small. A
/// bool-returning call costs optimized code, since LLVM folds the
/// condition's short circuits into selects; a check that runs only in debug
/// builds or in constant evaluation always calls.
pub(crate) fn inlines_validation(condition: &TokenStream) -> bool {
    return token_count(condition.clone()) <= INLINE_VALIDATION_TOKENS;
}

/// The tokens of `tokens`, a group's delimiters as one.
fn token_count(tokens: TokenStream) -> usize {
    return tokens
        .into_iter()
        .map(|it| {
            return match it {
                TokenTree::Group(group) => 1 + token_count(group.stream()),
                _ => 1,
            };
        })
        .sum();
}

/// A domain resolved for its value type.
#[derive(Clone)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum Resolved {
    Int(ResolvedDomain),
    Float(ResolvedFloatDomain),
}

impl Resolved {
    /// The domain's membership condition on `value`.
    fn emit(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        return match self {
            Self::Int(it) => it.emit(value),
            Self::Float(it) => it.emit(value),
        };
    }

    /// The domain is symmetric, so negation stays inside it.
    fn neg_closed(&self) -> bool {
        return match self {
            Self::Int(it) => it.neg_closed(),
            Self::Float(it) => it.neg_closed(),
        };
    }

    /// `abs` of a member is a member.
    fn abs_closed(&self) -> bool {
        return match self {
            Self::Int(it) => it.abs_closed(),
            Self::Float(it) => it.abs_closed(),
        };
    }

    /// `signum` of a member is a member.
    fn signum_closed(&self) -> bool {
        return match self {
            Self::Int(it) => it.signum_closed(),
            Self::Float(it) => it.signum_closed(),
        };
    }
}

/// A type's validation: up to two domains (ADR 0006), each a set, the
/// consumer's functions (callbacks) that narrow it, or both. `domain` is
/// the API domain, what other types see; `refine`, a subset of it, is the
/// accepted domain, what validation checks. Every accessor describes the
/// accepted domain (`refine` when present, else `domain`); `api_view` and
/// the `api_*` accessors describe the API domain.
#[derive(Default, Clone)]
pub(crate) struct ValidationCfg {
    /// The accepted validation's callbacks: `domain`'s, then `refine`'s.
    /// `api_view` has `domain`'s alone.
    pub(crate) callbacks: Vec<Function>,
    /// The annotated type, which `Self` names in a callback's path.
    owner: Option<TokenStream>,
    /// The set of `domain`: the API domain without its callbacks.
    pub(crate) domain: Option<Domain>,
    /// `refine`: the accepted domain, which narrows `domain`.
    pub(crate) refine: Option<Refine>,
    /// The accepted domain, resolved.
    resolved: Option<Resolved>,
    /// The validation as the API domain alone decides it, where `refine`
    /// narrows `domain`; set by `resolve`.
    api: Option<Box<ValidationCfg>>,
    /// Per pointer width, the values the `refine` set admits outside
    /// `domain`, which `refine`'s callbacks must reject; set by `resolve`
    /// where there are some.
    escapes: Option<[Values; Width::COUNT]>,
    non_zero: bool,
    /// The value type `resolve` typed the domains for, once it has.
    subject: Option<Num>,
}

/// `refine`: the accepted domain (ADR 0006). Its callbacks run after
/// `domain`'s, for the accepted validation only.
#[derive(Clone)]
pub(crate) struct Refine {
    /// The accepted set; `None` keeps `domain`'s.
    pub(crate) set: Option<Domain>,
    /// The callbacks only the accepted validation runs.
    pub(crate) callbacks: Vec<Function>,
    /// The value after `refine =`, for diagnostics.
    pub(crate) span: Span,
}

impl Parse for Refine {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let condition = input.parse::<Condition>()?;
        return Ok(Self {
            set: condition.set,
            callbacks: condition.functions,
            span: condition.span,
        });
    }
}

/// The call of `callback`, a function a domain names, on `value`. The path
/// is anchored where the code is hidden
/// ([`crate::zmachinery::hide::anchor_path`]), and `Self` becomes `owner`,
/// the annotated type: the call may stand in another type's impl.
pub(crate) fn call_callback(
    callback: &Function,
    owner: Option<&TokenStream>,
    value: &TokenStream,
) -> TokenStream {
    let path = crate::zmachinery::hide::anchor_path(&callback.path);
    let own = path.leading_colon.is_none()
        && path.segments.first().is_some_and(|it| it.ident == "Self");
    return match owner {
        Some(owner) if own => {
            let rest = path.segments.iter().skip(1);
            quote! { <#owner>#(::#rest)*(#value) }
        }
        _ => quote! { #path(#value) },
    };
}

impl ValidationCfg {
    /// Names the annotated type, for callbacks written `Self::check(_)`.
    pub(crate) fn bind_owner(
        &mut self,
        owner: TokenStream,
    ) {
        if let Some(api) = &mut self.api {
            api.bind_owner(owner.clone());
        }
        self.owner = Some(owner);
    }

    /// The call of `callback` on `value` ([`call_callback`]).
    pub(crate) fn call(
        &self,
        callback: &Function,
        value: &TokenStream,
    ) -> TokenStream {
        return call_callback(callback, self.owner.as_ref(), value);
    }

    /// The checks of `value` in the order `emit` runs them, each with the
    /// verdict of its failure: the set, then each callback.
    pub(crate) fn parts(
        &self,
        value: &TokenStream,
    ) -> Vec<(TokenStream, String)> {
        let set = self.resolved.as_ref().map(|it| {
            return (it.emit(value), format!("not in {}", self.domain_text()));
        });
        let callbacks = self.callbacks.iter().map(|it| {
            return (self.call(it, value), rejected_by([it]));
        });
        return set.into_iter().chain(callbacks).collect();
    }

    /// `callbacks` as a validation of `value` without a domain.
    pub(crate) fn calls(
        &self,
        callbacks: &[Function],
        value: &TokenStream,
    ) -> Validation {
        let calls = callbacks.iter().map(|it| self.call(it, value));
        return Validation::calls(calls.collect());
    }

    /// The validation of `value`: the domain first, then callbacks in
    /// declaration order (ADR 0002), so callbacks only see values the domain
    /// admits.
    pub(crate) fn emit(
        &self,
        value: &TokenStream,
    ) -> Validation {
        let domain = self.resolved.as_ref().map(|it| it.emit(value));
        assert!(
            domain.is_some() || (self.domain.is_none() && !self.non_zero),
            "validation is emitted after the domain is resolved"
        );
        let calls = self.callbacks.iter().map(|it| self.call(it, value));
        return Validation {
            domain,
            callbacks: calls.collect(),
        };
    }

    /// `emit` as one call of `function` on `value`: the owner's function
    /// holding the validation (integral's `is_valid`), so that each
    /// constructor does not repeat it. Nothing to check without validation.
    pub(crate) fn emit_call(
        &self,
        function: &TokenStream,
        value: &TokenStream,
    ) -> Validation {
        let call = self.has_validation().then(|| quote! { #function(#value) });
        return Validation::calls(call.into_iter().collect());
    }

    /// `emit`, where `implied(index)` says whether a `typekin` friend's
    /// domain implies a check: callback `index` first, then the domain's
    /// conjunct `index` after the callbacks. Each check becomes
    /// `(implied || check)`; the order of evaluation stays `emit`'s.
    pub(crate) fn emit_skipping(
        &self,
        value: &TokenStream,
        implied: impl Fn(usize) -> TokenStream,
    ) -> Validation {
        let first = self.callbacks.len();
        let skip = |index| implied(first + index);
        let domain = self.resolved.as_ref().map(|it| match it {
            Resolved::Int(it) => it.emit_skipping(value, skip),
            Resolved::Float(it) => it.emit_skipping(value, skip),
        });
        let callbacks = self.callbacks.iter().enumerate().map(|(i, it)| {
            let skip = implied(i);
            let call = self.call(it, value);
            return quote! { (#skip || #call) };
        });
        return Validation {
            domain,
            callbacks: callbacks.collect(),
        };
    }

    /// Types the domains (and `non_zero`) for the value type, once, where
    /// the type is first known (`Cfg::resolve_domain`); every later step
    /// reads the result (`resolved_for`). With `refine`,
    /// both domains resolve, and the `refine` set must lie in `domain` at
    /// every pointer width (`domain::within::check_refines`); beside
    /// `refine`'s callbacks, the values it admits outside `domain` are
    /// kept for the proof that those callbacks reject them
    /// (`domain::within::refine_escapes`).
    pub(crate) fn resolve(
        &mut self,
        subject: Num,
        math: MathProvider,
    ) -> syn::Result<()> {
        self.api = None;
        self.escapes = None;
        self.subject = Some(subject);
        if let Some(refine) = self.refine.clone() {
            if self.domain.is_none() {
                return refine.span.fail(
                    "`refine` narrows the set of `domain`; declare a \
                    `domain` with a set beside it",
                );
            }
            let Num::Int(int) = subject
            else {
                return refine.span.fail("`refine` requires an integer type");
            };
            let mut api = Self {
                callbacks: self.api_callbacks(),
                refine: None,
                ..self.clone()
            };
            api.resolve(subject, math)?;
            let domain = api.resolved().expect("the API domain is resolved");
            self.resolved = match &refine.set {
                None => api.resolved.clone(),
                Some(set) => {
                    let accepted = set.resolve(int, self.non_zero)?;
                    let text = api.domain_text();
                    match refine.callbacks.is_empty() {
                        true => {
                            check_refines(
                                &accepted,
                                domain,
                                (set.span, &text),
                            )?;
                        }
                        false => {
                            self.escapes =
                                refine_escapes(&accepted, domain, set.span)?;
                        }
                    }
                    Some(Resolved::Int(accepted))
                }
            };
            self.api = Some(Box::new(api));
            return Ok(());
        }
        self.resolved = match (subject, &self.domain, self.non_zero) {
            (Num::Int(subject), Some(domain), non_zero) => {
                Some(Resolved::Int(domain.resolve(subject, non_zero)?))
            }
            (Num::Int(subject), None, true) => {
                Some(Resolved::Int(Domain::non_zero_only(subject)))
            }
            (Num::Float(subject), Some(domain), _) => {
                Some(Resolved::Float(domain.resolve_float(subject, math)?))
            }
            (_, None, _) => None,
        };
        return Ok(());
    }

    /// The value type the domains were resolved for, `None` before
    /// `resolve`.
    pub(crate) fn resolved_for(&self) -> Option<Num> {
        return self.subject;
    }

    /// The validation as the API domain decides it: what other types see
    /// (the published `Within` constants, the "Cannot fail validation"
    /// doc lines, `prove`). Itself without `refine`.
    pub(crate) fn api_view(&self) -> &Self {
        return self.api.as_deref().unwrap_or(self);
    }

    /// The resolved integer API domain, if any.
    pub(crate) fn api_resolved(&self) -> Option<&ResolvedDomain> {
        return self.api_view().resolved();
    }

    /// The API domain as written, for generated documentation.
    pub(crate) fn api_domain_text(&self) -> String {
        return self.api_view().domain_text();
    }

    /// The API domain's validation of `value`: callbacks included, as
    /// `emit` writes it.
    pub(crate) fn api_emit(
        &self,
        value: &TokenStream,
    ) -> Validation {
        return self.api_view().emit(value);
    }

    /// `refine` narrows `domain`.
    pub(crate) fn refined(&self) -> bool {
        return self.api.is_some();
    }

    /// The callbacks only the accepted validation runs: `refine`'s.
    pub(crate) fn refine_callbacks(&self) -> &[Function] {
        return self.refine.as_ref().map_or(&[], |it| &it.callbacks);
    }

    /// The API validation's callbacks: `domain`'s, without `refine`'s.
    fn api_callbacks(&self) -> Vec<Function> {
        let kept = self.callbacks.len() - self.refine_callbacks().len();
        return self.callbacks[..kept].to_vec();
    }

    /// Per pointer width, the values the `refine` set admits outside
    /// `domain`, which `refine`'s callbacks must reject in a constant rustc
    /// evaluates (ADR 0006); `None` where there are none at any width.
    pub(crate) fn escapes(&self) -> Option<&[Values; Width::COUNT]> {
        return self.escapes.as_ref();
    }

    /// The accepted domain as written: the `refine` set, else `domain`.
    pub(crate) fn accepted_domain(&self) -> Option<&Domain> {
        let set = self.refine.as_ref().and_then(|it| it.set.as_ref());
        return set.or(self.domain.as_ref());
    }

    /// The resolved integer domain, if any.
    pub(crate) fn resolved(&self) -> Option<&ResolvedDomain> {
        return match self.resolved.as_ref() {
            Some(Resolved::Int(it)) => Some(it),
            _ => None,
        };
    }

    /// The resolved float domain, if any.
    pub(crate) fn float_domain(&self) -> Option<&ResolvedFloatDomain> {
        return match self.resolved.as_ref() {
            Some(Resolved::Float(it)) => Some(it),
            _ => None,
        };
    }

    /// Some NaN passes the domain (exact before the float width is known).
    /// No domain admits every value, NaN included.
    pub(crate) fn admits_nan(&self) -> bool {
        return self
            .accepted_domain()
            .is_none_or(Domain::admits_nan_untyped);
    }

    /// Negating a valid value always gives a valid value, so `Neg` needs no
    /// check. Callbacks are opaque: any callback rules this out.
    pub(crate) fn neg_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self.resolved.as_ref().is_some_and(Resolved::neg_closed);
    }

    /// `abs` of a valid value is always valid, so `abs` needs no check.
    pub(crate) fn abs_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self.resolved.as_ref().is_some_and(Resolved::abs_closed);
    }

    /// `signum` of a valid value is always valid, so `signum` needs no
    /// check. Callbacks are opaque: any callback rules this out.
    pub(crate) fn signum_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self.resolved.as_ref().is_some_and(Resolved::signum_closed);
    }

    /// A float `min`, `max`, or `clamp` of valid values is always valid, so
    /// they need no check: each returns one of its operands, except a NaN
    /// of either sign. Callbacks are opaque, so they rule this out where a
    /// NaN passes the domain.
    pub(crate) fn select_closed(&self) -> bool {
        return self.float_domain().is_some_and(|it| {
            return it.select_closed()
                && (self.callbacks.is_empty() || !it.admits_nan());
        });
    }

    /// `x + 1` of a valid `x` is valid wherever it does not overflow, so
    /// `next` needs no check. Callbacks are opaque: any callback rules this
    /// out.
    pub(crate) fn successor_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self
                .resolved()
                .is_some_and(ResolvedDomain::successor_closed);
    }

    /// The accepted set as written (with `with = non_zero` folded in), for
    /// generated documentation and failure messages.
    pub(crate) fn domain_text(&self) -> String {
        let text = self.accepted_domain().map(|it| it.text().to_string());
        return match (text, self.non_zero) {
            (Some(text), false) => text,
            (Some(text), true) => format!("({text}) & !{{0}}"),
            (None, true) => "!{0}".to_string(),
            (None, false) => String::new(),
        };
    }

    /// The accepted domain as a domain expression, callbacks included:
    /// `(1..=9 | 20..) & self::is_even(_)`. The set comes first, as
    /// validation checks it. `None` without validation.
    pub(crate) fn domain_dsl(&self) -> Option<String> {
        let set = match self.accepted_domain() {
            Some(set) if !self.callbacks.is_empty() && !self.non_zero => {
                set.operand()
            }
            _ => self.domain_text(),
        };
        let set = (!set.is_empty()).then_some(set);
        let callbacks =
            self.callbacks.iter().map(|it| format!("{}(_)", it.written));
        let parts = set.into_iter().chain(callbacks).vec();
        return (!parts.is_empty()).then(|| parts.join(" & "));
    }

    /// What validation demands, for failure messages: `not in {domain}`
    /// (the accepted domain, so the message names what is checked),
    /// `rejected by {callbacks}` (each by its last segment), or both;
    /// `None` without validation.
    pub(crate) fn verdict(&self) -> Option<String> {
        let domain = self.domain_text();
        let callbacks = self.callbacks.is_empty();
        return match (domain.is_empty(), callbacks) {
            (true, true) => None,
            (false, true) => Some(format!("not in {domain}")),
            (true, false) => Some(rejected_by(&self.callbacks)),
            (false, false) => Some(format!(
                "not in {domain} or {}",
                rejected_by(&self.callbacks)
            )),
        };
    }

    /// Prefer a shorter equivalent set for documentation only. Messages
    /// and the public `DOMAIN` constant keep the caller's spelling.
    fn doc_domain(&self) -> String {
        let written = self.domain_text();
        let compact = match &self.resolved {
            Some(Resolved::Int(domain)) => domain.interval_text(),
            Some(Resolved::Float(domain))
                if written.contains([
                    '|',
                    '&',
                    '(',
                ]) =>
            {
                domain.interval_text()
            }
            _ => None,
        };
        return compact
            .filter(|it| it.len() < written.len())
            .unwrap_or(written);
    }

    /// The accepted set, intersected with any opaque callbacks.
    pub(crate) fn summary(&self) -> Option<String> {
        if !self.has_validation() {
            return None;
        }
        let domain = self.doc_domain();
        let mut text = if domain.is_empty() {
            String::new()
        }
        else {
            format!("`{domain}`")
        };
        for callback in &self.callbacks {
            if !text.is_empty() {
                text.push_str(" ∩ ");
            }
            text.push('`');
            text.push_str(&callback.name().to_string());
            text.push('`');
        }
        return Some(text);
    }
}

/// `rejected by is_even, is_small`: the verdict of callbacks.
pub(crate) fn rejected_by<'a>(
    callbacks: impl IntoIterator<Item = &'a Function>
) -> String {
    return format!("rejected by {}", callback_names(callbacks));
}

/// `is_even, is_small`: each callback by its last segment.
pub(crate) fn callback_names<'a>(
    callbacks: impl IntoIterator<Item = &'a Function>
) -> String {
    return callbacks
        .into_iter()
        .map(|it| it.name().to_string())
        .collect::<Vec<_>>()
        .join(", ");
}

impl ValidationCfg {
    pub(crate) fn has_validation(&self) -> bool {
        return !self.callbacks.is_empty()
            || self.domain.is_some()
            || self.non_zero;
    }

    /// Fails with `message` about the validation: at its first callback,
    /// else at the accepted domain.
    pub(crate) fn fail_at<T>(
        &self,
        message: String,
    ) -> syn::Result<T> {
        if let Some(callback) = self.callbacks.first() {
            return callback.path.fail(message);
        }
        return match self.accepted_domain() {
            Some(domain) => domain.span.fail(message),
            None => Span::call_site().fail(message),
        };
    }

    /// Zero is rejected at every pointer width. Exact: it reads the
    /// resolved domain (with `non_zero`), so it runs after resolution.
    pub(crate) fn domain_excludes_zero(&self) -> bool {
        return match &self.resolved {
            Some(Resolved::Int(it)) => it.excludes_in(|_| Int::NonNegative(0)),
            Some(Resolved::Float(_)) => false,
            None => {
                assert!(
                    self.domain.is_none() && !self.non_zero,
                    "the zero probe runs after the domain is resolved"
                );
                false
            }
        };
    }

    /// The domain (with `non_zero`) admits the primitive's default, `0` or
    /// `+0.0`, at every pointer width; callbacks are not consulted. Exact
    /// once resolved, which callers need.
    pub(crate) fn domain_admits_zero(&self) -> bool {
        return match &self.resolved {
            Some(Resolved::Int(it)) => Width::ALL
                .into_iter()
                .all(|width| it.contains(Int::NonNegative(0), width)),
            Some(Resolved::Float(it)) => it.contains(0.0),
            None => {
                assert!(
                    self.domain.is_none() && !self.non_zero,
                    "the zero probe runs after the domain is resolved"
                );
                true
            }
        };
    }

    pub(crate) fn require_non_zero(
        &mut self,
        required: bool,
    ) {
        self.non_zero = required;
    }

    pub(crate) fn parse_attr(
        &mut self,
        attr: Key,
        input: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::Domain => {
                let domain = input.parse::<Condition>()?;
                let refine = self.refine_callbacks().to_vec();
                self.domain = domain.set;
                self.callbacks = domain.functions;
                self.callbacks.extend(refine);
            }
            Key::Refine => {
                let refine: Refine = input.parse()?;
                self.callbacks.extend_from_slice(&refine.callbacks);
                self.refine = Some(refine);
            }
            _ => return Ok(false),
        };

        return Ok(true);
    }
}

/// Fails with `message` at the generic parameters, else at the `where`
/// clause, of an item that may have neither.
pub(crate) fn reject_generics(
    generics: &syn::Generics,
    message: &str,
) -> syn::Result<()> {
    if !generics.params.is_empty() {
        return generics.params.fail(message);
    }
    if let Some(clause) = &generics.where_clause {
        return clause.fail(message);
    }
    return Ok(());
}

/// The one field of a tuple struct, else `shape` (the expected shape) at
/// the item's name or fields.
pub(crate) fn sole_field<'a>(
    item: &'a syn::ItemStruct,
    shape: &str,
) -> syn::Result<&'a syn::Field> {
    return match &item.fields {
        syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
            Ok(&fields.unnamed[0])
        }
        syn::Fields::Unit => item.ident.fail(shape),
        fields => fields.fail(shape),
    };
}

/// `ty` as its shape checks see it: without the invisible groups a
/// `macro_rules!` fragment (`$t:ty`) wraps it in, and without parentheses.
pub(crate) fn peeled(ty: &Type) -> &Type {
    let mut ty = ty;
    loop {
        ty = match ty {
            Type::Group(it) => &it.elem,
            Type::Paren(it) => &it.elem,
            _ => return ty,
        };
    }
}

pub(crate) fn get_concrete_type(
    item: &syn::Item
) -> syn::Result<(&Ident, &Visibility)> {
    const MSG: &str = "friendship only supports struct, enum, and union targets that have no generics";

    let span = item.span();

    let (target, visibility, generics) = match item {
        syn::Item::Struct(item) => (&item.ident, &item.vis, &item.generics),
        syn::Item::Enum(item) => (&item.ident, &item.vis, &item.generics),
        syn::Item::Union(item) => (&item.ident, &item.vis, &item.generics),
        _ => return span.fail(MSG),
    };

    if !generics.params.is_empty() || generics.where_clause.is_some() {
        return span.fail(MSG);
    }

    return Ok((target, visibility));
}

/// A standard trait an annotated item may name in its `#[derive]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StdTrait {
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
}

impl StdTrait {
    /// Every variant with its path under `core` and `std`, module and name,
    /// in declaration order: `ROWS[i].0 as usize == i`.
    const ROWS: &'static [(Self, &'static str, &'static str)] = &[
        (Self::Clone, "clone", "Clone"),
        (Self::Copy, "marker", "Copy"),
        (Self::Debug, "fmt", "Debug"),
        (Self::Default, "default", "Default"),
        (Self::Eq, "cmp", "Eq"),
        (Self::Hash, "hash", "Hash"),
        (Self::Ord, "cmp", "Ord"),
        (Self::PartialEq, "cmp", "PartialEq"),
        (Self::PartialOrd, "cmp", "PartialOrd"),
    ];

    /// The trait `path` names: its name alone, or its whole path under
    /// `core` or `std`.
    fn of(path: &Path) -> Option<Self> {
        let segments = path.segments.iter().map(|it| &it.ident).vec();
        return Self::ROWS
            .iter()
            .find(|(_, module, name)| match segments.as_slice() {
                [only] => path.leading_colon.is_none() && *only == name,
                [
                    root,
                    inner,
                    last,
                ] => {
                    (*root == "core" || *root == "std")
                        && *inner == module
                        && *last == name
                }
                _ => false,
            })
            .map(|(it, ..)| *it);
    }

    fn name(self) -> &'static str {
        return Self::ROWS[self as usize].2;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = StdTrait::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].0 as usize == index);
        index += 1;
    }
};

/// Removes the first `#[derive]` entry naming `std` and returns it as
/// written: bare, or by its full `core::`/`std::` path. A `derive` it
/// empties is removed.
pub(crate) fn take_derive(
    attrs: &mut Vec<Attribute>,
    std: StdTrait,
) -> syn::Result<Option<Path>> {
    for index in 0..attrs.len() {
        if !attrs[index].path().is_ident(DERIVE) {
            continue;
        }
        let mut traits = attrs[index]
            .parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)?
            .into_iter()
            .vec();
        let Some(position) =
            traits.iter().position(|it| StdTrait::of(it) == Some(std))
        else {
            continue;
        };
        let taken = traits.remove(position);
        match (traits.is_empty(), &mut attrs[index].meta) {
            (true, _) => {
                attrs.remove(index);
            }
            (false, syn::Meta::List(list)) => {
                list.tokens = quote! { #(#traits),* };
            }
            (false, _) => unreachable!("`parse_args` read a list"),
        }
        return Ok(Some(taken));
    }
    return Ok(None);
}

const DERIVE: &str = "derive";

/// What an annotated item may write itself once `without = FLAG` turns
/// typekin's own off.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ItemAttr {
    /// `#[derive(Trait)]`, in place of typekin's impl.
    Derive(StdTrait),
}

/// The lint attributes an annotated item takes.
pub(crate) const LINT_ATTRIBUTES: [&str; 5] = [
    "allow",
    "deny",
    "expect",
    "forbid",
    "warn",
];

/// Rejects every attribute of an annotated item that typekin does not
/// handle: another macro or derive could change the type or build it
/// without validation. The item takes doc comments, lint attributes, and
/// what `owned` lists while its flag is off, each with the flag of
/// typekin's own; its fields and variants take doc comments and `nested`.
/// Runs after `take_derive` has consumed what typekin generates instead.
pub(crate) fn check_attributes<F: Flag>(
    item: &impl Hideable,
    nested: &[&str],
    owned: &[(ItemAttr, F)],
    flags: Flags<F>,
) -> syn::Result<()> {
    for attribute in item.attrs() {
        let path = attribute.path();
        if path.is_ident("doc")
            || LINT_ATTRIBUTES.iter().any(|it| path.is_ident(it))
        {
            continue;
        }
        if path.is_ident("repr") {
            return attribute.fail("typekin writes the item's `#[repr]`");
        }
        if !path.is_ident(DERIVE) {
            return unsupported(attribute);
        }
        let traits = attribute
            .parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)?;
        for written in &traits {
            let Some(std) = StdTrait::of(written)
            else {
                return written.fail(format!(
                    "typekin types do not support `#[derive({})]`",
                    spelled(written),
                ));
            };
            admit(written, ItemAttr::Derive(std), owned, flags)?;
        }
    }
    for attribute in item.nested_attributes() {
        let path = attribute.path();
        if !path.is_ident("doc") && !nested.iter().any(|it| path.is_ident(it)) {
            return unsupported(attribute);
        }
    }
    return Ok(());
}

/// `attribute` is none typekin handles.
fn unsupported(attribute: &Attribute) -> syn::Result<()> {
    return attribute.fail(format!(
        "typekin types do not support `#[{}]`",
        spelled(attribute.path()),
    ));
}

/// Accepts `attr`, written at `at`, where `owned` lists it and its flag is
/// off.
fn admit<F: Flag>(
    at: &impl Spanned,
    attr: ItemAttr,
    owned: &[(ItemAttr, F)],
    flags: Flags<F>,
) -> syn::Result<()> {
    let flag = owned
        .iter()
        .find(|(it, _)| *it == attr)
        .map(|(_, flag)| *flag);
    return match (flag, attr) {
        (Some(flag), _) if !flags.has(flag) => Ok(()),
        (Some(flag), ItemAttr::Derive(std)) => at.fail(format!(
            "typekin generates `{}`; `without = {}` lets the item derive it",
            std.name(),
            flag.name(),
        )),
        (None, ItemAttr::Derive(std)) => at.fail(format!(
            "typekin types do not support `#[derive({})]`",
            std.name(),
        )),
    };
}

pub(crate) fn list<T: Parse>(
    stream: ParseStream
) -> syn::Result<impl Iterator<Item = T>> {
    let content;
    let _ = bracketed!(content in stream);

    let items =
        Punctuated::<T, Token![,]>::parse_terminated(&content)?.into_iter();

    return Ok(items);
}

/// `{a, b}`: a braced, comma-separated set.
pub(crate) fn set<T: Parse>(
    stream: ParseStream
) -> syn::Result<impl Iterator<Item = T>> {
    let content;
    let _ = braced!(content in stream);

    let items =
        Punctuated::<T, Token![,]>::parse_terminated(&content)?.into_iter();

    return Ok(items);
}

pub(crate) fn one_or_list<T: Parse>(
    stream: ParseStream
) -> syn::Result<impl Iterator<Item = T>> {
    let (one, many) = if stream.peek(syn::token::Bracket) {
        (None, Some(list(stream)?))
    }
    else {
        (Some(stream.parse::<T>()?), None)
    };

    return Ok(one.into_iter().chain(many.into_iter().flatten()));
}

pub(crate) fn arg_or_list<T: Parse>(
    stream: ParseStream
) -> syn::Result<Vec<T>> {
    return if stream.peek(syn::token::Paren) {
        Ok(tuple(stream)?.vec())
    }
    else {
        let one = stream.parse::<T>()?;
        Ok(vec![one])
    };
}

pub(crate) fn tuple<T: Parse>(
    stream: ParseStream
) -> syn::Result<impl Iterator<Item = T>> {
    let content;
    let _ = parenthesized!(content in stream);
    let many =
        Punctuated::<T, Token![,]>::parse_terminated(&content)?.into_iter();
    return Ok(many);
}

/// The form of a generated function beside the method it forwards to.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Form {
    /// `{name}`: the method's own name.
    Regular,
    /// `try_{name}`: the method's effect, validated into a `Result`.
    Try,
    /// `checked_{name}`: the operation checked first and validated into an
    /// `Option`, for a method core has no checked form of.
    Checked,
}

impl Form {
    /// What the form puts before the method's name in the generated
    /// function's name.
    pub(crate) fn prefix(self) -> &'static str {
        return match self {
            Self::Regular => "",
            Self::Try => "try_",
            Self::Checked => "checked_",
        };
    }
}

/// A configuration argument key, `key = ...`, as read by [`parse_inner`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum Key {
    Allow,
    Case,
    Chars,
    Conversion,
    Domain,
    Error,
    Forbid,
    Friend,
    Integral,
    Konst,
    Len,
    LitName,
    LitPath,
    Math,
    Message,
    Noun,
    Parsed,
    Produce,
    Overlay,
    Prove,
    Refine,
    Relation,
    Repr,
    Round,
    ExternalPath,
    Scope,
    Seal,
    Serde,
    Std,
    Storage,
    Tree,
    UnsafeCode,
    Value,
    ValueName,
    With,
    Without,
}

impl Named for Key {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Allow, "allow"),
        (Self::Case, "case"),
        (Self::Chars, "chars"),
        (Self::Conversion, "conversion"),
        (Self::Domain, "domain"),
        (Self::Error, "error"),
        (Self::Forbid, "forbid"),
        (Self::Friend, "friend"),
        (Self::Integral, "integral"),
        (Self::Konst, "konst"),
        (Self::Len, "len"),
        (Self::LitName, "lit_name"),
        (Self::LitPath, "lit_path"),
        (Self::Math, "math"),
        (Self::Message, "message"),
        (Self::Noun, "noun"),
        (Self::Parsed, "parsed"),
        (Self::Produce, "produce"),
        (Self::Overlay, "overlay"),
        (Self::Prove, "prove"),
        (Self::Refine, "refine"),
        (Self::Relation, "relation"),
        (Self::Repr, "repr"),
        (Self::Round, "round"),
        (Self::ExternalPath, "external_path"),
        (Self::Scope, "scope"),
        (Self::Seal, "seal"),
        (Self::Serde, "serde"),
        (Self::Std, "std"),
        (Self::Storage, "storage"),
        (Self::Tree, "tree"),
        (Self::UnsafeCode, "unsafe_code"),
        (Self::Value, "value"),
        (Self::ValueName, "value_name"),
        (Self::With, "with"),
        (Self::Without, "without"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Key::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

/// Where a `key = value` list is parsed, which decides the keys
/// [`rejection`] rules out there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Site {
    /// A macro's own arguments or an overlay body: no rule rejects a key, and
    /// the family reports a key it does not take as an unknown attribute.
    Root,
    /// The arguments of a fixed-overlay macro (`circular`, `point`, …).
    FixedOverlay,
    /// Bitflag's `integral = [..]`.
    Nested,
    /// The arguments of `packed`.
    Packed,
    /// The arguments of `text`.
    Text,
}

/// A key a site rejects, with its message.
const REJECTIONS: &[(Site, Key, &str)] = &[
    (
        Site::FixedOverlay,
        Key::Overlay,
        "overlay is selected by this macro",
    ),
    (
        Site::Nested,
        Key::Konst,
        "constness is specified in multiple places",
    ),
    (
        Site::Nested,
        Key::Tree,
        "bitflag integral configuration does not support tree",
    ),
    (
        Site::Nested,
        Key::ExternalPath,
        "external_path belongs on the bitflag root, not in integral = [..]",
    ),
    (
        Site::Nested,
        Key::UnsafeCode,
        "unsafe_code belongs on the bitflag root, not in integral = [..]",
    ),
    (
        Site::Text,
        Key::Refine,
        "`text` does not support `refine`; narrow its `domain` itself",
    ),
    (
        Site::Nested,
        Key::Noun,
        "noun belongs on the bitflag root, not in integral = [..]",
    ),
    (
        Site::Nested,
        Key::Message,
        "message belongs on the bitflag root, not in integral = [..]",
    ),
];

/// Why `site` rejects `key`, when a rule says it does. [`parse_inner`] asks
/// before the family sees the key and reports the answer at the key.
pub(crate) fn rejection(
    site: Site,
    key: Key,
) -> Option<&'static str> {
    return REJECTIONS
        .iter()
        .find(|(at, rejected, _)| *at == site && *rejected == key)
        .map(|(_, _, message)| *message);
}

impl Site {
    /// What a key the family does not take is called here: `packed` names
    /// it, and the other sites report an unknown attribute.
    fn unsupported(
        self,
        key: Key,
    ) -> Option<String> {
        return match self {
            Self::Packed => {
                Some(format!("`packed` does not support `{}`", key.name()))
            }
            Self::Root | Self::FixedOverlay | Self::Nested | Self::Text => None,
        };
    }
}

/// Parses `key = value, ...` at `site`. A repeated key is a duplicated arg,
/// a key [`rejection`] rules out at `site` fails with the rule's message,
/// and a key `on_attr` rejects fails as [`Site::unsupported`] names it, or
/// like a name outside [`Key`] as an unknown attribute; all at the key span.
///
/// `on_attr` parses the value after `=` and returns `Ok(true)`, or returns
/// `Ok(false)` to reject the key; it must reject before consuming any
/// input.
pub(crate) fn parse_inner(
    stream: ParseStream,
    site: Site,
    mut on_attr: impl FnMut(Key, ParseStream) -> syn::Result<bool>,
) -> syn::Result<()> {
    let mut seen = BTreeSet::new();

    while !stream.is_empty() {
        let here = stream.span();
        let key = parse_key(stream)?;
        if key.is_some_and(|key| !seen.insert(key)) {
            return here.fail("duplicated arg");
        }

        stream.parse::<Token![=]>()?;

        if let Some(message) = key.and_then(|key| rejection(site, key)) {
            return here.fail(message);
        }
        if !key.map_or(Ok(false), |key| on_attr(key, stream))? {
            return match key.and_then(|key| site.unsupported(key)) {
                Some(message) => here.fail(message),
                None => here.fail("unknown attribute"),
            };
        }

        if !stream.is_empty() {
            stream.parse::<Token![,]>()?;
        }
    }
    return Ok(());
}

/// [`Key::of`] an identifier; `None` for `_`, `mod`, `in` and other names.
/// `mod` and `in` are keywords `Ident` rejects, so they read as unknown
/// keys; other keywords stay "expected identifier".
fn parse_key(stream: ParseStream) -> syn::Result<Option<Key>> {
    if stream.peek(Token![_]) {
        let _: Token![_] = stream.parse()?;
        return Ok(None);
    }
    if stream.peek(Token![mod]) {
        let _: Token![mod] = stream.parse()?;
        return Ok(None);
    }
    if stream.peek(Token![in]) {
        let _: Token![in] = stream.parse()?;
        return Ok(None);
    }
    let key: Ident = stream.parse()?;
    return Ok(Key::of(&key.to_string()));
}
