//! Per-type literal macros: `#[typekin::integral(domain = 1..)] struct
//! Port(u16);` also generates `port!`. `port!(443)` builds the wrapper in a
//! block-level `const` item, so an invalid value is a compile error (reported
//! by `cargo check`) and a valid one leaves no runtime check or panic path.
//! `port!(const 443)` uses an inline `const` block instead, which also works
//! where the type mentions generic parameters of the enclosing item.
//!
//! A text type cannot hold its `String` in a constant: its check returns a
//! proof of the literal's validity (`Option<Proof>`), checked in a
//! `const _` item (`cargo check`) and taken from an inline `const` block,
//! which a hidden runtime constructor turns into the value
//! (`LitMacro::building_with`).
//!
//! The macro is named after the snake-cased type. Below `pub` it is a
//! `macro_rules!` made path-addressable by a `use`; a `pub` type needs
//! `#[macro_export]`, under a mangled name re-exported beside the type. A
//! macro body names items unhygienically, so the expansion names the type as
//! written (`Port`, resolved at the call site), and a hidden guard method
//! rejects a different type of the same name. With `lit_path` it names
//! `$crate::…` instead, a check beside the type proves the path names it,
//! and the export name follows the path (ADR 0034).

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::{
    Mutex,
    PoisonError,
};

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    ToTokens,
    format_ident,
    quote,
};
use syn::ext::IdentExt;
use syn::parse::ParseStream;
use syn::{
    GenericParam,
    Generics,
    Path,
    Visibility,
};

use crate::zmachinery::zz_lib::{
    Failure,
    Key,
    Messages,
};
use crate::zmachinery::zz_names::{
    NameKey,
    Names,
};
use crate::zmachinery::zz_runner::{
    MkErr,
    snake_case_of,
};

/// Rust keywords (strict and reserved, edition 2024): not valid macro names.
const KEYWORDS: [&str; 51] = [
    "as",
    "async",
    "await",
    "break",
    "const",
    "continue",
    "crate",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "fn",
    "for",
    "gen",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "type",
    "unsafe",
    "use",
    "where",
    "while",
    "abstract",
    "become",
    "box",
    "do",
    "final",
    "macro",
    "override",
    "priv",
    "typeof",
    "unsized",
    "virtual",
    "yield",
    "try",
];

/// Macros usable without an import: a generated macro with one of these
/// names would silently replace it in the defining module.
const PRELUDE_MACROS: [&str; 40] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "cfg",
    "cfg_select",
    "column",
    "compile_error",
    "concat",
    "dbg",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "env",
    "eprint",
    "eprintln",
    "file",
    "format",
    "format_args",
    "include",
    "include_bytes",
    "include_str",
    "line",
    "matches",
    "module_path",
    "option_env",
    "panic",
    "print",
    "println",
    "stringify",
    "thread_local",
    "todo",
    "unimplemented",
    "unreachable",
    "vec",
    "write",
    "writeln",
    "const_format_args",
    "concat_idents",
    "log_syntax",
    "trace_macros",
];

/// One annotated type's literal macro.
pub(crate) struct LitMacro {
    ty: Ident,
    generics: Generics,
    name: Ident,
    /// The `#[macro_export]` name of a `pub` type's macro.
    exported: Option<Ident>,
    anchor: Anchor,
    /// The type as the expansion names it: `Port` or `$crate::net::Port`.
    path: TokenStream,
    generic: bool,
    /// Every type and const parameter has a default, so the plain item form
    /// can name the type without arguments.
    defaults: bool,
    /// The failure message and `: `, which the stringified constant
    /// follows: `Port: literal not in 1..=1023: 0`.
    head: String,
    /// The block-level constant the item form builds, named with the
    /// declaration's hash: the value may name a constant of the caller's
    /// (`port!(VALUE)`), which a fixed name would shadow.
    konst: Ident,
    /// The const constructor the expansion calls: `try_make`, a duration's
    /// `try_from_count`, or a text's literal check.
    constructor: Ident,
    /// The runtime constructor that turns the proof `constructor` returns
    /// into the value; `None` where `constructor` returns the value.
    build: Option<Ident>,
}

/// What ties the expansion to the annotated type.
enum Anchor {
    /// The type as written, resolved at the call site: the expansion calls
    /// a guard method only this type has, so a same-named type fails.
    Guard(Ident),
    /// `lit_path`: the expansion names `$crate::…`, and a check beside the
    /// type proves that the path names it.
    Path(Path),
}

