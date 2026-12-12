//! `bytes`: a fixed-width byte identifier, a `[u8; N]` newtype written as
//! `2N` hex digits (ADR 0036).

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
    ItemStruct,
    Lit,
    Path,
    Type,
};

use crate::marker_tree;
use crate::zmachinery::rt::base::{
    BaseParts,
    Rt,
};
use crate::zmachinery::zz_flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::zz_hide::{
    Envelope,
    HideCfg,
    HideIn,
};
use crate::zmachinery::zz_lib::{
    ErrorArm,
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
use crate::zmachinery::zz_names::{
    ItemName,
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_runner::{
    MkErr,
    ToCollection as _,
};
use crate::zmachinery::{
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

/// What a bytes item may write itself, with the flag of typekin's own.
const ITEM_ATTRS: [(zz::ItemAttr, BytesFlag); 4] = [
    (zz::ItemAttr::Derive(zz::StdTrait::Debug), BytesFlag::Debug),
    (zz::ItemAttr::Derive(zz::StdTrait::Hash), BytesFlag::Hash),
    (zz::ItemAttr::Derive(zz::StdTrait::Ord), BytesFlag::Ord),
    (
        zz::ItemAttr::Derive(zz::StdTrait::PartialOrd),
        BytesFlag::Ord,
    ),
];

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
    /// The runtime of `with = rt`, at `rt_path = PATH` or `::typekin::rt`.
    rt: Option<Rt>,
}

impl Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.debug_struct("BytesCfg").finish_non_exhaustive();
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
            fmt: BytesFmt::default(),
            callbacks: Vec::new(),
            error: zz::ErrorChoice::Unit,
            wording: zz::Wording::default(),
            settings: FlagSettings::default(),
            flags: Flags::default(),
            hide_in: HideIn::default(),
            rt: None,
        };
        let mut rt_path = None;
        zz::parse_inner(input, zz::Site::Bytes, |key, rest| {
            match key {
                Key::Konst => this.konst = rest.parse()?,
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
                Key::RtPath => rt_path = Some(rest.parse::<Path>()?),
                Key::With => this.settings.parse(rest, true)?,
                Key::Without => this.settings.parse(rest, false)?,
                _ => return Ok(false),
            }
            return Ok(true);
        })?;
        this.settings.apply(&mut this.flags);
        this.rt = Rt::of(this.flags.has(BytesFlag::Rt), rt_path.as_ref())?;

        return Ok(this);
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
    /// `raw`: the bytes by value, under this name on every bytes type.
    RawFn,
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
            Self::RawFn => "raw".to_string(),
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
    let field = zz::sole_field(item, shape_error)?;
    let Type::Array(array) = zz::peeled(&field.ty)
    else {
        return field.ty.fail(shape_error);
    };
    if !matches!(
        zz::peeled(&array.elem),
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
        let default = zz::take_derive(&mut item.attrs, zz::StdTrait::Default)?;
        if let Some(derive) = &default
            && !cfg.callbacks.is_empty()
        {
            return derive.fail(
                "`Default` builds zero bytes without validation, so it \
                cannot be derived beside a `valid` callback; implement \
                `Default` by hand",
            );
        }
        zz::check_attributes(
            &item,
            &zz::LINT_ATTRIBUTES,
            &ITEM_ATTRS,
            cfg.flags,
        )?;
        zz::reject_needless_error(
            &cfg.error,
            !cfg.callbacks.is_empty() || cfg.flags.has(BytesFlag::FromStr),
            "a `valid` callback or `with = from_str`",
        )?;
        let mut names = Names::default();
        if let Some(name) = cfg.error.named() {
            names.choose(BytesName::Error, name.clone());
        }
        let names = names.resolve(item.ident.clone());
        let verdict = (!cfg.callbacks.is_empty())
            .then(|| zz::rejected_by(&cfg.callbacks));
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
        return quote! { [::core::primitive::u8; #n] };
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
            &quote! { &__bytes },
        )
        .construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(invalid),
            quote! { #ty(__bytes) },
        );
    }

    /// `from_bytes` or `try_from_bytes`, `bytes`, and `raw`.
    fn make_core(&self) -> TokenStream {
        let ty = &self.ty;
        let array = self.array();
        let konst = self.konst();
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        let bytes = self.names.get(BytesName::Bytes);
        let raw_fn = self.names.get(BytesName::RawFn);
        let construct = match self.validates() {
            false => {
                let from_bytes = self.names.get(BytesName::FromBytes);
                quote! {
                    #must_use
                    #[inline(always)]
                    pub #konst fn #from_bytes(__bytes: #array) -> Self {
                        return Self(__bytes);
                    }
                }
            }
            true => {
                let try_from_bytes = self.names.get(BytesName::TryFromBytes);
                let error = self.bytes_error();
                let invalid = match self.error_name() {
                    Some(name) => quote! { #name::Invalid(__bytes) },
                    None => quote! { __bytes },
                };
                let body = self.validated(invalid);
                // It calls the `valid` callbacks (ADR 0010).
                let konst = Konst::konst(
                    konst.is_some() && !self.cfg.konst.read_skips(true),
                );
                quote! {
                    #[inline(always)]
                    pub #konst fn #try_from_bytes(
                        __bytes: #array,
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

                /// The bytes.
                #must_use
                #[inline(always)]
                pub #konst fn #raw_fn(self) -> #array {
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
                    fn from(__bytes: #array) -> Self {
                        return Self(__bytes);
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
                            __bytes: #array,
                        ) -> ::core::result::Result<Self, Self::Error> {
                            return Self::#try_from_bytes(__bytes);
                        }
                    }
                }
            }
        };

        return quote! {
            #into

            impl ::core::convert::From<#ty> for #array {
                #[inline(always)]
                fn from(__value: #ty) -> Self {
                    return __value.0;
                }
            }

            impl ::core::convert::AsRef<[::core::primitive::u8]> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &[::core::primitive::u8] {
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

    /// The private helpers of the generated scope: `__encode` and `__Hex`,
    /// the fixed-width writer, without allocating; `__decode` and
    /// `__Rejection`, the reader, either case, without allocating. Under
    /// `rt`, none: the runtime's `HexBytes` and `rt::hex` hold them.
    fn make_helpers(&self) -> TokenStream {
        if self.cfg.rt.as_ref().is_some() {
            return TokenStream::new();
        }
        let array = self.array();
        let n = self.n();
        let digits = self.digits();
        let writer = self.writes_hex().then(|| {
            let table = self.cfg.fmt.digits();
            let encode = zz_hex_bytes::encode_loop(
                &quote! { DIGITS },
                &quote! { __text },
                &quote! { __bytes },
            );
            let pad = zz_hex_bytes::pad_body(
                &quote! { let __text = __encode(self.0); },
                &quote! { &__text },
            );
            return quote! {
                // The bytes as `2N` hex digits, two per byte, most
                // significant nibble first. A loop over every byte, so
                // `#[inline]`, not `always`: the optimizer decides.
                #[inline]
                fn __encode(__bytes: &#array) -> [::core::primitive::u8; #digits] {
                    const DIGITS: &[::core::primitive::u8; 16] = #table;
                    let mut __text = [0u8; #digits];
                    #encode
                    return __text;
                }

                // The bytes' hex text as `Display` and `Debug`, padded as
                // the formatter asks.
                struct __Hex<'a>(&'a #array);

                impl ::core::fmt::Display for __Hex<'_> {
                    #[inline(always)]
                    fn fmt(
                        &self,
                        __formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        #pad
                    }
                }

                impl ::core::fmt::Debug for __Hex<'_> {
                    #[inline(always)]
                    fn fmt(
                        &self,
                        __formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        return ::core::fmt::Display::fmt(self, __formatter);
                    }
                }
            };
        });
        let reader = self.reads_hex().then(|| {
            let decode = zz_hex_bytes::decode_body(
                &quote! { #n },
                &quote! { #digits },
                &quote! { __Rejection },
            );
            return quote! {
                // Why a text is not the bytes' hex text.
                enum __Rejection {
                    // This many characters, all hex digits, not `2N`.
                    Length(::core::primitive::usize),
                    // The first character that is not a hex digit.
                    Digit(::core::primitive::char),
                }

                // The bytes of `2N` hex digits of either case. The first
                // character that is not a hex digit is reported before
                // the length. A loop over every digit, so `#[inline]`, not
                // `always`: the optimizer decides.
                #[inline]
                fn __decode(__text: &::core::primitive::str) -> ::core::result::Result<#array, __Rejection> {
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
    /// `__encode`, or under `rt` `HexBytes::encode`.
    fn encode_call(
        &self,
        bytes: &TokenStream,
    ) -> TokenStream {
        let Some(rt) = self.cfg.rt.as_ref()
        else {
            return quote! { __encode(#bytes) };
        };
        let (ty, hex_bytes) = (&self.ty, self.hex_bytes(rt));
        return quote! { <#ty as #hex_bytes>::encode(#bytes) };
    }

    /// The bytes of `text`, a `&str`, or a `Rejection`: the private
    /// `__decode`, or under `rt` `HexBytes::decode`.
    fn decode_call(
        &self,
        text: &TokenStream,
    ) -> TokenStream {
        let Some(rt) = self.cfg.rt.as_ref()
        else {
            return quote! { __decode(#text) };
        };
        let (ty, hex_bytes) = (&self.ty, self.hex_bytes(rt));
        return quote! { <#ty as #hex_bytes>::decode(#text) };
    }

    /// The path of `Rejection`: the private `__Rejection`, or
    /// `rt::hex::Rejection`.
    fn rejection(&self) -> TokenStream {
        let Some(rt) = self.cfg.rt.as_ref()
        else {
            return quote! { __Rejection };
        };
        let hex = rt.item("hex");
        return quote! { #hex::Rejection };
    }

    /// `bytes`, a `&[u8; N]`, as padded hex text in `Display` and `Debug`:
    /// the private `__Hex`, or under `rt` `rt::hex::HexText` of its digits.
    fn hex_text(
        &self,
        bytes: &TokenStream,
    ) -> TokenStream {
        let Some(rt) = self.cfg.rt.as_ref()
        else {
            return quote! { __Hex(#bytes) };
        };
        let hex = rt.item("hex");
        let encoded = self.encode_call(bytes);
        return quote! { #hex::HexText(#encoded) };
    }

    /// Under `rt`, the runtime's traits: `Typekin`, `Construct` without
    /// callbacks (`from_bytes`), and `HexBytes<N>`, whose `Text` is the
    /// `[u8; 2N]` digits and `UPPER` the case.
    fn make_rt(&self) -> TokenStream {
        let Some(rt) = self.cfg.rt.as_ref()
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
                    Some(name) => quote! { #name::Invalid(__bytes) },
                    None => quote! { __bytes },
                };
                let validated = self.validated(invalid);
                (
                    self.bytes_error(),
                    quote! {
                        let __bytes = __it;
                        #validated
                    },
                )
            }
            false => (
                quote! { ::core::convert::Infallible },
                quote! { return ::core::result::Result::Ok(Self(__it)); },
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
                    fn construct(__it: #array) -> Self {
                        return Self(__it);
                    }
                }
            };
        });
        let hex_bytes = self.hex_bytes(rt);
        let upper = self.cfg.fmt.upper();
        return quote! {
            #konst impl #typekin for #ty {
                #base
            }

            #construct

            impl #hex_bytes for #ty {
                type Text = [::core::primitive::u8; #digits];

                const BLANK: Self::Text = [0u8; #digits];
                const UPPER: ::core::primitive::bool = #upper;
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
                #[inline(always)]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __formatter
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
                #[inline(always)]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(&#hex, __formatter);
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
        let decode = self.decode_call(&quote! { __text });
        let (rejected, invalid) = match self.parse_error_name() {
            Some(name) => (
                quote! {
                    ::core::result::Result::Err(#rejection::Length(__count)) => {
                        return ::core::result::Result::Err(#name::Length(__count));
                    }
                    ::core::result::Result::Err(#rejection::Digit(__character)) => {
                        return ::core::result::Result::Err(#name::Digit(__character));
                    }
                },
                quote! { #name::Invalid(__bytes) },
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

                #[inline(always)]
                fn from_str(__text: &::core::primitive::str) -> ::core::result::Result<Self, Self::Err> {
                    let __bytes = match #decode {
                        ::core::result::Result::Ok(__bytes) => __bytes,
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
        let (serialized, deserialized, helpers) = match self.cfg.rt.as_ref() {
            Some(rt) => {
                let n = self.n();
                let serde = rt.item("serde");
                (
                    quote! {
                        return #serde::serialize_hex::<#n, Self, __S>(self, __serializer);
                    },
                    quote! {
                        return #serde::deserialize_hex::<#n, Self, __D>(__deserializer);
                    },
                    TokenStream::new(),
                )
            }
            None => self.serde_inline(),
        };
        let impls = zz::serde_impls(&self.ty, &serialized, Some(&deserialized));
        return quote! {
            #impls
            #helpers
        };
    }

    /// The inline bodies of `serialize` and `deserialize`, and the
    /// visitors and `__admit` they use.
    fn serde_inline(&self) -> (TokenStream, TokenStream, TokenStream) {
        let ty = &self.ty;
        let array = self.array();
        let n = self.n();
        let readable = format!("{} hex digits", 2 * self.len);
        let compact = format!("{} bytes", self.len);
        let rejection = self.rejection();
        let serialized = zz_hex_bytes::serialize_body(
            &self.encode_call(&quote! { &self.0 }),
            &quote! { &__text },
            &quote! { #n },
            &quote! { &self.0 },
        );
        let visit_seq = zz_hex_bytes::visit_seq_body(&quote! { #n });
        let visit_bytes = zz_hex_bytes::visit_bytes_body(
            &array,
            &quote! { <__E as ::serde::de::Error> },
        );
        let decode = self.decode_call(&quote! { __text });
        let hex = self.hex_text(&quote! { &__bytes });
        let length = self.messages.head(Failure::Syntax);
        let digit = self.messages.head(Failure::HexDigit);
        let value = self.messages.head(Failure::Value);
        let custom = quote! { <__E as ::serde::de::Error>::custom };
        let text_invalid = quote! {
            #custom(::core::format_args!("{}{}", #value, __text))
        };
        let validated_text = self.validated(text_invalid);
        let bytes_invalid = quote! {
            #custom(::core::format_args!("{}{}", #value, #hex))
        };
        let validated_bytes = self.validated(bytes_invalid);

        let deserialized = quote! {
            if ::serde::Deserializer::is_human_readable(&__deserializer) {
                return ::serde::Deserializer::deserialize_str(
                    __deserializer,
                    __HexVisitor,
                );
            }
            return ::serde::Deserializer::deserialize_tuple(
                __deserializer,
                #n,
                __BytesVisitor,
            );
        };
        let helpers = quote! {
            // Reads the hex text, either case.
            struct __HexVisitor;

            impl<'__de> ::serde::de::Visitor<'__de> for __HexVisitor {
                type Value = #ty;

                #[inline(always)]
                fn expecting(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __formatter.write_str(#readable);
                }

                #[inline(always)]
                fn visit_str<__E>(
                    self,
                    __text: &::core::primitive::str,
                ) -> ::core::result::Result<#ty, __E>
                where
                    __E: ::serde::de::Error,
                {
                    let __bytes = match #decode {
                        ::core::result::Result::Ok(__bytes) => __bytes,
                        ::core::result::Result::Err(#rejection::Length(__count)) => {
                            return ::core::result::Result::Err(
                                #custom(::core::format_args!("{}{}", #length, __count)),
                            );
                        }
                        ::core::result::Result::Err(#rejection::Digit(__character)) => {
                            return ::core::result::Result::Err(
                                #custom(::core::format_args!("{}{}", #digit, __character.escape_debug())),
                            );
                        }
                    };
                    #validated_text
                }
            }

            // Reads `N` bytes: a tuple, as `[u8; N]` writes itself, or a
            // byte string.
            struct __BytesVisitor;

            impl<'__de> ::serde::de::Visitor<'__de> for __BytesVisitor {
                type Value = #ty;

                #[inline(always)]
                fn expecting(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __formatter.write_str(#compact);
                }

                #[inline(always)]
                fn visit_seq<__A>(
                    self,
                    mut __sequence: __A,
                ) -> ::core::result::Result<#ty, __A::Error>
                where
                    __A: ::serde::de::SeqAccess<'__de>,
                {
                    #visit_seq
                }

                #[inline(always)]
                fn visit_bytes<__E>(
                    self,
                    __value: &[::core::primitive::u8],
                ) -> ::core::result::Result<#ty, __E>
                where
                    __E: ::serde::de::Error,
                {
                    #visit_bytes
                }
            }

            // Validates bytes read without text; a rejection appends them
            // as hex.
            #[inline(always)]
            fn __admit<__E>(__bytes: #array) -> ::core::result::Result<#ty, __E>
            where
                __E: ::serde::de::Error,
            {
                #validated_bytes
            }
        };
        return (serialized, deserialized, helpers);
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
    /// `Digit` only (ADR 0036).
    fn ekran_errors(
        &self,
        visibility: &syn::Visibility,
    ) -> Vec<(TokenStream, ItemName)> {
        let Some(name) = self.error_name()
        else {
            return Vec::new();
        };
        let ty = self.ty.unraw();
        let invalid = self.validates().then(|| self.invalid_arm());
        let mut errors = Vec::new();
        if let Some(invalid) = invalid.clone() {
            let error = self.error_enum(
                &name,
                visibility,
                &format!(" Why a [`{ty}`] could not be built."),
                vec![invalid],
            );
            errors.push((error, self.names.item(BytesName::Error)));
        }
        if let Some(parse_error) = self.parse_error_name() {
            let digits = 2 * self.len;
            let doc = format!(
                " The text has this many characters, all hex digits, not \
                {digits}."
            );
            let length = ErrorArm {
                declaration: quote! {
                    #[doc = #doc]
                    Length(::core::primitive::usize),
                },
                pattern: quote! { Self::Length(_) },
                message: self.messages.panic(Failure::Syntax),
                display: quote! { Self::Length(__count) },
                context: Some(
                    quote! { ::core::fmt::Display::fmt(__count, __formatter) },
                ),
            };
            let digit = ErrorArm {
                declaration: quote! {
                    /// This character, the first one, is not a hex digit.
                    Digit(::core::primitive::char),
                },
                pattern: quote! { Self::Digit(_) },
                message: self.messages.panic(Failure::HexDigit),
                display: quote! { Self::Digit(__character) },
                context: Some(quote! {
                    ::core::fmt::Display::fmt(&__character.escape_debug(), __formatter)
                }),
            };
            let mut arms = vec![
                length,
                digit,
            ];
            arms.extend(invalid);
            let error = self.error_enum(
                &parse_error,
                visibility,
                &format!(" Why a text is not a [`{ty}`]."),
                arms,
            );
            let key = match self.validates() {
                true => BytesName::ParseError,
                false => BytesName::Error,
            };
            errors.push((error, self.names.item(key)));
        }
        return errors;
    }

    /// `Invalid([u8; N])`, whose `Display` appends the bytes in the type's
    /// case.
    fn invalid_arm(&self) -> ErrorArm {
        let array = self.array();
        let byte_format = self.cfg.fmt.byte_format();
        return ErrorArm {
            declaration: quote! {
                /// A `valid` callback rejected these bytes.
                Invalid(#array),
            },
            pattern: quote! { Self::Invalid(_) },
            message: self.messages.panic(Failure::Value),
            display: quote! { Self::Invalid(__bytes) },
            context: Some(quote! {
                {
                    for __byte in __bytes {
                        ::core::write!(__formatter, #byte_format, __byte)?;
                    }
                    ::core::result::Result::Ok(())
                }
            }),
        };
    }

    /// An error enum of `arms`, its `message()` `const` like the
    /// constructors.
    fn error_enum(
        &self,
        name: &Ident,
        visibility: &syn::Visibility,
        doc: &str,
        arms: Vec<ErrorArm>,
    ) -> TokenStream {
        return zz::ErrorEnum {
            name,
            visibility,
            doc,
            derive: Some(zz::error_derive(true)),
            konst: self.cfg.konst != Konst::None,
            message_doc: quote! {
                /// What failed, naming the type and what it expects.
            },
            debug: None,
            deref: false,
            arms,
        }
        .tokens();
    }

    /// The item's own attributes: `repr(transparent)` and the derived
    /// traits, `Clone` and the comparisons `const` under `konst = nightly`.
    fn item_attributes(&self) -> TokenStream {
        let flags = self.cfg.flags;
        let repr = repr_transparent();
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
        let mut errors = TokenStream::new();
        for (error, name) in self.ekran_errors(&envelope.beside()) {
            envelope.export(envelope.declared().clone(), name)?;
            errors.extend(error);
        }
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
