//! `bytes`: a fixed-width byte identifier, a `[u8; N]` newtype written as
//! `2N` hex digits (ADR 0048).

use std::collections::BTreeSet;
use std::fmt::{
    Debug,
    Formatter,
};

use proc_macro2::{
    Ident,
    Literal,
    TokenStream,
};
use quote::{
    ToTokens as _,
    quote,
};
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::{
    Expr,
    Fields,
    ItemStruct,
    Lit,
    LitInt,
    Path,
    Type,
};

use crate::zz_flags::{
    Flag,
    FlagGrammar,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zz_hide::{
    Envelope,
    HideCfg,
    HideIn,
};
use crate::zz_lib::{
    Failure,
    FnAttrs,
    Key,
    Konst,
    Named,
    Output,
    TEXT_LINTS,
    derive_attr,
    lint_scope,
    reject_generics,
    repr_transparent,
};
use crate::zz_names::{
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zz_rt::{
    BaseParts,
    Rt,
};
use crate::zz_runner::{
    MkErr,
    ToCollection as _,
};
use crate::{
    marker_tree,
    zz_hex_bytes,
    zz_lib as zz,
};

/// The whole bytes expansion: the struct first, then its generated code.
pub(crate) fn ekran(
    attr: Cfg,
    item: ItemStruct,
) -> syn::Result<TokenStream> {
    return BytesMaker::new(item, attr)?.ekran();
}

/// A bytes `with`/`without` flag.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BytesFlag {
    Debug,
    Display,
    FromStr,
    Hash,
    Ord,
    Repr,
    Rt,
    Serde,
}

impl Flag for BytesFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::off(Self::Display, "display"),
        FlagRow::off(Self::FromStr, "from_str"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::Ord, "ord"),
        FlagRow::on(Self::Repr, "repr"),
        FlagRow::off(Self::Rt, "rt"),
        FlagRow::off(Self::Serde, "serde"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = <BytesFlag as Flag>::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].flag as usize == index);
        index += 1;
    }
};

/// The `with`/`without` grammar of a bytes configuration: its own flags
/// only, no `konst_*` flags and no removals.
const GRAMMAR: FlagGrammar = FlagGrammar {
    konsts: None,
    removals: &[],
};

/// `fmt = ...`: how the bytes are written as text.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum BytesFmt {
    /// Lower-case hex digits, two per byte.
    #[default]
    HexLower,
    /// Upper-case hex digits, two per byte.
    HexUpper,
}

impl Named for BytesFmt {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::HexLower, "hex_lower"),
        (Self::HexUpper, "hex_upper"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = BytesFmt::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl BytesFmt {
    /// The sixteen digits, as a byte string literal.
    fn digits(self) -> Literal {
        return zz_hex_bytes::table(self.upper());
    }

    /// Whether the digits are upper case.
    fn upper(self) -> bool {
        return self == Self::HexUpper;
    }

    /// The format string writing one byte as two digits.
    fn byte_format(self) -> &'static str {
        return match self {
            Self::HexLower => "{:02x}",
            Self::HexUpper => "{:02X}",
        };
    }
}

/// A bytes `valid` callback, a `fn(&[u8; N]) -> bool`.
struct BytesCallback(Path);

impl Parse for BytesCallback {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path = input.parse()?;
        if input.peek(syn::Token![->]) {
            return input.span().fail(
                "only `text` callbacks name a reason (`check -> Reason`); \
                `bytes` `valid` callbacks return `bool`",
            );
        }
        return Ok(Self(path));
    }
}

#[derive(Clone)]
pub(crate) struct Cfg {
    konst: Konst,
    /// `len = N`: redundant with the field's `[u8; N]`, which it must
    /// match.
    len: Option<LitInt>,
    fmt: BytesFmt,
    /// `valid = ...`, in declaration order; empty without validation.
    callbacks: Vec<Path>,
    /// `error = Name`: the error of `try_from_bytes` and `FromStr`.
    error: zz::ErrorChoice,
    /// `noun = "..."` and `message = "..."`.
    wording: zz::Wording,
    /// The explicit `with`/`without` settings.
    settings: FlagSettings<BytesFlag>,
    flags: Flags<BytesFlag>,
    hide_in: HideIn,
    /// `rt_path = PATH`: where `with = rt` finds the runtime traits.
    rt_path: Option<Path>,
}

