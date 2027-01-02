//! Things that several kinds of types need. From top to bottom:
//!
//! - [`Named`]: words that you can write in the attribute, such as
//!   `math = core`.
//! - [`NIGHTLY`], [`allows_unsafe`]: what the build allows.
//! - [`Konst`]: what can be `const`.
//! - [`FnAttrs`], [`ScopeLint`]: attributes of the generated code.
//! - [`Failure`], [`Messages`]: the text of all error messages.
//! - [`ErrorEnum`]: the error types.
//! - [`Validation`], [`ValidationCfg`]: the check of a value.
//! - [`check_attributes`]: which other attributes your type can have.
//! - [`Key`], [`parse_inner`]: all settings, and how they are read.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
    TokenTree,
};
use quote::{
    ToTokens,
    quote,
    quote_spanned,
};
use syn::ext::IdentExt as _;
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
use testable::testable;

use crate::domain::float::{
    MathProvider,
    ResolvedFloatDomain,
};
use crate::domain::int::ResolvedDomain;
use crate::domain::syntax::{
    Condition,
    Domain,
    EVERY,
    Function,
};
use crate::machinery::flags::{
    Flag,
    Flags,
};
use crate::machinery::hide::Hideable;
use crate::machinery::names::{
    generated,
    lifetime,
};
use crate::machinery::runner::{
    MkErr,
    ToCollection,
    spelled,
};
use crate::machinery::values::{
    Int,
    Num,
    Width,
};

/// A path that can be compared and sorted, by the way you wrote it.
#[derive(Clone)]
pub(crate) struct PathIdentity {
    path: Path,
    identity: String,
}

impl PathIdentity {
    /// Prepares it.
    pub(crate) fn new(path: Path) -> Self {
        return Self {
            identity: path.to_token_stream().to_string(),
            path,
        };
    }

    /// The path.
    pub(crate) fn path(&self) -> &Path {
        return &self.path;
    }

    /// The path as text.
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

/// Stops the build if a table is not in the order of its enum: row 0 must be
/// for the first variant, and so on. `$field` is where a row has the variant.
macro_rules! assert_in_order {
    ($table:expr, $field:tt) => {
        const _: () = {
            let table = $table;
            let mut index = 0;
            while index < table.len() {
                assert!(table[index].$field as usize == index);
                index += 1;
            }
        };
    };
}
pub(crate) use assert_in_order;

/// An enum whose variants have a name. All names of an enum are in one table.
pub(crate) trait Named: Copy + 'static {
    /// All variants and their names, in the order of the enum.
    const TABLE: &'static [(Self, &'static str)];

    /// The row in the table.
    fn index(self) -> usize;

    /// The name of this variant.
    fn name(self) -> &'static str {
        return Self::TABLE[self.index()].1;
    }

    /// The variant with this name.
    fn of(name: &str) -> Option<Self> {
        return Self::TABLE
            .iter()
            .find(|(_, text)| *text == name)
            .map(|(it, _)| *it);
    }

    /// All variants.
    fn items() -> impl Iterator<Item = Self> {
        return Self::TABLE.iter().map(|(it, _)| *it);
    }
}

/// An error message with all names: ``expected `a`, `b`, or `c` ``.
fn expected_choice<T: Named>() -> String {
    let names = T::TABLE.iter().map(|(_, name)| format!("`{name}`")).vec();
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

/// Reads one of the names. Keywords work too.
pub(crate) fn parse_choice<T: Named>(input: ParseStream) -> syn::Result<T> {
    let span = input.span();
    let name = input.call(Ident::parse_any).ok();
    return match name.and_then(|it| T::of(&it.to_string())) {
        Some(it) => Ok(it),
        None => span.fail(expected_choice::<T>()),
    };
}

/// The same, and where you wrote it.
pub(crate) fn parse_spanned_choice<T: Named>(
    input: ParseStream
) -> syn::Result<(T, Span)> {
    let span = input.span();
    return Ok((parse_choice(input)?, span));
}

/// Whether the generated code may use what only a nightly compiler has: the
/// Cargo feature `nightly` (ADR 0010). Cargo features count for every type of
/// the build.
pub(crate) const NIGHTLY: bool = cfg!(feature = "nightly");

/// Who decides whether generated code may use `unsafe` where that makes it
/// faster (ADR 0011). The variable `TYPEKIN_UNSAFE` chooses this for the whole
/// build.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum UnsafePolicy {
    /// Each type, with its overlay `unsafe`.
    Auto,
    /// No type may, whatever it asks for.
    AlwaysForbidden,
    /// Every type does, whether it asks for it or not. Only a test flag
    /// chooses this.
    AlwaysRequired,
}

/// What `TYPEKIN_UNSAFE` says, unless `TYPEKIN_TEST_FLAGS` overrules it. rustc
/// records that it read the variables, so Cargo notices when they change. Both
/// are always read, so an invalid value stops the build even if the other
/// variable decides.
pub(crate) const UNSAFE_POLICY: UnsafePolicy =
    UnsafePolicy::of(option_env!("TYPEKIN_UNSAFE"))
        .overruled(TestFlags::of(option_env!("TYPEKIN_TEST_FLAGS")));

impl UnsafePolicy {
    /// Reads a value of the variable. Spaces around it don't count, but a value
    /// of only spaces is not an empty one. An unknown value stops the build of
    /// this crate.
    #[testable]
    const fn of(value: Option<&str>) -> Self {
        let Some(value) = value
        else {
            return Self::Auto;
        };
        if value.is_empty() {
            return Self::Auto;
        }
        return match value.as_bytes().trim_ascii() {
            b"auto" => Self::Auto,
            b"always_forbidden" => Self::AlwaysForbidden,
            _ => panic!(
                "TYPEKIN_UNSAFE must be unset, empty, auto or always_forbidden"
            ),
        };
    }