/// The literal macro's name: `lit_name`, else the snake-cased type name with
/// the type's span.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct LitMacroName;

impl NameKey for LitMacroName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return snake_case_of(&owner.to_string());
    }

    fn default_span(
        self,
        owner: &Ident,
    ) -> Span {
        return owner.span();
    }
}

/// `lit_name` and `lit_path`: the literal macro's name and the path its
/// expansion names the type by.
#[derive(Clone, Default)]
pub(crate) struct LitCfg {
    /// `lit_name = ident`: overrides the literal macro's name.
    name: Option<Ident>,
    /// `lit_path = crate::…::Type`: the path the literal macro expands to.
    path: Option<Path>,
}

impl LitCfg {
    /// `lit_name` or `lit_path` (`key`); `false` for any other key.
    pub(crate) fn parse_attr(
        &mut self,
        key: Key,
        input: ParseStream,
    ) -> syn::Result<bool> {
        match key {
            Key::LitName => self.name = Some(input.parse()?),
            Key::LitPath => self.path = Some(input.parse()?),
            _ => return Ok(false),
        }
        return Ok(true);
    }

    /// Whether the macro is generated: as `explicit` (`with` or `without =
    /// lit_macro`, at its span) says, an explicit `with` failing with
    /// `refusal` where the check cannot be `const` (`!konst`); else
    /// `default`. `lit_name` and `lit_path` need the macro.
    pub(crate) fn resolve(
        &self,
        explicit: Option<(bool, Span)>,
        konst: bool,
        refusal: &str,
        default: bool,
    ) -> syn::Result<bool> {
        let enabled = match explicit {
            Some((true, span)) if !konst => return span.fail(refusal),
            Some((enabled, _)) => enabled,
            None => default,
        };
        if !enabled {
            if let Some(name) = &self.name {
                return name.fail("`lit_name` needs the literal macro");
            }
            if let Some(path) = &self.path {
                return path.fail("`lit_path` needs the literal macro");
            }
        }
        return Ok(enabled);
    }

    /// The span of a request for the macro: an explicit `with =
    /// lit_macro` (`explicit`), `lit_name`, or `lit_path`.
    pub(crate) fn requested(
        &self,
        explicit: Option<(bool, Span)>,
    ) -> Option<Span> {
        if let Some((true, span)) = explicit {
            return Some(span);
        }
        return self
            .name
            .as_ref()
            .map(Ident::span)
            .or_else(|| self.path.as_ref().map(syn::spanned::Spanned::span));
    }
}

impl LitMacro {
    /// The macro of `ty` under `lit`'s settings; `messages` gives the
    /// failure message the constant's tokens follow.
    pub(crate) fn new(
        ty: &Ident,
        generics: &Generics,
        visibility: &Visibility,
        lit: &LitCfg,
        messages: &Messages,
    ) -> syn::Result<Self> {
        check_name(ty, lit.name.as_ref())?;
        let mut names = Names::default();
        if let Some(name) = &lit.name {
            names.choose(LitMacroName, name.clone());
        }
        let name = names.resolve(ty.clone()).get(LitMacroName);

        let hash = hash_of(ty);
        let (anchor, path) = match &lit.path {
            Some(path) => (Anchor::Path(path.clone()), crate_path(path)?),
            None => {
                let guard = format_ident!("__typekin_lit_{hash}");
                (Anchor::Guard(guard), ty.to_token_stream())
            }
        };
        let exported = match (visibility, &anchor) {
            (Visibility::Public(_), Anchor::Path(path)) => {
                Some(path_export(&name, path))
            }
            (Visibility::Public(_), Anchor::Guard(_)) => {
                let exported =
                    format_ident!("__typekin_{}_{hash}", name.unraw());
                claim_export(&exported, ty)?;
                Some(exported)
            }
            _ => None,
        };
        let defaults = generics.params.iter().all(|it| match it {
            GenericParam::Lifetime(_) => true,
            GenericParam::Type(it) => it.default.is_some(),
            GenericParam::Const(it) => it.default.is_some(),
        });

        return Ok(Self {
            ty: ty.clone(),
            generics: generics.clone(),
            name,
            exported,
            anchor,
            path,
            generic: !generics.params.is_empty(),
            defaults,
            head: messages.head(Failure::Literal),
            konst: format_ident!("__TYPEKIN_LIT_{}", hash.to_uppercase()),
            constructor: Ident::new("try_make", Span::call_site()),
            build: None,
        });
    }

