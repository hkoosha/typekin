//! The macro for literals: for `struct Port(u16)`, it is called `port!`.
//!
//! ```text
//! let port = port!(443);
//! let port = port!(0); // error: Port: literal not in 1..: 0
//! ```
//!
//! The value is checked while your code is compiled, so nothing is left to do
//! at runtime. There are two ways to use it:
//!
//! - `port!(443)` makes a `const` item. `cargo check` already reports an
//!   invalid value.
//! - `port!(const 443)` makes a `const { … }` block. It can also use generic
//!   parameters of the function around it, but only `cargo build` reports an
//!   invalid value.
//!
//! For text, the check returns a proof that the text is valid. Another function
//! then makes the value from the proof.
//!
//! # Finding the right type
//!
//! The macro writes the name of your type, `Port`. Where you use the macro,
//! that could be a different `Port`. So each type has its own number, and the
//! macro checks it ([`declaration`]).
//!
//! With `lit_path = crate::net::Port`, the macro writes the full path instead.
//! You then don't have to import the type.
//!
//! # Exporting
//!
//! A macro of a `pub` type needs `#[macro_export]`. That puts it into the root
//! of your crate, where names can clash. So it gets a long name there, and a
//! `use` with the short name next to the type (ADR 0034).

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
use quote::ToTokens;
use syn::ext::IdentExt;
use syn::parse::ParseStream;
use syn::{
    GenericParam,
    Generics,
    Path,
    Visibility,
};

use crate::zmachinery::carrier::HANDLE;
use crate::zmachinery::lib::{
    Failure,
    Key,
    Messages,
    ScopeLint,
    lint_allows,
};
use crate::zmachinery::names::{
    NameKey,
    Names,
};
use crate::zmachinery::quote::{
    generated,
    quote,
};
use crate::zmachinery::runner::{
    MkErr,
    snake_case_of,
};

/// The keywords of Rust. A macro can't have such a name.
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

/// Macros that work everywhere without an import. A type `Vec` would replace
/// `vec!` in your module.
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
    "concat_bytes",
    "log_syntax",
    "trace_macros",
];

/// The macro of one type.
pub(crate) struct LitMacro {
    /// The type.
    ty: Ident,
    /// Its generic parameters.
    generics: Generics,
    /// The name of the macro.
    name: Ident,
    /// The long name, if the type is `pub`.
    exported: Option<Ident>,
    /// How it finds the right type.
    anchor: Anchor,
    /// The path of the trait that has the number of the type.
    kin: TokenStream,
    /// How the macro writes the type: `Port`, or `$crate::net::Port`.
    path: TokenStream,
    /// Whether the type has generic parameters.
    generic: bool,
    /// Whether all of them have a default. Also `true` if there are none.
    defaults: bool,
    /// The start of the error message: `Port: literal not in 1..=1023: `.
    head: String,
    /// The name of the `const` item. It contains the number of the type,
    /// because `port!(VALUE)` must not find it instead of your constant.
    konst: Ident,
    /// The function that checks the value.
    constructor: Ident,
    /// For text: the function that makes the value from the proof.
    build: Option<Ident>,
}

/// How the macro finds the right type.
enum Anchor {
    /// By its name. The number tells if it is the right one.
    Guard(u64),
    /// By the path in `lit_path`.
    Path(Path),
}

/// The name of the macro: `lit_name`, or else the name of the type in snake
/// case.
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

/// The settings of the macro.
#[derive(Clone, Default)]
pub(crate) struct LitCfg {
    /// `lit_name = p`: another name for the macro.
    name: Option<Ident>,
    /// `lit_path = crate::net::Port`: the path of the type.
    path: Option<Path>,
}

impl LitCfg {
    /// Reads one of the two settings. `false` if it is a different one.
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

    /// Whether there is a macro. `explicit` is `with = lit_macro` or
    /// `without = lit_macro`. If the value can't be checked in a `const`,
    /// asking for the macro is an error, with the message `refusal`.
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