impl Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter
            .debug_struct("BytesCfg")
            .field("konst", &self.konst)
            .field("len", &self.len.as_ref().map(LitInt::to_string))
            .field("fmt", &self.fmt)
            .field("callbacks", &self.callbacks.len())
            .field("error", &self.error)
            .field("flags", &self.flags)
            .finish();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            konst: Konst::default(),
            len: None,
            fmt: BytesFmt::default(),
            callbacks: Vec::new(),
            error: zz::ErrorChoice::Unit,
            wording: zz::Wording::default(),
            settings: FlagSettings::default(),
            flags: Flags::default(),
            hide_in: HideIn::default(),
            rt_path: None,
        };

        zz::parse_inner(input, zz::Site::Bytes, |key, rest| {
            match key {
                Key::Konst => this.konst = rest.parse()?,
                Key::Len => this.len = Some(rest.parse()?),
                Key::Fmt => this.fmt = zz::parse_choice(rest)?,
                Key::Valid => {
                    this.callbacks = zz::one_or_list::<BytesCallback>(rest)?
                        .map(|it| it.0)
                        .vec();
                }
                Key::Error => this.error = zz::parse_error(rest)?,
                Key::Noun | Key::Message => {
                    return this.wording.parse_attr(key, rest);
                }
                Key::HideIn => this.hide_in = rest.parse()?,
                Key::RtPath => this.rt_path = Some(rest.parse()?),
                Key::With => this.settings.parse(rest, true, &GRAMMAR)?,
                Key::Without => this.settings.parse(rest, false, &GRAMMAR)?,
                _ => return Ok(false),
            }
            return Ok(true);
        })?;
        this.settings.apply(&mut this.flags);
        if let Some(path) = &this.rt_path
            && !this.flags.has(BytesFlag::Rt)
        {
            return path.fail("`rt_path` needs `with = rt`");
        }

        return Ok(this);
    }
}

impl Cfg {
    /// The runtime of `with = rt`, at `rt_path` or `::typekin::rt`.
    fn rt(&self) -> Option<Rt> {
        return self
            .flags
            .has(BytesFlag::Rt)
            .then(|| Rt::new(self.rt_path.as_ref()));
    }
}

/// A name bytes generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BytesName {
    /// `from_bytes`: the constructor without validation.
    FromBytes,
    /// `try_from_bytes`: the constructor beside `valid` callbacks.
    TryFromBytes,
    /// `bytes`: the bytes by reference.
    Bytes,
    /// `to_bytes`: the bytes by value.
    ToBytes,
    /// `error = Name`: the error of `try_from_bytes` and `TryFrom`, or
    /// without callbacks of `FromStr`. Only a chosen name is generated.
    Error,
    /// `{Type}ParseError`: `FromStr::Err` beside `error = Name` and
    /// callbacks.
    ParseError,
}

impl NameKey for BytesName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::FromBytes => "from_bytes".to_string(),
            Self::TryFromBytes => "try_from_bytes".to_string(),
            Self::Bytes => "bytes".to_string(),
            Self::ToBytes => "to_bytes".to_string(),
            Self::Error => format!("{}Error", owner.unraw()),
            Self::ParseError => format!("{}ParseError", owner.unraw()),
        };
    }
}

/// The field's array length `N` of `struct Name([u8; N]);`, a non-zero
/// integer literal.
fn array_len(item: &ItemStruct) -> syn::Result<usize> {
    let shape_error =
        "expected a tuple struct with exactly one `[u8; N]` field";
    let field = match &item.fields {
        Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
            &fields.unnamed[0]
        }
        Fields::Unit => return item.ident.fail(shape_error),
        fields => return fields.fail(shape_error),
    };
    let Type::Array(array) = &field.ty
    else {
        return field.ty.fail(shape_error);
    };
    if !matches!(
        &*array.elem,
        Type::Path(path) if path.qself.is_none() && path.path.is_ident("u8")
    ) {
        return array.elem.fail(shape_error);
    }
    let len = match &array.len {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Int(int) => int.base10_parse::<usize>()?,
            other => return other.fail("the array length is an integer"),
        },
        other => {
            return other.fail(
                "write the array length as an integer literal: typekin \
                needs it at expansion for the length of the hex text",
            );
        }
    };
    if len == 0 {
        return array.len.fail(
            "`[u8; 0]` holds no identifier; give the array at least one \
            byte",
        );
    }
    if len.checked_mul(2).is_none() {
        return array.len.fail("the hex text of this array is too long");
    }
    return Ok(len);
}

/// One variant of a generated error: its declaration, the failure whose
/// message it has, and how `Display` appends its context, bound to
/// `binding`.
struct ErrorVariant {
    tokens: TokenStream,
    variant: TokenStream,
    failure: Failure,
    binding: TokenStream,
    context: TokenStream,
}

struct BytesMaker {
    item: ItemStruct,
    ty: Ident,
    /// `N`, the field's array length.
    len: usize,
    cfg: Cfg,
    names: ResolvedNames<BytesName>,
    messages: zz::Messages,
    /// The `Default` taken from the item's `#[derive]`, which typekin
    /// generates instead.
    default: Option<Path>,
}