    /// The same policy, unless a test flag asks for another one.
    #[testable]
    const fn overruled(
        self,
        flags: TestFlags,
    ) -> Self {
        return match flags.unsafe_always_required {
            true => Self::AlwaysRequired,
            false => self,
        };
    }

    /// Whether a type may use `unsafe`. `requested` says whether it has the
    /// overlay `unsafe`.
    #[testable]
    const fn allows(
        self,
        requested: bool,
    ) -> bool {
        return match self {
            Self::Auto => requested,
            Self::AlwaysForbidden => false,
            Self::AlwaysRequired => true,
        };
    }
}

/// What the variable `TYPEKIN_TEST_FLAGS` turns on for the whole build. It is
/// only for typekin's own tests and measurements, so users don't get to know
/// it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TestFlags {
    /// `unsafe__always_required`: every type uses `unsafe`, whatever its
    /// overlays and `TYPEKIN_UNSAFE` say.
    pub(crate) unsafe_always_required: bool,
}

impl TestFlags {
    /// Reads a value of the variable: words with a comma between them, and
    /// maybe one after the last. Spaces around the whole value don't count, but
    /// a value of only spaces is not an empty one. Anything else stops the
    /// build of this crate.
    #[testable]
    const fn of(value: Option<&str>) -> Self {
        let mut this = Self {
            unsafe_always_required: false,
        };
        let Some(value) = value
        else {
            return this;
        };
        if value.is_empty() {
            return this;
        }
        let mut rest = value.as_bytes().trim_ascii();
        loop {
            let (word, tail) = rest.split_at(Self::word_length(rest));
            if word.is_empty()
                || word[0].is_ascii_digit()
                || !matches!(
                    tail,
                    [] | [
                        b',',
                        ..
                    ]
                )
            {
                panic!(
                    "TYPEKIN_TEST_FLAGS must be unset, empty or a \
                    comma-separated list of words; a word has only ASCII \
                    letters, digits and underscores, and starts with no digit"
                );
            }
            match word {
                b"unsafe__always_required" => {
                    this.unsafe_always_required = true;
                }
                _ => panic!(
                    "TYPEKIN_TEST_FLAGS has an unknown flag; the only one is \
                    unsafe__always_required"
                ),
            }
            match tail {
                [] | [_] => return this,
                [
                    _,
                    more @ ..,
                ] => rest = more,
            }
        }
    }

    /// How many bytes at the start can belong to a word.
    const fn word_length(text: &[u8]) -> usize {
        let mut length = 0;
        while length < text.len()
            && (text[length].is_ascii_alphanumeric() || text[length] == b'_')
        {
            length += 1;
        }
        return length;
    }
}

/// Whether the code of a type may use `unsafe`. `requested` says whether the
/// type has the overlay `unsafe`.
pub(crate) const fn allows_unsafe(requested: bool) -> bool {
    return UNSAFE_POLICY.allows(requested);
}

/// Something that may be `const`. Some of it only works in nightly (ADR 0010).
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
    Iterator,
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
    /// The impls for the traits of the facet module.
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

/// What it needs to be `const`.
struct KonstRow {
    konst: Konsts,
    since: Konst,
}

impl KonstRow {
    /// Only in nightly.
    const fn nightly(konst: Konsts) -> Self {
        return Self {
            konst,
            since: Konst::Nightly,
        };
    }

    /// In every version of Rust that typekin supports.
    const fn stable(konst: Konsts) -> Self {
        return Self {
            konst,
            since: Konst::Stable,
        };
    }
}

impl Konsts {
    /// A row for every variant, in the order of the enum.
    const ROWS: &[KonstRow] = &[
        KonstRow::nightly(Self::Add),
        KonstRow::nightly(Self::And),
        KonstRow::nightly(Self::Bit),
        KonstRow::nightly(Self::Clone),
        KonstRow::nightly(Self::Comparison),
        KonstRow::nightly(Self::Conversion),
        KonstRow::stable(Self::CoreFloat),
        KonstRow::stable(Self::CoreInt),
        KonstRow::nightly(Self::Default),
        KonstRow::nightly(Self::Div),
        KonstRow::nightly(Self::Eq),
        KonstRow::nightly(Self::Friendship),
        KonstRow::nightly(Self::From),
        KonstRow::nightly(Self::Iterator),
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
        KonstRow::stable(Self::TextAccess),
        KonstRow::nightly(Self::TotalCmp),
        KonstRow::nightly(Self::TryInto),
        KonstRow::stable(Self::TryMake),
        KonstRow::nightly(Self::UnsignedBigint),
        KonstRow::stable(Self::Value),
        KonstRow::nightly(Self::Xor),
    ];
}

assert_in_order!(Konsts::ROWS, konst);

/// How much of a type is `const`. With `without = konst` it is `None`.
/// Otherwise the Cargo feature `nightly` decides.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Konst {
    None,
    /// What the oldest version of Rust that typekin supports can do.
    Stable,
    Nightly,
}

impl Default for Konst {
    fn default() -> Self {
        return match NIGHTLY {
            true => Self::Nightly,
            false => Self::Stable,
        };
    }
}

impl Konst {
    /// The level of a type that has the part `konst`, or that doesn't.
    pub(crate) fn of(on: bool) -> Self {
        return match on {
            true => Self::default(),
            false => Self::None,
        };
    }

    /// Whether one of these can be `const`. If you need all of them, ask for
    /// each one separately.
    pub(crate) fn enables(
        self,
        flags: &[Konsts],
    ) -> bool {
        return flags
            .iter()
            .any(|&flag| self >= Konsts::ROWS[flag as usize].since);
    }

    /// `[const]`, or nothing. For bounds: `T: [const] Add`.
    pub(crate) fn maybe_const(is_const: bool) -> Option<TokenStream> {
        return is_const.then(|| quote! { [const] });
    }