    /// Where you asked for the macro. `None` if you didn't.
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
    /// Prepares the macro for this type.
    pub(crate) fn new(
        ty: &Ident,
        generics: &Generics,
        visibility: &Visibility,
        lit: &LitCfg,
        messages: &Messages,
        kin: TokenStream,
    ) -> syn::Result<Self> {
        check_name(ty, lit.name.as_ref())?;
        let mut names = Names::default();
        if let Some(name) = &lit.name {
            names.choose(LitMacroName, name.clone());
        }
        let name = names.resolve(ty.clone()).get(LitMacroName);

        let declaration = declaration(ty);
        let hash = format!("{declaration:016x}");
        let (anchor, path) = match &lit.path {
            Some(path) => (Anchor::Path(path.clone()), crate_path(path)?),
            None => (Anchor::Guard(declaration), ty.to_token_stream()),
        };
        let exported = match (visibility, &anchor) {
            (Visibility::Public(_), Anchor::Path(path)) => {
                Some(path_export(&name, path))
            }
            (Visibility::Public(_), Anchor::Guard(_)) => {
                let exported =
                    generated(&format!("__typekin_{}_{hash}", name.unraw()));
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
            kin,
            path,
            generic: !generics.params.is_empty(),
            defaults,
            head: messages.head(Failure::Literal),
            konst: generated(&format!("__TYPEKIN_LIT_{}", hash.to_uppercase())),
            constructor: Ident::new("try_make", Span::call_site()),
            build: None,
        });
    }

    /// The same macro for text: `check` returns the proof, and `build` makes
    /// the value.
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

    /// The name of the macro.
    pub(crate) fn name(&self) -> &Ident {
        return &self.name;
    }