impl BytesMaker {
    fn new(
        mut item: ItemStruct,
        cfg: Cfg,
    ) -> syn::Result<Self> {
        reject_generics(
            &item.generics,
            "bytes does not support generic structs",
        )?;
        let len = array_len(&item)?;
        if let Some(declared) = &cfg.len {
            let value = declared.base10_parse::<usize>()?;
            if value != len {
                return declared.fail(format!(
                    "`len = {value}` disagrees with the field, `[u8; {len}]`"
                ));
            }
        }
        let default = zz::take_derive(&mut item.attrs, &zz::DEFAULT_TRAIT)?;
        if let Some(derive) = &default
            && !cfg.callbacks.is_empty()
        {
            return derive.fail(
                "`Default` builds zero bytes without validation, so it \
                cannot be derived beside a `valid` callback; implement \
                `Default` by hand",
            );
        }
        zz::reject_needless_error(
            &cfg.error,
            !cfg.callbacks.is_empty() || cfg.flags.has(BytesFlag::FromStr),
            "a `valid` callback or `with = from_str`",
        )?;
        let mut names = Names::default();
        if let Some(name) = cfg.error.named() {
            names.choose(BytesName::Error, name.clone());
        }
        let names = names.resolve(item.ident.clone(), BTreeSet::new());
        let verdict = (!cfg.callbacks.is_empty()).then(|| {
            return format!(
                "rejected by {}",
                zz::callback_names(&cfg.callbacks)
            );
        });
        let messages = zz::Messages::new(
            &item.ident,
            verdict,
            format!("{} hex digits", 2 * len),
            &cfg.wording,
        );

        return Ok(Self {
            ty: item.ident.clone(),
            item,
            len,
            cfg,
            names,
            messages,
            default,
        });
    }

    fn validates(&self) -> bool {
        return !self.cfg.callbacks.is_empty();
    }

    /// Whether the inherent functions are `const`: every `konst` but
    /// `none`.
    fn konst(&self) -> Option<TokenStream> {
        return Konst::konst(self.cfg.konst != Konst::None);
    }

    /// `N`, unsuffixed.
    fn n(&self) -> Literal {
        return Literal::usize_unsuffixed(self.len);
    }

    /// `2N`, the number of hex digits, unsuffixed.
    fn digits(&self) -> Literal {
        return Literal::usize_unsuffixed(2 * self.len);
    }