    /// This macro calling `constructor` in place of `try_make`.
    pub(crate) fn constructing_with(
        mut self,
        constructor: Ident,
    ) -> Self {
        self.constructor = constructor;
        return self;
    }

    /// This macro checking with `check`, a `const fn(&'static str) ->
    /// Option<Proof>`, and building at runtime with `build`, a `fn(Proof)
    /// -> Self`: for a type no constant can hold (text). The type is not
    /// generic.
    pub(crate) fn building_with(
        mut self,
        check: Ident,
        build: Ident,
    ) -> Self {
        assert!(!self.generic, "a built literal's type is not generic");
        self.constructor = check;
        self.build = Some(build);
        return self;
    }

    /// The name callers use: `port` for `port!`.
    pub(crate) fn name(&self) -> &Ident {
        return &self.name;
    }

    /// What ties the expansion to this type, beside it: an inherent `impl`
    /// (`impl_generics`, `ty`, `where_clause` its header) with the guard
    /// method the expansion calls, or under `lit_path` the check that the
    /// path names this type, a function in an anonymous constant that
    /// returns its argument, a value of the path's type, as this type.
    pub(crate) fn guard(
        &self,
        impl_generics: impl ToTokens,
        ty: impl ToTokens,
        where_clause: impl ToTokens,
    ) -> TokenStream {
        return match &self.anchor {
            Anchor::Guard(guard) => quote! {
                impl #impl_generics #ty #where_clause {
                    #[doc(hidden)]
                    #[inline(always)]
                    pub const fn #guard(&self) {}
                }
            },
            Anchor::Path(path) => {
                let own = &self.ty;
                let (impl_generics, ty_generics, where_clause) =
                    self.generics.split_for_impl();
                quote! {
                    const _: () = {
                        #[allow(dead_code)]
                        fn names_the_type #impl_generics(
                            __it: #path #ty_generics,
                        ) -> #own #ty_generics #where_clause {
                            return __it;
                        }
                    };
                }
            }
        };
    }

    /// The guard call on `__value`, the built value, where there is a guard.
    fn guard_call(&self) -> Option<TokenStream> {
        let Anchor::Guard(guard) = &self.anchor
        else {
            return None;
        };
        return Some(quote! { __value.#guard(); });
    }

    /// The macro and the `use` that makes it path-addressable in its module.
    /// `hidden`: emitted inside the `hide_in` module, whose re-export of
    /// [`Self::name`] the caller adds.
    pub(crate) fn definition(
        &self,
        visibility: &Visibility,
        hidden: bool,
    ) -> TokenStream {
        let name = &self.name;
        let arms = self.arms();
        let doc = self.doc();

        return match &self.exported {
            Some(exported) => quote! {
                #[doc(hidden)]
                #[macro_export]
                macro_rules! #exported {
                    #arms
                }

                #doc
                #[doc(inline)]
                #[allow(unused_imports)]
                pub use #exported as #name;
            },
            None => {
                let visibility = match hidden {
                    // The re-export beside the type narrows it to the
                    // declared visibility.
                    true => quote! { pub(crate) },
                    false => visibility.to_token_stream(),
                };
                quote! {
                    #doc
                    #[allow(unused_macros)]
                    macro_rules! #name {
                        #arms
                    }

                    #[allow(unused_imports)]
                    #visibility use #name;
                }
            }
        };
    }

    fn doc(&self) -> TokenStream {
        let name = &self.name;
        let ty = &self.ty;
        let summary = format!(
            " Builds a [`{ty}`] from a constant checked at compile time: an \
            invalid value is a compile error."
        );
        let usage = match (self.generic, &self.build) {
            (false, None) => format!(
                " `{name}!(value)` uses a `const` item, checked by \
                `cargo check`; `{name}!(const value)` uses an inline `const` \
                block."
            ),
            (false, Some(_)) => format!(
                " `{name}!(value)` checks it in a `const` item, checked by \
                `cargo check`; `{name}!(const value)` only in an inline \
                `const` block, which a build evaluates. The value itself is \
                built at runtime, without a check."
            ),
            (true, _) => format!(
                " `{name}!([Args]: value)` uses a `const` item, checked by \
                `cargo check`; `{name}!(const [Args]: value)` uses an inline \
                `const` block, and `{name}!(const value)` infers the \
                arguments."
            ),
        };
        return quote! {
            #[doc = #summary]
            #[doc = ""]
            #[doc = #usage]
        };
    }

    fn arms(&self) -> TokenStream {
        let ty = &self.path;
        let constructor = &self.constructor;
        if let Some(build) = &self.build {
            return self.built_arms(build);
        }
        let konst = &self.konst;
        let item = |ty_tokens: TokenStream, call: TokenStream| {
            let checked = self.checked(call);
            return quote! {
                {
                    const #konst: #ty_tokens = #checked;
                    #konst
                }
            };
        };
        let inline = |call: TokenStream| {
            let checked = self.checked(call);
            return quote! { const { #checked } };
        };

        let plain = match (self.generic, self.defaults) {
            (false, _) | (true, true) => {
                let it =
                    item(quote! { #ty }, quote! { #ty::#constructor($value) });
                quote! { ($value:expr) => { #it }; }
            }
            (true, false) => {
                let name = &self.name;
                let message = format!(
                    "`{name}!` needs generic arguments: `{name}!([Args]: \
                    value)`, or `{name}!(const value)` to infer them"
                );
                quote! {
                    ($value:expr) => {
                        ::core::compile_error!(#message)
                    };
                }
            }
        };
        let inline_plain = inline(quote! { #ty::#constructor($value) });
        if !self.generic {
            return quote! {
                (const $value:expr) => { #inline_plain };
                #plain
            };
        }

        // The arguments' brackets are followed by `:`, which no expression
        // is, so `[5, 6][0]` stays an expression.
        let explicit_ty = quote! { #ty<$($args)*> };
        let explicit_call = quote! { #ty::<$($args)*>::#constructor($value) };
        let inline_explicit = inline(explicit_call.clone());
        let item_explicit = item(explicit_ty, explicit_call);
        return quote! {
            (const [$($args:tt)*]: $value:expr) => { #inline_explicit };
            (const $value:expr) => { #inline_plain };
            ([$($args:tt)*]: $value:expr) => { #item_explicit };
            #plain
        };
    }

    /// The arms of a literal built at runtime from a proof: the proof taken
    /// from an inline `const` block, beside a `const _` item that checks
    /// the same call for `cargo check` (an inline `const` block in a
    /// function body is evaluated only by a build).
    fn built_arms(
        &self,
        build: &Ident,
    ) -> TokenStream {
        let ty = &self.path;
        let constructor = &self.constructor;
        let guard = self.guard_call();
        let failure = self.failure();
        let proof = quote! {
            match #ty::#constructor($value) {
                ::core::option::Option::Some(__proof) => __proof,
                ::core::option::Option::None => #failure,
            }
        };
        let value = quote! {
            let __value = #ty::#build(const { #proof });
            #guard
            __value
        };
        return quote! {
            (const $value:expr) => {
                {
                    #value
                }
            };
            ($value:expr) => {
                {
                    const _: () = {
                        #proof;
                    };
                    #value
                }
            };
        };
    }

    /// `call` evaluated, with the guard on success and a panic naming the
    /// type and the validation, then the value's tokens, otherwise.
    fn checked(
        &self,
        call: TokenStream,
    ) -> TokenStream {
        let guard = self.guard_call();
        let failure = self.failure();
        return quote! {
            match #call {
                ::core::result::Result::Ok(__value) => {
                    #guard
                    __value
                }
                ::core::result::Result::Err(_) => #failure,
            }
        };
    }

    /// The panic of a rejected constant: the type and the validation, then
    /// the constant's tokens.
    fn failure(&self) -> TokenStream {
        let head = &self.head;
        return quote! {
            ::core::panic!(
                "{}",
                ::core::concat!(#head, ::core::stringify!($value)),
            )
        };
    }
}

/// Fails where the macro's name, `lit_name` (`chosen`) or else the one
/// derived from `ty`, is a keyword or shadows a prelude macro: at the key,
/// or at the type.
fn check_name(
    ty: &Ident,
    chosen: Option<&Ident>,
) -> syn::Result<()> {
    let name = match chosen {
        Some(it) => it.unraw().to_string(),
        None => LitMacroName.default_name(ty),
    };
    let problem = if KEYWORDS.contains(&name.as_str()) {
        "which is a keyword".to_string()
    }
    else if PRELUDE_MACROS.contains(&name.as_str()) {
        format!("shadowing `core::{name}!`")
    }
    else {
        return Ok(());
    };
    return match chosen {
        Some(it) => it.fail(format!(
            "`lit_name = {name}` would generate `{name}!`, {problem}; choose \
            another name"
        )),
        None => ty.fail(format!(
            "`{}` would generate `{name}!`, {problem}; set `lit_name` or add \
            `without = lit_macro`",
            ty.unraw(),
        )),
    };
}

/// `crate::a::Type` as `$crate::a::Type`.
fn crate_path(path: &Path) -> syn::Result<TokenStream> {
    let mut segments = path.segments.iter();
    let starts_at_crate = path.leading_colon.is_none()
        && segments.next().is_some_and(|it| it.ident == "crate");
    if !starts_at_crate || path.segments.len() < 2 {
        return path.fail(
            "lit_path must be a crate-relative path such as `crate::net::Port`",
        );
    }
    if let Some(it) = path.segments.iter().find(|it| !it.arguments.is_none()) {
        return it.fail("lit_path cannot have generic arguments");
    }

    let rest = segments.map(|it| &it.ident);
    return Ok(quote! { $crate #(:: #rest)* });
}

/// The export name of `name!` under a `lit_path` (checked by
/// `crate_path`): `__typekin__` and the name, then `__` before each module
/// of the path, so `crate::net::tcp::Port` exports `port!` as
/// `__typekin__port__net__tcp`. A path names one type, so the name is
/// unique in the crate, and it changes only when the path does.
fn path_export(
    name: &Ident,
    path: &Path,
) -> Ident {
    let modules = path.segments.len() - 2;
    let suffix = path
        .segments
        .iter()
        .skip(1)
        .take(modules)
        .map(|it| format!("__{}", it.ident.unraw()))
        .collect::<String>();
    return format_ident!("__typekin__{}{}", name.unraw(), suffix);
}

/// FNV-1a over the type name and its source location, for a macro without
/// `lit_path`: distinct for same-named types in different modules of one
/// crate, whose `#[macro_export]` names share the crate root, and for their
/// guards. The file is relative to the crate's manifest directory, so the
/// names are the same in every checkout; they change whenever the
/// declaration moves.
fn hash_of(ty: &Ident) -> String {
    let span = ty.span();
    let start = span.start();
    let file = manifest_relative(&span.file());
    let key = format!("{}:{}:{}:{}", ty, file, start.line, start.column);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    return format!("{hash:016x}");
}

/// `file` as rustc names it (relative to its working directory, or
/// absolute) relative to `CARGO_MANIFEST_DIR`; as named where it lies
/// outside it or Cargo did not invoke rustc.
fn manifest_relative(file: &str) -> String {
    let Some(manifest) = std::env::var_os("CARGO_MANIFEST_DIR")
    else {
        return file.to_string();
    };
    let Ok(absolute) = std::env::current_dir().map(|it| it.join(file))
    else {
        return file.to_string();
    };
    return match absolute.strip_prefix(manifest) {
        Ok(relative) => relative.to_string_lossy().into_owned(),
        Err(_) => file.to_string(),
    };
}

/// The `#[macro_export]` names of hashed exports this compilation has
/// generated, each with the declaration (its span's `Debug`: location and
/// macro expansion) that took it.
static EXPORTS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Claims `exported` for the declaration of `ty`. A `macro_rules!` that
/// declares a `pub` type expands it at one location each time, so each
/// expansion hashes to the same export: that is an error recommending
/// `lit_path` at the second, where rustc would only report the duplicate
/// macro. Where the span names no file on disk (rust-analyzer, unit tests),
/// locations tell no declarations apart, and nothing is claimed.
fn claim_export(
    exported: &Ident,
    ty: &Ident,
) -> syn::Result<()> {
    let span = ty.span();
    if span.local_file().is_none() {
        return Ok(());
    }
    let declaration = format!("{span:?}");
    let mut exports = EXPORTS.lock().unwrap_or_else(PoisonError::into_inner);
    match exports.entry(exported.to_string()) {
        Entry::Vacant(it) => {
            it.insert(declaration);
        }
        Entry::Occupied(it) if *it.get() == declaration => {}
        Entry::Occupied(_) => {
            return ty.fail(format!(
                "another `pub` `{ty}` declared at this location (by a macro \
                expanded more than once) already exports its literal macro \
                as `{exported}`; set `lit_path = crate::…::{ty}` to export \
                each by its path, or add `without = lit_macro`",
                ty = ty.unraw(),
            ));
        }
    }
    return Ok(());
}