    /// `const`, or nothing.
    pub(crate) fn konst(is_const: bool) -> Option<TokenStream> {
        return is_const.then(|| quote! { const });
    }

    /// `+ [const] Destruct`, or nothing. A `const` function needs it to drop a
    /// value of a generic type.
    fn destruct(is_const: bool) -> Option<TokenStream> {
        return is_const.then(|| quote! { + [const] ::core::marker::Destruct });
    }

    /// A bound with both of them.
    pub(crate) fn bound(
        is_const: bool,
        bound: TokenStream,
    ) -> TokenStream {
        let maybe_const = Self::maybe_const(is_const);
        let destruct = Self::destruct(is_const);
        return quote! { #maybe_const #bound #destruct };
    }

    /// The derive for `Clone`.
    pub(crate) fn derive_clone(self) -> TokenStream {
        return Self::derive_when(
            self.enables(&[Konsts::Clone]),
            quote! { ::core::clone::Clone },
        );
    }

    /// `#[derive_const(…)]` or `#[derive(…)]`.
    pub(crate) fn derive_when(
        is_konst: bool,
        traits: TokenStream,
    ) -> TokenStream {
        let meta = Self::derive_meta(is_konst, traits);
        return quote! { #[#meta] };
    }

    /// The same without `#[…]`, for a `cfg_attr`.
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

/// `#[derive(…)]` with the full path. You could have a macro called `derive`
/// yourself.
pub(crate) fn derive_attr(traits: impl ToTokens) -> TokenStream {
    return quote! { #[::core::prelude::v1::derive(#traits)] };
}

/// `#[repr(transparent)]`: your type has the same layout as its field.
pub(crate) fn repr_transparent() -> TokenStream {
    return quote! { #[repr(transparent)] };
}

/// The impls of `Serialize` and `Deserialize` around these bodies. Without a
/// body, there is no impl.
pub(crate) fn serde_impls(
    ty: &impl ToTokens,
    serialize: Option<&TokenStream>,
    deserialize: Option<&TokenStream>,
) -> TokenStream {
    let serializer = generated("__S");
    let deserializer = generated("__D");
    let de = lifetime("__de");
    let deserialize = deserialize.map(|body| {
        return quote! {
            impl<#de> ::serde::Deserialize<#de> for #ty {
                #[inline(always)]
                fn deserialize<#deserializer>(
                    deserializer: #deserializer,
                ) -> ::core::result::Result<Self, #deserializer::Error>
                where
                    #deserializer: ::serde::Deserializer<#de>,
                {
                    #body
                }
            }
        };
    });
    let serialize = serialize.map(|body| {
        return quote! {
            impl ::serde::Serialize for #ty {
                #[inline(always)]
                fn serialize<#serializer>(
                    &self,
                    serializer: #serializer,
                ) -> ::core::result::Result<#serializer::Ok, #serializer::Error>
                where
                    #serializer: ::serde::Serializer,
                {
                    #body
                }
            }
        };
    });
    return quote! {
        #serialize

        #deserialize
    };
}

/// What a function returns. That decides whether it gets `#[must_use]`.
#[derive(Clone, Copy)]
pub(crate) enum Output {
    /// Nothing, or it is the method of a trait. No `#[must_use]`.
    Unmarked,
    /// A value.
    Value,
    /// A type such as `Result`, which has a `#[must_use]` already.
    MustUseType,
}

/// The attributes of a generated function.
pub(crate) struct FnAttrs {
    /// `#[must_use]`, if it returns a value.
    pub(crate) must_use: Option<TokenStream>,
    /// `#[track_caller]`, if it can panic. The panic then shows the line in
    /// your code. Every function in between needs it too.
    pub(crate) track_caller: Option<TokenStream>,
}

impl FnAttrs {
    /// The attributes for a function that can panic and returns this.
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

/// A lint that is turned off for generated code.
#[derive(Clone, Copy)]
pub(crate) enum ScopeLint {
    DeadCode,
    UnusedQualifications,
    PrivateBounds,
    UnnecessaryCast,
    /// `RangeInclusive::contains` is not `const`, so the code compares by hand.
    ManualRangeContains,
    /// `?` doesn't work in a `const fn`.
    QuestionMark,
    /// Your type can have the same name as a generated function, such as
    /// `make`.
    SelfNamedConstructors,
    /// With the feature `nightly`, the code uses functions that older versions
    /// don't have.
    IncompatibleMsrv,
    /// A proof that fails is a `panic!` inside of a constant.
    DivergingSubExpression,
    /// Your generic parameters are copied as you wrote them.
    MultipleBoundLocations,
    /// A float without NaN derives `PartialOrd`, but `Ord` is written by hand.
    /// Both have the same order.
    DeriveOrdXorPartialOrd,
}

impl ScopeLint {
    /// The name of the lint as code.
    fn path(self) -> TokenStream {
        return match self {
            Self::DeadCode => quote! { dead_code },
            Self::UnusedQualifications => quote! { unused_qualifications },
            Self::PrivateBounds => quote! { private_bounds },
            Self::UnnecessaryCast => quote! { clippy::unnecessary_cast },
            Self::ManualRangeContains => {
                quote! { clippy::manual_range_contains }
            }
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

/// The lints for integers, floats and bitflags.
pub(crate) const NUMERIC_LINTS: &[ScopeLint] = &[
    ScopeLint::DeadCode,
    ScopeLint::UnusedQualifications,
    ScopeLint::PrivateBounds,
    ScopeLint::UnnecessaryCast,
    ScopeLint::ManualRangeContains,
    ScopeLint::QuestionMark,
    ScopeLint::SelfNamedConstructors,
    ScopeLint::IncompatibleMsrv,
    ScopeLint::DivergingSubExpression,
    ScopeLint::MultipleBoundLocations,
    ScopeLint::DeriveOrdXorPartialOrd,
];

/// The lints for text.
pub(crate) const TEXT_LINTS: &[ScopeLint] = &[
    ScopeLint::DeadCode,
    ScopeLint::UnusedQualifications,
    ScopeLint::SelfNamedConstructors,
    ScopeLint::DivergingSubExpression,
    ScopeLint::MultipleBoundLocations,
];

/// An `#[allow(…)]` for each of them.
pub(crate) fn lint_allows(lints: &[ScopeLint]) -> TokenStream {
    let lints = lints.iter().map(|it| it.path());
    return quote! { #(#[allow(#lints)])* };
}

/// Puts code into a `const _: () = { … };`, so that its names don't clash with
/// yours.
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

/// `unsafe { … }` that belongs to the name of your type. So
/// `#![forbid(unsafe_code)]` works for generated code too (ADR 0011).
pub(crate) fn unsafe_block(
    span: Span,
    body: TokenStream,
) -> TokenStream {
    return quote_spanned! { span=> unsafe { #body } };
}

/// A `panic!` with this message. `{` and `}` are doubled, because the message
/// is a format string.
pub(crate) fn panic_with(message: &str) -> TokenStream {
    let escaped = message.replace('{', "{{").replace('}', "}}");
    return quote_spanned! { Span::mixed_site()=>
        ::core::panic!(#escaped)
    };
}

/// The function that `lit!` calls. It makes the type from `raw` with
/// `try_make`, and panics with this message if the value is not valid.
///
/// It exists under `checked` too: it is hidden, and `lit!` only calls it while
/// your code is compiled (ADR 0034).
pub(crate) fn lit_constructor(
    name: &Ident,
    raw: &TokenStream,
    message: &str,
) -> TokenStream {
    let FnAttrs {
        must_use,
        track_caller,
    } = FnAttrs::of(true, Output::Value);
    let made = unwrap_or_panic(quote! { Self::try_make(value) }, message);
    return quote! {
        #[doc(hidden)]
        #must_use
        #[inline(always)]
        #track_caller
        pub const fn #name(value: #raw) -> Self {
            return #made;
        }
    };
}

/// The value in `Ok`. For `Err`, it panics with this message.
pub(crate) fn unwrap_or_panic(
    expr: TokenStream,
    message: &str,
) -> TokenStream {
    let panic = panic_with(message);
    return quote! {
        match #expr {
            ::core::result::Result::Ok(value) => value,
            ::core::result::Result::Err(_) => {
                #panic
            }
        }
    };
}

/// The value in `Some`. For `None`, it panics with this message.
pub(crate) fn fail_on_none(
    expr: TokenStream,
    message: &str,
) -> TokenStream {
    let panic = panic_with(message);
    return quote! {
        match #expr {
            ::core::option::Option::Some(value) => value,
            ::core::option::Option::None => {
                #panic
            }
        }
    };
}

/// What went wrong. A message looks like `Port: value not in 1..=1023`. The
/// part after the name is different for each of these (ADR 0007).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Failure {
    /// The value is invalid.
    Value,
    /// The result of an operation is invalid.
    Result,
    /// The result of `map` is invalid.
    Map,
    /// The default value is invalid.
    Default,
    /// The result is too large (overlay `sequential`).
    Overflow,
    /// A division by zero (overlay `sequential`).
    DivisionByZero,
    /// A `NonZero` can't store 0.
    Zero,
    /// The storage can't hold the value, for example with `enum_storage`.
    Unstorable,
    /// The result of `+` for text is invalid.
    TextAdd,
    /// The value of a text friend is invalid.
    TextFriend,
    /// There is no result, but it is not known why.
    Arithmetic,
    /// The text can't be read, or the value in it is invalid.
    Parse,
    /// The text is not a valid bitflag.
    Syntax,
    /// The bitflag has no variant with this name.
    FlagName,
    /// The bitflag has no variant with this value.
    FlagValue,
    /// The text is too short or too long (`len`).
    TextLength,
    /// The text has a character that is not allowed.
    TextCharacter,
    /// The text is not a valid `T` (`parsed = T`).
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

assert_in_order!(Failure::TABLE, 0);

impl Failure {
    /// Whether the message says which values are valid. That makes no sense for
    /// some of them, such as a division by zero.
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

/// Reads the setting `error_msg`. Quotes and backticks are not allowed in
/// messages.
pub(crate) fn parse_message(input: ParseStream) -> syn::Result<String> {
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

/// All messages of a type. They are fixed texts, which are ready when your code
/// is compiled. Details, such as the invalid value, are added at the end.
#[derive(Clone)]
pub(crate) struct Messages {
    /// The name of the type.
    ty: String,
    /// Which values are valid: `not in 1..=9`, or `rejected by is_even`.
    verdict: Option<String>,
    /// What a text must look like: `a u32`.
    syntax: String,
    /// `error_msg = "…"` replaces the whole message for an invalid value.
    message: Option<String>,
}

impl Messages {
    /// Prepares all messages.
    pub(crate) fn new(
        ty: &Ident,
        verdict: Option<String>,
        syntax: String,
        message: Option<String>,
    ) -> Self {
        return Self {
            ty: ty.unraw().to_string(),
            verdict,
            syntax,
            message,
        };
    }

    /// The name of a primitive with its article: `a u32`, `an i8`.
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

    /// Which values are valid. `rejected` if there is no rule.
    fn verdict(&self) -> &str {
        return self.verdict.as_deref().unwrap_or("rejected");
    }

    /// The message for this failure: `Port: value not in 1..=1023`. It is used
    /// everywhere: for panics, errors, Serde and `lit!`.
    pub(crate) fn panic(
        &self,
        failure: Failure,
    ) -> String {
        let ty = &self.ty;
        let subject = failure.name();
        let verdict = self.verdict();
        return match failure {
            Failure::Value => self.rejection(failure, verdict),
            Failure::Parse => {
                let syntax = &self.syntax;
                match &self.verdict {
                    Some(verdict) => {
                        let value = Failure::Value.name();
                        format!("{ty}: {subject} {syntax} or {value} {verdict}")
                    }
                    None => format!("{ty}: {subject} {syntax}"),
                }
            }
            Failure::Syntax => format!("{ty}: {subject} {}", self.syntax),
            _ if !failure.has_verdict() => format!("{ty}: {subject}"),
            _ => format!("{ty}: {subject} {verdict}"),
        };
    }

    /// The same with `: ` at the end, for adding details.
    pub(crate) fn head(
        &self,
        failure: Failure,
    ) -> String {
        return format!("{}: ", self.panic(failure));
    }

    /// The same with another text for which values are valid. A text type uses
    /// it, because it can say what exactly is wrong: `Name: length not in
    /// 3..=30`.
    pub(crate) fn rejection(
        &self,
        failure: Failure,
        verdict: &str,
    ) -> String {
        return match &self.message {
            Some(message) => message.clone(),
            None => format!("{}: {} {verdict}", self.ty, failure.name()),
        };
    }
}

/// Stops the build if you want an error type but every value is valid. `error`
/// is where you asked for it.
pub(crate) fn reject_needless_error(
    error: Option<Span>,
    rejects: bool,
    remedy: &str,
) -> syn::Result<()> {
    return match error {
        Some(span) if !rejects => {
            span.fail(format!("`error` needs something to reject: {remedy}"))
        }
        _ => Ok(()),
    };
}

/// The derives of an error type. `eq` is `false` for floats, because they have
/// no `Eq`.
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

/// An error type that has no data and always the same message.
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
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return formatter.write_str(#message);
            }
        }

        impl ::core::error::Error for #name {}
    };
}

/// The error type of `FromStr`, for text that can't be read.
pub(crate) fn unit_parse_error(
    name: &Ident,
    visibility: &impl ToTokens,
    ty: &Ident,
    messages: &Messages,
    konst: bool,
) -> TokenStream {
    let ty = ty.unraw();
    let doc = format!(" Why text did not parse as a [`{ty}`].");
    let message = messages.panic(Failure::Parse);
    return unit_error(name, visibility, &doc, &message, konst);
}

/// One variant of an error type.
#[derive(Clone)]
pub(crate) struct ErrorArm {
    /// The variant and its documentation.
    pub(crate) declaration: TokenStream,
    /// The pattern for `message()`: `Self::Invalid(_)`.
    pub(crate) pattern: TokenStream,
    /// What `message()` returns.
    pub(crate) message: String,
    /// The pattern for `Display`: `Self::Invalid(value)`.
    pub(crate) display: TokenStream,
    /// The code that adds details to the message. `None` if there are none.
    pub(crate) context: Option<TokenStream>,
    /// A more exact message for `Display`, if there is one.
    pub(crate) head: Option<TokenStream>,
}

/// An error type with several variants. It has a method `message()`, and can be
/// printed with `{}`. Then it also shows details, such as the invalid value.
pub(crate) struct ErrorEnum<'a> {
    /// Its name.
    pub(crate) name: &'a Ident,
    /// Its visibility.
    pub(crate) visibility: &'a Visibility,
    /// Its documentation.
    pub(crate) doc: &'a str,
    /// Its derives.
    pub(crate) derive: Option<TokenStream>,
    /// Whether `message()` is `const`.
    pub(crate) konst: bool,
    /// A `Debug` written by hand, if it can't be derived.
    pub(crate) debug: Option<TokenStream>,
    /// Whether the code matches on `*self` instead of `self`.
    pub(crate) deref: bool,
    /// Its variants.
    pub(crate) arms: Vec<ErrorArm>,
}

impl ErrorEnum<'_> {
    /// Writes the type and its impls.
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
                return quote! { #display => formatter.write_str(#message), };
            };
            let head = format!("{message}: ");
            let head = it.head.clone().unwrap_or_else(|| quote! { #head });
            return quote! {
                #display => {
                    formatter.write_str(#head)?;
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
                    formatter: &mut ::core::fmt::Formatter<'_>,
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

/// When a value is checked.
#[derive(Clone)]
pub(crate) enum Check {
    /// Always.
    Validate,
    /// Only in debug builds, because the value should be valid. This one
    /// condition is still always checked, for example that a float is not NaN.
    Guarded(TokenStream),
    /// Only in debug builds, because there is a proof that the value is valid.
    /// This is the message if it isn't.
    DebugOnly(&'static str),
}

/// The message if a value is invalid after `clamp`.
pub(crate) const CLAMP_VIOLATED: &str = "typekin clamp violated";

/// What a function returns if the value is invalid. That also says how it
/// returns a valid one.
pub(crate) enum OnInvalid {
    /// `Err` with this error, or `Ok`.
    Err(TokenStream),
    /// `None`, or `Some`.
    None,
    /// It panics with this message, or returns the value.
    Panic(String),
    /// This other value, or the value itself.
    Else(TokenStream),
}

/// The condition for a valid value: the domain, and then your functions.
pub(crate) struct Validation {
    /// The condition for the domain.
    domain: Option<TokenStream>,
    /// The calls of your functions.
    callbacks: Vec<TokenStream>,
}

impl Validation {
    /// The condition for this value.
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

    /// A condition that only consists of these calls.
    pub(crate) fn calls(calls: Vec<TokenStream>) -> Self {
        return Self {
            domain: None,
            callbacks: calls,
        };
    }

    /// The end of a function that makes a value: it checks the value and
    /// returns it. If there is nothing to check, there is no code for an
    /// invalid value.
    pub(crate) fn construct(
        &self,
        check: Check,
        on_invalid: OnInvalid,
        constructed: TokenStream,
    ) -> TokenStream {
        let (valid, invalid, fail) = on_invalid.branches(constructed);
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

    /// Whether there is anything to check.
    pub(crate) fn checks(&self) -> bool {
        return self.domain.is_some() || !self.callbacks.is_empty();
    }

    /// The same if the storage can also refuse the value, such as a `NonZero`.
    /// `stored` is the code that tries to store it. Both cases return the same
    /// error, so the compiler can turn them into one check.
    pub(crate) fn construct_stored(
        &self,
        on_invalid: OnInvalid,
        stored: TokenStream,
        constructed: TokenStream,
    ) -> TokenStream {
        assert!(self.checks(), "a refused write needs an invalid branch");
        let (valid, _, fail) = on_invalid.branches(constructed);
        return quote! {
            if #self {
                if let ::core::option::Option::Some(value) = #stored {
                    return #valid;
                }
            }
            #fail
        };
    }
}

impl OnInvalid {
    /// The code for a valid value and for an invalid one. The third one is the
    /// second as a statement that leaves the function.
    fn branches(
        self,
        constructed: TokenStream,
    ) -> (TokenStream, TokenStream, TokenStream) {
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
        let fail = match diverges {
            true => invalid.clone(),
            false => quote! { return #invalid; },
        };
        return (valid, invalid, fail);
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

/// How long a condition can be before it gets its own function. Short ones are
/// faster if they are copied (ADR 0001). Long ones, such as a list of many
/// values, would make your program larger.
const INLINE_VALIDATION_TOKENS: usize = 128;

/// Whether the condition is short enough to be copied.
pub(crate) fn inlines_validation(condition: &TokenStream) -> bool {
    return token_count(condition.clone()) <= INLINE_VALIDATION_TOKENS;
}

/// How long the code is.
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

/// A domain, once it is known whether it is for integers or floats.
#[derive(Clone)]
#[allow(clippy::large_enum_variant)]
enum Resolved {
    Int(ResolvedDomain),
    Float(ResolvedFloatDomain),
}

impl Resolved {
    /// The condition for a value in the domain.
    fn emit(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        return match self {
            Self::Int(it) => it.emit(value),
            Self::Float(it) => it.emit(value),
        };
    }

    /// Whether `-x` is always in the domain.
    fn neg_closed(&self) -> bool {
        return match self {
            Self::Int(it) => it.neg_closed(),
            Self::Float(it) => it.neg_closed(),
        };
    }

    /// Whether `x.abs()` is always in the domain.
    fn abs_closed(&self) -> bool {
        return match self {
            Self::Int(it) => it.abs_closed(),
            Self::Float(it) => it.abs_closed(),
        };
    }

    /// Whether `x.signum()` is always in the domain.
    fn signum_closed(&self) -> bool {
        return match self {
            Self::Int(it) => it.signum_closed(),
            Self::Float(it) => it.signum_closed(),
        };
    }
}

/// Which values are valid: the domain, and your functions in it.
#[derive(Default, Clone)]
pub(crate) struct ValidationCfg {
    /// Your functions.
    pub(crate) callbacks: Vec<Function>,
    /// Your type, for functions such as `Self::check(_)`.
    owner: Option<TokenStream>,
    /// The domain without your functions.
    pub(crate) domain: Option<Domain>,
    /// The same, once the primitive is known.
    resolved: Option<Resolved>,
    /// Whether 0 is invalid. Only for packed types with the overlay `non_zero`.
    non_zero: bool,
    /// `normalized_float`: `-0.0` is stored as `0.0`, so your functions get
    /// `0.0` too.
    pub(crate) positive_zero: bool,
    /// The primitive, once it is known.
    subject: Option<Num>,
}

/// The code that calls one of your functions. `Self::check` becomes
/// `<Port>::check`, because the code can be in an impl of another type.
pub(crate) fn call_callback(
    callback: &Function,
    owner: Option<&TokenStream>,
    value: &TokenStream,
) -> TokenStream {
    let path = crate::machinery::hide::anchor_path(&callback.path);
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
    /// Sets your type.
    pub(crate) fn bind_owner(
        &mut self,
        owner: TokenStream,
    ) {
        self.owner = Some(owner);
    }

    /// The code that calls one of your functions. It gets the value as it will
    /// be stored. Otherwise it could accept a `-0.0` and reject the `0.0` that
    /// is stored instead (ADR 0004).
    fn call(
        &self,
        callback: &Function,
        value: &TokenStream,
    ) -> TokenStream {
        let owner = self.owner.as_ref();
        if self.positive_zero {
            return call_callback(callback, owner, &quote! { #value + 0.0 });
        }
        return call_callback(callback, owner, value);
    }

    /// All conditions one by one, each with its text for the error message.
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

    /// The whole condition. The domain comes first, so your functions only get
    /// values that are in it (ADR 0002).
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

    /// The same as a call of a function that has the whole condition.
    pub(crate) fn emit_call(
        &self,
        function: &TokenStream,
        value: &TokenStream,
    ) -> Validation {
        let call = self.has_validation().then(|| quote! { #function(#value) });
        return Validation::calls(call.into_iter().collect());
    }

    /// Checks the domain for this primitive. This is only done once.
    pub(crate) fn resolve(
        &mut self,
        subject: Num,
        math: MathProvider,
    ) -> syn::Result<()> {
        self.subject = Some(subject);
        self.resolved = match (subject, &self.domain, self.non_zero) {
            (Num::Int(subject), Some(domain), _) => {
                Some(Resolved::Int(domain.resolve(subject)?))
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

    /// The primitive, once it is known.
    pub(crate) fn resolved_for(&self) -> Option<Num> {
        return self.subject;
    }

    /// The domain, if it is for integers.
    pub(crate) fn resolved(&self) -> Option<&ResolvedDomain> {
        return match self.resolved.as_ref() {
            Some(Resolved::Int(it)) => Some(it),
            _ => None,
        };
    }

    /// The domain, if it is for floats.
    pub(crate) fn float_domain(&self) -> Option<&ResolvedFloatDomain> {
        return match self.resolved.as_ref() {
            Some(Resolved::Float(it)) => Some(it),
            _ => None,
        };
    }

    /// Whether NaN can be valid. Your functions are not asked.
    pub(crate) fn admits_nan(&self) -> bool {
        return self.domain.as_ref().is_none_or(Domain::admits_nan_untyped);
    }

    /// Whether `-x` is always valid. If you have a function in the domain,
    /// nobody knows, so it is `false`. The same goes for the next ones.
    pub(crate) fn neg_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self.resolved.as_ref().is_some_and(Resolved::neg_closed);
    }

    /// Whether `x.abs()` is always valid.
    pub(crate) fn abs_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self.resolved.as_ref().is_some_and(Resolved::abs_closed);
    }

    /// Whether `x.signum()` is always valid.
    pub(crate) fn signum_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self.resolved.as_ref().is_some_and(Resolved::signum_closed);
    }

    /// Whether `min`, `max` and `clamp` of floats always return a valid value.
    /// They return one of their operands, but NaN can change its sign. So if
    /// NaN is valid, there must be no function of yours.
    pub(crate) fn select_closed(&self) -> bool {
        return self.float_domain().is_some_and(|it| {
            return it.select_closed()
                && (self.callbacks.is_empty() || !it.admits_nan());
        });
    }

    /// Whether `x + 1` is always valid, if it isn't too large for the
    /// primitive.
    pub(crate) fn successor_closed(&self) -> bool {
        return self.callbacks.is_empty()
            && self
                .resolved()
                .is_some_and(ResolvedDomain::successor_closed);
    }

    /// The domain as you wrote it, without your functions.
    pub(crate) fn domain_text(&self) -> String {
        return match (&self.domain, self.non_zero) {
            (Some(domain), _) => domain.text().to_string(),
            (None, true) => "!{0}".to_string(),
            (None, false) => String::new(),
        };
    }

    /// The domain with your functions: `1..=9 & self::is_even(_)`. `_` if every
    /// value is valid.
    pub(crate) fn domain_dsl(&self) -> String {
        let set = match &self.domain {
            Some(set) if !self.callbacks.is_empty() => set.operand(),
            _ => self.domain_text(),
        };
        let set = (!set.is_empty()).then_some(set);
        let callbacks =
            self.callbacks.iter().map(|it| format!("{}(_)", it.written));
        let parts = set.into_iter().chain(callbacks).vec();
        if parts.is_empty() {
            return EVERY.to_string();
        }
        return parts.join(" & ");
    }

    /// The text for error messages: `not in 1..=9 or rejected by is_even`.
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

    /// The domain for the documentation. If there is a shorter way to write it,
    /// that one is used.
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

    /// The domain and your functions for the documentation.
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

    /// Whether a value can be invalid.
    pub(crate) fn has_validation(&self) -> bool {
        return !self.callbacks.is_empty()
            || self.domain.is_some()
            || self.non_zero;
    }

    /// An error that points to your function, or else to the domain.
    pub(crate) fn fail_at<T>(
        &self,
        message: String,
    ) -> syn::Result<T> {
        if let Some(callback) = self.callbacks.first() {
            return callback.path.fail(message);
        }
        return match &self.domain {
            Some(domain) => domain.span.fail(message),
            None => Span::call_site().fail(message),
        };
    }

    /// Whether 0 is never valid.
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

    /// Whether 0 is always valid. Your functions are not asked.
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

    /// Sets whether 0 is invalid.
    pub(crate) fn require_non_zero(
        &mut self,
        required: bool,
    ) {
        self.non_zero = required;
    }

    /// Reads `domain`. `false` for any other setting.
    pub(crate) fn parse_attr(
        &mut self,
        attr: Key,
        input: ParseStream,
    ) -> syn::Result<bool> {
        if attr != Key::Domain {
            return Ok(false);
        }
        let domain = input.parse::<Condition>()?;
        self.domain = domain.set;
        self.callbacks = domain.functions;
        return Ok(true);
    }
}

/// The text for a value that your functions refused: `rejected by is_even`.
pub(crate) fn rejected_by<'a>(
    callbacks: impl IntoIterator<Item = &'a Function>
) -> String {
    return format!("rejected by {}", callback_names(callbacks));
}

/// The names of your functions, without the path.
pub(crate) fn callback_names<'a>(
    callbacks: impl IntoIterator<Item = &'a Function>
) -> String {
    return callbacks
        .into_iter()
        .map(|it| it.name().to_string())
        .vec()
        .join(", ");
}

/// Stops the build if the type has generic parameters or a `where`.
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

/// The only field of a struct. If there are more or none, `shape` is the error
/// message.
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

/// The type without parentheses. If your own macro writes the type, there can
/// also be invisible ones.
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

/// The name and visibility of the type for `#[typekin::friend]`.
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

/// A trait that you may derive.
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
    /// The trait, its module and its name, in the order of the enum.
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

    /// The trait with this path: `Clone`, or `core::clone::Clone`.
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

    /// Its name.
    fn name(self) -> &'static str {
        return Self::ROWS[self as usize].2;
    }
}

assert_in_order!(StdTrait::ROWS, 0);

/// Removes a trait from your `#[derive(…)]`, because typekin writes it. Returns
/// it as you wrote it.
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

/// Attributes for lints. Your type can have all of them.
pub(crate) const LINT_ATTRIBUTES: [&str; 5] = [
    "allow",
    "deny",
    "expect",
    "forbid",
    "warn",
];

/// Stops the build if your type has an attribute that typekin doesn't know. It
/// could change the type, or make values without a check. `owned` are the
/// traits that you can derive if you turn off the flag next to them. `nested`
/// are the attributes that fields and variants can have.
pub(crate) fn check_attributes<F: Flag>(
    item: &impl Hideable,
    nested: &[&str],
    owned: &[(StdTrait, F)],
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
            let own = StdTrait::of(written)
                .and_then(|std| owned.iter().find(|(it, _)| *it == std));
            let Some((std, flag)) = own
            else {
                return written.fail(format!(
                    "typekin types do not support `#[derive({})]`",
                    spelled(written),
                ));
            };
            if flags.has(*flag) {
                return written.fail(format!(
                    "typekin generates `{}`; `without = {}` lets the item \
                    derive it",
                    std.name(),
                    flag.name(),
                ));
            }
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

/// The error for an unknown attribute.
fn unsupported(attribute: &Attribute) -> syn::Result<()> {
    return attribute.fail(format!(
        "typekin types do not support `#[{}]`",
        spelled(attribute.path()),
    ));
}

/// Reads `[a, b]`.
fn list<T: Parse>(stream: ParseStream) -> syn::Result<impl Iterator<Item = T>> {
    let content;
    let _ = bracketed!(content in stream);

    let items =
        Punctuated::<T, Token![,]>::parse_terminated(&content)?.into_iter();

    return Ok(items);
}

/// Reads `{a, b}`.
pub(crate) fn set<T: Parse>(
    stream: ParseStream
) -> syn::Result<impl Iterator<Item = T>> {
    let content;
    let _ = braced!(content in stream);

    let items =
        Punctuated::<T, Token![,]>::parse_terminated(&content)?.into_iter();

    return Ok(items);
}

/// Reads `a` or `[a, b]`.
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

/// Reads `(a, b)`.
pub(crate) fn tuple<T: Parse>(
    stream: ParseStream
) -> syn::Result<impl Iterator<Item = T>> {
    let content;
    let _ = parenthesized!(content in stream);
    let many =
        Punctuated::<T, Token![,]>::parse_terminated(&content)?.into_iter();
    return Ok(many);
}

/// All settings that an attribute can have.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum Key {
    Allow,
    Case,
    Chars,
    Domain,
    ErrorMsg,
    Forbid,
    Friend,
    Integral,
    Len,
    Mapped,
    Math,
    Method,
    Parsed,
    Produce,
    Overlay,
    Relation,
    Repr,
    Round,
    Scope,
    Seal,
    Serde,
    Std,
    Tree,
    Value,
    ValueName,
    Without,
}

impl Named for Key {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Allow, "allow"),
        (Self::Case, "case"),
        (Self::Chars, "chars"),
        (Self::Domain, "domain"),
        (Self::ErrorMsg, "error_msg"),
        (Self::Forbid, "forbid"),
        (Self::Friend, "friend"),
        (Self::Integral, "integral"),
        (Self::Len, "len"),
        (Self::Mapped, "mapped"),
        (Self::Math, "math"),
        (Self::Method, "method"),
        (Self::Parsed, "parsed"),
        (Self::Produce, "produce"),
        (Self::Overlay, "overlay"),
        (Self::Relation, "relation"),
        (Self::Repr, "repr"),
        (Self::Round, "round"),
        (Self::Scope, "scope"),
        (Self::Seal, "seal"),
        (Self::Serde, "serde"),
        (Self::Std, "std"),
        (Self::Tree, "tree"),
        (Self::Value, "value"),
        (Self::ValueName, "value_name"),
        (Self::Without, "without"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(Key::TABLE, 0);

/// Where settings are read. Some are not allowed everywhere.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Site {
    /// In an ordinary attribute.
    Root,
    /// In a macro that already has an overlay, such as `point`. Besides that
    /// one, it takes only `unsafe` and features.
    FixedOverlay,
    /// In `integral = […]` of a bitflag.
    Nested,
    /// In `packed`.
    Packed,
}

/// Settings that are not allowed somewhere, and why.
const REJECTIONS: &[(Site, Key, &str)] = &[
    (
        Site::Nested,
        Key::Tree,
        "bitflag integral configuration does not support tree",
    ),
    (
        Site::Nested,
        Key::ErrorMsg,
        "`error_msg` belongs on the bitflag root, not in integral = [..]",
    ),
];

impl Site {
    /// Why this key is not allowed here.
    fn rejection(
        self,
        key: Key,
    ) -> Option<&'static str> {
        return REJECTIONS
            .iter()
            .find(|(site, rejected, _)| *site == self && *rejected == key)
            .map(|(_, _, message)| *message);
    }

    /// The error for a setting that is unknown here. `None` for the usual one.
    fn unsupported(
        self,
        key: Key,
    ) -> Option<String> {
        return match self {
            Self::Packed => {
                Some(format!("`packed` does not support `{}`", key.name()))
            }
            Self::Root | Self::FixedOverlay | Self::Nested => None,
        };
    }
}

/// Reads the settings of an attribute. `on_attr` gets each one and reads its
/// value. If it returns `Ok(false)`, the setting is unknown. Then it must not
/// have read anything.
pub(crate) fn parse_inner(
    stream: ParseStream,
    site: Site,
    mut on_attr: impl FnMut(Key, ParseStream) -> syn::Result<bool>,
) -> syn::Result<()> {
    let mut seen = BTreeSet::new();

    while !stream.is_empty() {
        let here = stream.span();
        let key = Key::of(&stream.call(Ident::parse_any)?.to_string());
        if key.is_some_and(|key| !seen.insert(key)) {
            return here.fail("duplicated arg");
        }

        stream.parse::<Token![=]>()?;

        if let Some(message) = key.and_then(|key| site.rejection(key)) {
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