    /// Code that only compiles if `lit_path` is the path of this type. So a
    /// wrong path is an error even if you never use the macro.
    pub(crate) fn guard(&self) -> TokenStream {
        // This code is outside of the module, so it needs its own `allow`.
        let allow = lint_allows(&[ScopeLint::MultipleBoundLocations]);
        return match &self.anchor {
            Anchor::Guard(_) => TokenStream::new(),
            Anchor::Path(path) => {
                let own = &self.ty;
                let (impl_generics, ty_generics, where_clause) =
                    self.generics.split_for_impl();
                quote! {
                    const _: () = {
                        #[allow(dead_code)]
                        #allow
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

    /// The check that the macro found the right type. If the type is generic,
    /// its parameters may be unknown, so the check looks at the value instead.
    fn guard_call(&self) -> Option<TokenStream> {
        let Anchor::Guard(hash) = &self.anchor
        else {
            return None;
        };
        let ty = &self.path;
        let kin = &self.kin;
        if self.generic {
            return Some(quote! {
                const fn __declaration<__T: #kin + ::core::marker::Copy>(_: &__T) -> ::core::primitive::u64 {
                    return <__T as #kin>::DOMAIN.declaration();
                }
                ::core::assert!(__declaration(&__value) == #hash);
            });
        }
        return Some(quote! {
            const _: () = ::core::assert!(<#ty as #kin>::DOMAIN.declaration() == #hash);
        });
    }

    /// The macro and its `use`. If the type is hidden, there is another `use`
    /// outside, which has the visibility you declared.
    pub(crate) fn definition(
        &self,
        visibility: &Visibility,
        hidden: bool,
    ) -> TokenStream {
        let name = &self.name;
        let arms = self.arms();
        let doc = format!(" A compile-time checked [`{}`] literal.", self.ty);

        return match &self.exported {
            Some(exported) => quote! {
                #[doc(hidden)]
                #[macro_export]
                macro_rules! #exported {
                    #arms
                }

                #[doc = #doc]
                #[doc(inline)]
                #[allow(unused_imports)]
                pub use #exported as #name;
            },
            None => {
                let visibility = match hidden {
                    // The `use` outside has the visibility you declared.
                    true => quote! { pub(crate) },
                    false => visibility.to_token_stream(),
                };
                quote! {
                    #[doc = #doc]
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

    /// The forms of the macro. Generic types have two more: `id!([u8]: 5)` and
    /// `id!(const [u8]: 5)`.
    fn arms(&self) -> TokenStream {
        if let Some(build) = &self.build {
            return self.built_arms(build);
        }
        let ty = &self.path;
        let constructor = &self.constructor;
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

        let plain = match self.defaults {
            true => {
                let it =
                    item(quote! { #ty }, quote! { #ty::#constructor($value) });
                quote! { ($value:expr) => { #it }; }
            }
            false => {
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

        // No expression has a `:` after `[…]`. So `[5, 6][0]` is still an
        // ordinary value.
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

    /// The forms for text. A `const { … }` block in a function is only checked
    /// by `cargo build`. So `port!(…)` does the same check in a `const` item
    /// too, which `cargo check` reports.
    fn built_arms(
        &self,
        build: &Ident,
    ) -> TokenStream {
        let ty = &self.path;
        let constructor = &self.constructor;
        let handle = generated(HANDLE);
        let check = quote! { #ty::#handle.#constructor };
        let build = quote! { #ty::#handle.#build };
        let guard = self.guard_call();
        let failure = self.failure();
        let allow = lint_allows(&[ScopeLint::RedundantPattern]);
        let proof = quote! {
            {
                #allow
                let __proof = match #check($value) {
                    ::core::option::Option::Some(__proof @ _) => __proof,
                    ::core::option::Option::None => #failure,
                };
                __proof
            }
        };
        let value = quote! {
            let __value = #build(const { #proof });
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

    /// The code that calls the check and panics if the value is invalid.
    fn checked(
        &self,
        call: TokenStream,
    ) -> TokenStream {
        let guard = self.guard_call();
        let failure = self.failure();
        let allow = lint_allows(&[ScopeLint::RedundantPattern]);
        // `@ _` makes sure that this is a new variable, even if you have a
        // constant with this name. The `allow` is on the `let`, because an
        // expression can't have one.
        return quote! {
            {
                #allow
                let __value = match #call {
                    ::core::result::Result::Ok(__value @ _) => {
                        #guard
                        __value
                    }
                    ::core::result::Result::Err(_) => #failure,
                };
                __value
            }
        };
    }

    /// The panic for an invalid value. It shows what you wrote:
    /// `Port: literal not in 1..: 0`.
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

/// Stops the build if the macro would have the name of a keyword or of a macro
/// that works everywhere.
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

/// `crate::net::Port` as `$crate::net::Port`, so that it also works in other
/// crates.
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

/// The long name with `lit_path`: `__typekin__port__net__tcp` for
/// `crate::net::tcp::Port`. It only changes if the path does. In rare cases,
/// two types get the same name, for example `a__b!` in the root and `a!` in the
/// module `b`. The compiler then reports that the macro exists twice.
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
    return generated(&format!("__typekin__{}{}", name.unraw(), suffix));
}

/// The number of a type. It is calculated from its name and the place where you
/// declared it, so two types called `Port` have different numbers. The path of
/// the file starts at your crate, so the number is the same on every computer.
pub(crate) fn declaration(ty: &Ident) -> u64 {
    let span = ty.span();
    let start = span.start();
    let file = manifest_relative(&span.file());
    let key = format!("{}:{}:{}:{}", ty, file, start.line, start.column);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    return hash;
}

/// The path of the file, starting at your crate. If that is not possible, the
/// path stays as it is.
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

/// All long names that were used so far, and the types they belong to.
static EXPORTS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Uses a long name. If you use a macro of your own twice, and it declares a
/// `pub` type, both types have the same place and so the same name. That is an
/// error here, because the one of the compiler would be hard to understand.
/// rust-analyzer doesn't know the place, so nothing is checked there.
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