    /// `[u8; N]`.
    fn array(&self) -> TokenStream {
        let n = self.n();
        return quote! { [u8; #n] };
    }

    /// The generated error of `error = Name`.
    fn error_name(&self) -> Option<Ident> {
        self.cfg.error.named()?;
        return Some(self.names.get(BytesName::Error));
    }

    /// The generated error of `FromStr` under `error = Name`:
    /// `{Type}ParseError` beside callbacks, else `Name` itself, since
    /// parsing is then the only thing that rejects.
    fn parse_error_name(&self) -> Option<Ident> {
        self.cfg.error.named()?;
        if !self.cfg.flags.has(BytesFlag::FromStr) {
            return None;
        }
        return match self.validates() {
            true => Some(self.names.get(BytesName::ParseError)),
            false => self.error_name(),
        };
    }

    /// The error of `try_from_bytes` and `TryFrom`: the rejected bytes, or
    /// `Name`.
    fn bytes_error(&self) -> TokenStream {
        return match self.error_name() {
            Some(name) => name.to_token_stream(),
            None => self.array(),
        };
    }

    /// `FromStr::Err`: `()`, or `{Type}ParseError`.
    fn parse_error(&self) -> TokenStream {
        return match self.parse_error_name() {
            Some(name) => name.to_token_stream(),
            None => quote! { () },
        };
    }

    /// The statements that validate `bytes`, a `[u8; N]` in scope, and
    /// return `Ok(Ty(bytes))`, else `Err(invalid)`; without callbacks
    /// only the `Ok`.
    fn validated(
        &self,
        invalid: TokenStream,
    ) -> TokenStream {
        let ty = &self.ty;
        return zz::Validation::new(
            None,
            &self.cfg.callbacks,
            &quote! { &bytes },
        )
        .construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(invalid),
            quote! { #ty(bytes) },
        );
    }

    /// `from_bytes` or `try_from_bytes`, `bytes`, and `to_bytes`.
    fn make_core(&self) -> TokenStream {
        let ty = &self.ty;
        let array = self.array();
        let konst = self.konst();
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        let bytes = self.names.get(BytesName::Bytes);
        let to_bytes = self.names.get(BytesName::ToBytes);
        let construct = match self.validates() {
            false => {
                let from_bytes = self.names.get(BytesName::FromBytes);
                quote! {
                    #must_use
                    #[inline(always)]
                    pub #konst fn #from_bytes(bytes: #array) -> Self {
                        return Self(bytes);
                    }
                }
            }
            true => {
                let try_from_bytes = self.names.get(BytesName::TryFromBytes);
                let error = self.bytes_error();
                let invalid = match self.error_name() {
                    Some(name) => quote! { #name::Invalid(bytes) },
                    None => quote! { bytes },
                };
                let body = self.validated(invalid);
                quote! {
                    #[inline(always)]
                    pub #konst fn #try_from_bytes(
                        bytes: #array,
                    ) -> ::core::result::Result<Self, #error> {
                        #body
                    }
                }
            }
        };

        return quote! {
            impl #ty {
                #construct

                #must_use
                #[inline(always)]
                pub #konst fn #bytes(&self) -> &#array {
                    return &self.0;
                }

                #must_use
                #[inline(always)]
                pub #konst fn #to_bytes(self) -> #array {
                    return self.0;
                }
            }
        };
    }

    /// `From<Ty> for [u8; N]`, `AsRef<[u8]>`, and `From<[u8; N]>`, or
    /// beside callbacks `TryFrom<[u8; N]>`.
    fn make_conversions(&self) -> TokenStream {
        let ty = &self.ty;
        let array = self.array();
        let into = match self.validates() {
            false => quote! {
                impl ::core::convert::From<#array> for #ty {
                    #[inline(always)]
                    fn from(bytes: #array) -> Self {
                        return Self(bytes);
                    }
                }
            },
            true => {
                let try_from_bytes = self.names.get(BytesName::TryFromBytes);
                let error = self.bytes_error();
                quote! {
                    impl ::core::convert::TryFrom<#array> for #ty {
                        type Error = #error;

                        #[inline(always)]
                        fn try_from(
                            bytes: #array,
                        ) -> ::core::result::Result<Self, Self::Error> {
                            return Self::#try_from_bytes(bytes);
                        }
                    }
                }
            }
        };

        return quote! {
            #into

            impl ::core::convert::From<#ty> for #array {
                #[inline(always)]
                fn from(value: #ty) -> Self {
                    return value.0;
                }
            }

            impl ::core::convert::AsRef<[u8]> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &[u8] {
                    return &self.0;
                }
            }
        };
    }

    /// Whether the hex writer is emitted: something writes the bytes as
    /// text.
    fn writes_hex(&self) -> bool {
        let flags = self.cfg.flags;
        return flags.has(BytesFlag::Debug)
            || flags.has(BytesFlag::Display)
            || flags.has(BytesFlag::Serde);
    }

    /// Whether the hex reader is emitted: something reads the bytes from
    /// text.
    fn reads_hex(&self) -> bool {
        let flags = self.cfg.flags;
        return flags.has(BytesFlag::FromStr) || flags.has(BytesFlag::Serde);
    }

    /// The private helpers of the generated scope: `encode` and `Hex`, the
    /// fixed-width writer, without allocating; `decode` and `Rejection`,
    /// the reader, either case, without allocating. Under `rt`, none: the
    /// runtime's `HexBytes` and `rt::hex` hold them.
    fn make_helpers(&self) -> TokenStream {
        if self.cfg.rt().is_some() {
            return TokenStream::new();
        }
        let array = self.array();
        let n = self.n();
        let digits = self.digits();
        let writer = self.writes_hex().then(|| {
            let table = self.cfg.fmt.digits();
            let encode = zz_hex_bytes::encode_loop(
                &quote! { DIGITS },
                &quote! { text },
                &quote! { bytes },
            );
            let pad = zz_hex_bytes::pad_body(
                &quote! { let text = encode(self.0); },
                &quote! { &text },
            );
            return quote! {
                // The bytes as `2N` hex digits, two per byte, most
                // significant nibble first.
                #[inline]
                fn encode(bytes: &#array) -> [u8; #digits] {
                    const DIGITS: &[u8; 16] = #table;
                    let mut text = [0u8; #digits];
                    #encode
                    return text;
                }

                // The bytes' hex text as `Display` and `Debug`, padded as
                // the formatter asks.
                struct Hex<'a>(&'a #array);

                impl ::core::fmt::Display for Hex<'_> {
                    #[inline]
                    fn fmt(
                        &self,
                        formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        #pad
                    }
                }

                impl ::core::fmt::Debug for Hex<'_> {
                    #[inline]
                    fn fmt(
                        &self,
                        formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        return ::core::fmt::Display::fmt(self, formatter);
                    }
                }
            };
        });
        let reader = self.reads_hex().then(|| {
            let decode = zz_hex_bytes::decode_body(
                &quote! { #n },
                &quote! { #digits },
                &quote! { Rejection },
            );
            return quote! {
                // Why a text is not the bytes' hex text.
                enum Rejection {
                    // This many characters, all hex digits, not `2N`.
                    Length(usize),
                    // The first character that is not a hex digit.
                    Digit(char),
                }

                // The bytes of `2N` hex digits of either case. The first
                // character that is not a hex digit is reported before
                // the length.
                #[inline]
                fn decode(text: &str) -> ::core::result::Result<#array, Rejection> {
                    #decode
                }
            };
        });

        return quote! {
            #writer
            #reader
        };
    }

    /// `HexBytes<N>` at the runtime's path.
    fn hex_bytes(
        &self,
        rt: &Rt,
    ) -> TokenStream {
        let path = rt.item("HexBytes");
        let n = self.n();
        return quote! { #path<#n> };
    }

    /// The `[u8; 2N]` hex text of `bytes`, a `&[u8; N]`: the private
    /// `encode`, or under `rt` `HexBytes::encode`.
    fn encode_call(
        &self,
        bytes: &TokenStream,
    ) -> TokenStream {
        let Some(rt) = self.cfg.rt()
        else {
            return quote! { encode(#bytes) };
        };
        let (ty, hex_bytes) = (&self.ty, self.hex_bytes(&rt));
        return quote! { <#ty as #hex_bytes>::encode(#bytes) };
    }

    /// The bytes of `text`, a `&str`, or a `Rejection`: the private
    /// `decode`, or under `rt` `HexBytes::decode`.
    fn decode_call(
        &self,
        text: &TokenStream,
    ) -> TokenStream {
        let Some(rt) = self.cfg.rt()
        else {
            return quote! { decode(#text) };
        };
        let (ty, hex_bytes) = (&self.ty, self.hex_bytes(&rt));
        return quote! { <#ty as #hex_bytes>::decode(#text) };
    }

    /// The path of `Rejection`: the private enum, or `rt::hex::Rejection`.
    fn rejection(&self) -> TokenStream {
        let Some(rt) = self.cfg.rt()
        else {
            return quote! { Rejection };
        };
        let hex = rt.item("hex");
        return quote! { #hex::Rejection };
    }

    /// `bytes`, a `&[u8; N]`, as padded hex text in `Display` and `Debug`:
    /// the private `Hex`, or under `rt` `rt::hex::HexText` of its digits.
    fn hex_text(
        &self,
        bytes: &TokenStream,
    ) -> TokenStream {
        let Some(rt) = self.cfg.rt()
        else {
            return quote! { Hex(#bytes) };
        };
        let hex = rt.item("hex");
        let encoded = self.encode_call(bytes);
        return quote! { #hex::HexText(#encoded) };
    }

    /// Under `rt`, the runtime's traits: `Typekin`, `Construct` without
    /// callbacks (`from_bytes`), and `HexBytes<N>`, whose `Text` is the
    /// `[u8; 2N]` digits and `UPPER` the case.
    fn make_rt(&self) -> TokenStream {
        let Some(rt) = self.cfg.rt()
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let array = self.array();
        let digits = self.digits();
        let konst = Konst::konst(self.cfg.konst == Konst::Nightly);
        let (error, try_construct) = match self.validates() {
            true => {
                let invalid = match self.error_name() {
                    Some(name) => quote! { #name::Invalid(bytes) },
                    None => quote! { bytes },
                };
                let validated = self.validated(invalid);
                (
                    self.bytes_error(),
                    quote! {
                        let bytes = it;
                        #validated
                    },
                )
            }
            false => (
                quote! { ::core::convert::Infallible },
                quote! { return ::core::result::Result::Ok(Self(it)); },
            ),
        };
        let parts = BaseParts {
            raw: array.clone(),
            error,
            try_construct: (None, try_construct),
            raw_body: quote! { return self.0; },
        };
        let base = rt.base_items(parts, &self.messages);
        let typekin = rt.item("Typekin");
        let construct = (!self.validates()).then(|| {
            let construct = rt.item("Construct");
            return quote! {
                #konst impl #construct for #ty {
                    #[inline(always)]
                    fn construct(it: #array) -> Self {
                        return Self(it);
                    }
                }
            };
        });
        let hex_bytes = self.hex_bytes(&rt);
        let upper = self.cfg.fmt.upper();
        return quote! {
            #konst impl #typekin for #ty {
                #base
            }

            #construct

            impl #hex_bytes for #ty {
                type Text = [u8; #digits];

                const BLANK: Self::Text = [0u8; #digits];
                const UPPER: bool = #upper;
            }
        };
    }

    /// `Debug`: `DeviceUid(00a1…)`, the hex text in the type's case.
    fn make_debug(&self) -> TokenStream {
        if !self.cfg.flags.has(BytesFlag::Debug) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let name = ty.unraw().to_string();
        let hex = self.hex_text(&quote! { &self.0 });

        return quote! {
            impl ::core::fmt::Debug for #ty {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return formatter
                        .debug_tuple(#name)
                        .field(&#hex)
                        .finish();
                }
            }
        };
    }

    /// `Display`: the `2N` hex digits, zero-padded, padded further as the
    /// formatter asks.
    fn make_display(&self) -> TokenStream {
        if !self.cfg.flags.has(BytesFlag::Display) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let hex = self.hex_text(&quote! { &self.0 });

        return quote! {
            impl ::core::fmt::Display for #ty {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(&#hex, formatter);
                }
            }
        };
    }

    /// `FromStr`: exactly `2N` hex digits of either case, then the
    /// callbacks.
    fn make_from_str(&self) -> TokenStream {
        if !self.cfg.flags.has(BytesFlag::FromStr) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let error = self.parse_error();
        let rejection = self.rejection();
        let decode = self.decode_call(&quote! { text });
        let (rejected, invalid) = match self.parse_error_name() {
            Some(name) => (
                quote! {
                    ::core::result::Result::Err(#rejection::Length(count)) => {
                        return ::core::result::Result::Err(#name::Length(count));
                    }
                    ::core::result::Result::Err(#rejection::Digit(character)) => {
                        return ::core::result::Result::Err(#name::Digit(character));
                    }
                },
                quote! { #name::Invalid(bytes) },
            ),
            None => (
                quote! {
                    ::core::result::Result::Err(_) => {
                        return ::core::result::Result::Err(());
                    }
                },
                quote! { () },
            ),
        };
        let validated = self.validated(invalid);

        return quote! {
            impl ::core::str::FromStr for #ty {
                type Err = #error;

                #[inline]
                fn from_str(text: &str) -> ::core::result::Result<Self, Self::Err> {
                    let bytes = match #decode {
                        ::core::result::Result::Ok(bytes) => bytes,
                        #rejected
                    };
                    #validated
                }
            }
        };
    }

    /// `Serialize` and `Deserialize`: the hex text for human-readable
    /// formats, the array's own form (a tuple of `N` bytes) otherwise.
    /// Every rejection states the message and appends its context (ADR
    /// 0035): the length, the character, or the value read. Under `rt`,
    /// both bodies are the runtime's (`rt::serde`).
    fn make_serde(&self) -> TokenStream {
        if !self.cfg.flags.has(BytesFlag::Serde) {
            return TokenStream::new();
        }
        if let Some(rt) = self.cfg.rt() {
            return self.rt_serde(&rt);
        }
        let ty = &self.ty;
        let array = self.array();
        let n = self.n();
        let readable = format!("{} hex digits", 2 * self.len);
        let compact = format!("{} bytes", self.len);
        let rejection = self.rejection();
        let encode = self.encode_call(&quote! { &self.0 });
        let decode = self.decode_call(&quote! { text });
        let hex = self.hex_text(&quote! { &bytes });
        let length = self.messages.head(Failure::Syntax);
        let digit = self.messages.head(Failure::HexDigit);
        let value = self.messages.head(Failure::Value);
        let custom = quote! { <E as ::serde::de::Error>::custom };
        let text_invalid = quote! {
            #custom(::core::format_args!("{}{}", #value, text))
        };
        let validated_text = self.validated(text_invalid);
        let bytes_invalid = quote! {
            #custom(::core::format_args!("{}{}", #value, #hex))
        };
        let validated_bytes = self.validated(bytes_invalid);

        return quote! {
            impl ::serde::Serialize for #ty {
                #[inline]
                fn serialize<S>(
                    &self,
                    serializer: S,
                ) -> ::core::result::Result<S::Ok, S::Error>
                where
                    S: ::serde::Serializer,
                {
                    if ::serde::Serializer::is_human_readable(&serializer) {
                        let text = #encode;
                        return match ::core::str::from_utf8(&text) {
                            ::core::result::Result::Ok(text) => {
                                ::serde::Serializer::serialize_str(serializer, text)
                            }
                            ::core::result::Result::Err(_) => ::core::result::Result::Err(
                                <S::Error as ::serde::ser::Error>::custom(
                                    "typekin hex encoding violated",
                                ),
                            ),
                        };
                    }
                    let mut tuple = ::serde::Serializer::serialize_tuple(serializer, #n)?;
                    for byte in &self.0 {
                        ::serde::ser::SerializeTuple::serialize_element(&mut tuple, byte)?;
                    }
                    return ::serde::ser::SerializeTuple::end(tuple);
                }
            }

            impl<'de> ::serde::Deserialize<'de> for #ty {
                #[inline]
                fn deserialize<D>(
                    deserializer: D,
                ) -> ::core::result::Result<Self, D::Error>
                where
                    D: ::serde::Deserializer<'de>,
                {
                    if ::serde::Deserializer::is_human_readable(&deserializer) {
                        return ::serde::Deserializer::deserialize_str(
                            deserializer,
                            HexVisitor,
                        );
                    }
                    return ::serde::Deserializer::deserialize_tuple(
                        deserializer,
                        #n,
                        BytesVisitor,
                    );
                }
            }

            // Reads the hex text, either case.
            struct HexVisitor;

            impl<'de> ::serde::de::Visitor<'de> for HexVisitor {
                type Value = #ty;

                fn expecting(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return formatter.write_str(#readable);
                }

                fn visit_str<E>(
                    self,
                    text: &str,
                ) -> ::core::result::Result<#ty, E>
                where
                    E: ::serde::de::Error,
                {
                    let bytes = match #decode {
                        ::core::result::Result::Ok(bytes) => bytes,
                        ::core::result::Result::Err(#rejection::Length(count)) => {
                            return ::core::result::Result::Err(
                                #custom(::core::format_args!("{}{}", #length, count)),
                            );
                        }
                        ::core::result::Result::Err(#rejection::Digit(character)) => {
                            return ::core::result::Result::Err(
                                #custom(::core::format_args!("{}{}", #digit, character)),
                            );
                        }
                    };
                    #validated_text
                }
            }

            // Reads `N` bytes: a tuple, as `[u8; N]` writes itself, or a
            // byte string.
            struct BytesVisitor;

            impl<'de> ::serde::de::Visitor<'de> for BytesVisitor {
                type Value = #ty;

                fn expecting(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return formatter.write_str(#compact);
                }

                fn visit_seq<A>(
                    self,
                    mut sequence: A,
                ) -> ::core::result::Result<#ty, A::Error>
                where
                    A: ::serde::de::SeqAccess<'de>,
                {
                    let mut bytes = [0u8; #n];
                    for (index, byte) in bytes.iter_mut().enumerate() {
                        *byte = match ::serde::de::SeqAccess::next_element::<u8>(&mut sequence)? {
                            ::core::option::Option::Some(byte) => byte,
                            ::core::option::Option::None => {
                                return ::core::result::Result::Err(
                                    <A::Error as ::serde::de::Error>::invalid_length(index, &self),
                                );
                            }
                        };
                    }
                    return admit(bytes);
                }

                fn visit_bytes<E>(
                    self,
                    value: &[u8],
                ) -> ::core::result::Result<#ty, E>
                where
                    E: ::serde::de::Error,
                {
                    return match <#array as ::core::convert::TryFrom<&[u8]>>::try_from(value) {
                        ::core::result::Result::Ok(bytes) => admit(bytes),
                        ::core::result::Result::Err(_) => ::core::result::Result::Err(
                            <E as ::serde::de::Error>::invalid_length(value.len(), &self),
                        ),
                    };
                }
            }

            // Validates bytes read without text; a rejection appends them
            // as hex.
            #[inline]
            fn admit<E>(bytes: #array) -> ::core::result::Result<#ty, E>
            where
                E: ::serde::de::Error,
            {
                #validated_bytes
            }
        };
    }

    /// Under `rt`, the Serde impls forward to `rt::serde`.
    fn rt_serde(
        &self,
        rt: &Rt,
    ) -> TokenStream {
        let ty = &self.ty;
        let n = self.n();
        let serde = rt.item("serde");
        return quote! {
            impl ::serde::Serialize for #ty {
                #[inline]
                fn serialize<S>(
                    &self,
                    serializer: S,
                ) -> ::core::result::Result<S::Ok, S::Error>
                where
                    S: ::serde::Serializer,
                {
                    return #serde::serialize_hex::<#n, Self, S>(self, serializer);
                }
            }

            impl<'de> ::serde::Deserialize<'de> for #ty {
                #[inline]
                fn deserialize<D>(
                    deserializer: D,
                ) -> ::core::result::Result<Self, D::Error>
                where
                    D: ::serde::Deserializer<'de>,
                {
                    return #serde::deserialize_hex::<#n, Self, D>(deserializer);
                }
            }
        };
    }

    /// `Default` for a consumed `#[derive(Default)]`: zero bytes, which
    /// `new` allowed only without callbacks.
    fn make_default(&self) -> TokenStream {
        if self.default.is_none() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let n = self.n();
        let konst = Konst::konst(self.cfg.konst == Konst::Nightly);

        return quote! {
            #konst impl ::core::default::Default for #ty {
                #[inline(always)]
                fn default() -> Self {
                    return Self([0u8; #n]);
                }
            }
        };
    }

    /// The errors of `error = Name`, declared with `visibility` beside the
    /// type, with their names. Beside callbacks: `Name` for the
    /// constructors, only `Invalid`, and with `from_str`
    /// `{Type}ParseError`, which adds the parse failures `Length` and
    /// `Digit`. Without callbacks `Name` is the parse error, `Length` and
    /// `Digit` only (ADR 0048).
    fn ekran_errors(
        &self,
        visibility: &syn::Visibility,
    ) -> Vec<(TokenStream, Ident)> {
        let Some(name) = self.error_name()
        else {
            return Vec::new();
        };
        let ty = self.ty.unraw();
        let invalid = self.validates().then(|| self.invalid_variant());
        let mut errors = Vec::new();
        if let Some(invalid) = &invalid {
            let error = self.error_enum(
                &name,
                visibility,
                &format!(" Why a [`{ty}`] could not be built."),
                std::slice::from_ref(invalid),
            );
            errors.push((error, name));
        }
        if let Some(parse_error) = self.parse_error_name() {
            let digits = 2 * self.len;
            let length = ErrorVariant {
                tokens: {
                    let doc = format!(
                        " The text has this many characters, all hex \
                        digits, not {digits}."
                    );
                    quote! {
                        #[doc = #doc]
                        Length(usize),
                    }
                },
                variant: quote! { Length },
                failure: Failure::Syntax,
                binding: quote! { count },
                context: quote! { ::core::fmt::Display::fmt(count, formatter) },
            };
            let digit = ErrorVariant {
                tokens: quote! {
                    /// This character, the first one, is not a hex digit.
                    Digit(char),
                },
                variant: quote! { Digit },
                failure: Failure::HexDigit,
                binding: quote! { character },
                context: quote! {
                    ::core::fmt::Display::fmt(character, formatter)
                },
            };
            let mut variants = vec![
                length,
                digit,
            ];
            variants.extend(invalid);
            let error = self.error_enum(
                &parse_error,
                visibility,
                &format!(" Why a text is not a [`{ty}`]."),
                &variants,
            );
            errors.push((error, parse_error));
        }
        return errors;
    }

    /// `Invalid([u8; N])`, whose `Display` appends the bytes in the type's
    /// case.
    fn invalid_variant(&self) -> ErrorVariant {
        let array = self.array();
        let byte_format = self.cfg.fmt.byte_format();
        return ErrorVariant {
            tokens: quote! {
                /// A `valid` callback rejected these bytes.
                Invalid(#array),
            },
            variant: quote! { Invalid },
            failure: Failure::Value,
            binding: quote! { bytes },
            context: quote! {
                {
                    for byte in bytes {
                        ::core::write!(formatter, #byte_format, byte)?;
                    }
                    ::core::result::Result::Ok(())
                }
            },
        };
    }

    /// An error enum of `variants` with `message()`, `Display` (the
    /// message, `: `, the variant's context), and `core::error::Error`.
    fn error_enum(
        &self,
        name: &Ident,
        visibility: &syn::Visibility,
        doc: &str,
        variants: &[ErrorVariant],
    ) -> TokenStream {
        let konst = self.konst();
        let declared = variants.iter().map(|it| &it.tokens);
        let messages = variants.iter().map(|it| {
            let variant = &it.variant;
            let message = self.messages.panic(it.failure);
            return quote! { Self::#variant(_) => #message, };
        });
        let displays = variants.iter().map(|it| {
            let variant = &it.variant;
            let binding = &it.binding;
            let head = self.messages.head(it.failure);
            let context = &it.context;
            return quote! {
                Self::#variant(#binding) => {
                    formatter.write_str(#head)?;
                    #context
                }
            };
        });

        return quote! {
            #[doc = #doc]
            #[::core::prelude::v1::derive(
                ::core::clone::Clone,
                ::core::marker::Copy,
                ::core::fmt::Debug,
                ::core::cmp::PartialEq,
                ::core::cmp::Eq,
                ::core::hash::Hash,
            )]
            #visibility enum #name {
                #(#declared)*
            }

            impl #name {
                /// What failed, naming the type and what it expects.
                #[must_use]
                #[inline(always)]
                pub #konst fn message(&self) -> &'static str {
                    return match self {
                        #(#messages)*
                    };
                }
            }

            impl ::core::fmt::Display for #name {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return match self {
                        #(#displays)*
                    };
                }
            }

            impl ::core::error::Error for #name {}
        };
    }

    /// The item's own attributes: `repr(transparent)` and the derived
    /// traits, `Clone` and the comparisons `const` under `konst = nightly`.
    fn item_attributes(&self) -> TokenStream {
        let flags = self.cfg.flags;
        let repr = repr_transparent(flags.has(BytesFlag::Repr));
        let mut compared = vec![
            quote! { ::core::clone::Clone },
            quote! { ::core::cmp::PartialEq },
            quote! { ::core::cmp::Eq },
        ];
        if flags.has(BytesFlag::Ord) {
            compared.push(quote! { ::core::cmp::PartialOrd });
            compared.push(quote! { ::core::cmp::Ord });
        }
        let mut plain = vec![quote! { ::core::marker::Copy }];
        if flags.has(BytesFlag::Hash) {
            plain.push(quote! { ::core::hash::Hash });
        }
        let compared = Konst::derive_when(
            self.cfg.konst == Konst::Nightly,
            quote! { #(#compared),* },
        );
        let plain = derive_attr(quote! { #(#plain),* });
        return quote! {
            #repr
            #plain
            #compared
        };
    }

    fn ekran(self) -> syn::Result<TokenStream> {
        let mut item = self.item.clone();
        let mut envelope = Envelope::new(&self.cfg.hide_in, &item, &item.vis);
        envelope.prepare(&mut item, None::<&marker_tree::Cfg>)?;
        let generated = [
            self.make_helpers(),
            self.make_rt(),
            self.make_core(),
            self.make_conversions(),
            self.make_debug(),
            self.make_display(),
            self.make_from_str(),
            self.make_serde(),
            self.make_default(),
        ]
        .into_iter()
        .collect::<TokenStream>();
        let errors = self
            .ekran_errors(&envelope.beside())
            .into_iter()
            .map(|(error, name)| {
                envelope.export(envelope.declared().clone(), name);
                return error;
            })
            .collect::<TokenStream>();
        let scope = lint_scope(TEXT_LINTS, generated);

        return Ok(envelope.finish(
            self.item_attributes(),
            item,
            quote! {
                #errors
                #scope
            },
        ));
    }
}
