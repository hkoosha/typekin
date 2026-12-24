//! Hiding: moves a generated type and everything typekin emits for it into
//! a private module and re-exports the public surface at the call site, so
//! the tuple constructor and the value field are unreachable even from the
//! defining module. Every family hides; no configuration turns it off or
//! names the module (ADR 0013).
//!
//! No caller name reaches into the module by import: every path the caller
//! wrote that typekin emits there is anchored where it is emitted
//! ([`Anchor`], [`anchor_path`], [`anchor_type`]). The one glob import,
//! under `cfg(doc)`, serves rustdoc's intra-doc links. Generated names are
//! written `__name`, bindings with `@ _` in refutable patterns, and lose
//! both inside the module unless an identifier written in the attribute or
//! the item takes them: the expansion decides that before it emits
//! ([`Envelope::emission`]), and `zmachinery::quote` writes each name with its
//! final spelling.

use std::cell::{
    Cell,
    RefCell,
};
use std::collections::BTreeSet;

use proc_macro2::{
    Delimiter,
    Group,
    Ident,
    Spacing,
    Span,
    TokenStream,
    TokenTree,
};
use quote::ToTokens;
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned as _;
use syn::visit_mut::VisitMut;
use syn::{
    Attribute,
    Expr,
    ExprPath,
    Fields,
    GenericParam,
    Generics,
    Macro,
    Path,
    PathSegment,
    QSelf,
    Type,
    TypeParamBound,
    TypePath,
    Visibility,
    parse_quote,
};

use crate::zmachinery::carrier::items_name;
use crate::zmachinery::lib::{
    Key,
    Named as _,
};
use crate::zmachinery::lit::LitMacro;
use crate::zmachinery::names::{
    ItemName,
    NameKey,
    Names,
    check_beside,
};
use crate::zmachinery::quote::{
    Emission,
    Readable,
    generated_name,
    quote,
    quote_spanned,
};
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
    snake_case_of,
    spelled,
};
use crate::zmachinery::values::Num;

/// Whether a family's expansion is hidden.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum HideIn {
    /// Hide in `__` + the snake-cased type name: every configuration.
    #[default]
    Default,
    /// No hiding. Disabled: no configuration selects it, since an unhidden
    /// private field is reachable from the defining module, whose code can
    /// then build a value outside the domain; an integer-backed type then does
    /// not own its value field (`integral::cfg::Cfg::owns_value`), so its
    /// generated code trusts no stored value. Kept so typekin's own token
    /// tests can read the unhidden expansion.
    #[cfg_attr(not(test), allow(dead_code))]
    Off,
}

/// The hidden module's name: `__` + the snake-cased type name.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct ModuleName;

impl NameKey for ModuleName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return format!("__{}", snake_case_of(&owner.to_string()));
    }

    fn kept(self) -> bool {
        return true;
    }
}

impl HideIn {
    /// The module to hide `ty` in, or `None` when hiding is off.
    pub(crate) fn module_for(
        &self,
        ty: &Ident,
    ) -> Option<Ident> {
        if *self == Self::Off {
            return None;
        }
        return Some(Names::default().resolve(ty.clone()).get(ModuleName));
    }
}

/// A family configuration that carries `hide_in`.
pub(crate) trait HideCfg {
    fn hide_in(&self) -> &HideIn;
    fn human_readable(&self) -> bool;
    /// The identifiers of the attribute as written that may name the
    /// caller's items.
    fn written(&self) -> &Written;
}

/// Identifiers as written that may name the caller's items: names a
/// released binding must not take ([`Envelope::emission`]). In an
/// attribute, a key (`key = ..`) is typekin's word, and so is the value of
/// a key that takes typekin's words ([`VOCABULARY`]): neither reaches the
/// generated code.
#[derive(Clone, Debug, Default)]
pub(crate) struct Written(BTreeSet<String>);

/// The keys whose values are typekin's words, strings, or numbers.
const VOCABULARY: [Key; 19] = [
    Key::Allow,
    Key::Case,
    Key::Chars,
    Key::Forbid,
    Key::Konst,
    Key::Len,
    Key::Math,
    Key::Message,
    Key::Noun,
    Key::Overlay,
    Key::Prove,
    Key::Repr,
    Key::Round,
    Key::Serde,
    Key::Std,
    Key::Storage,
    Key::UnsafeCode,
    Key::With,
    Key::Without,
];

impl Written {
    /// The attribute's identifiers in what is left of `input`.
    pub(crate) fn of(input: ParseStream) -> Self {
        let mut this = Self::default();
        this.entries(input.cursor().token_stream());
        return this;
    }

    /// `tokens`, a list of `key = value` entries and values.
    fn entries(
        &mut self,
        tokens: TokenStream,
    ) {
        let tokens = tokens.into_iter().collect::<Vec<_>>();
        for entry in tokens.split(|it| is_punct(Some(it), ',')) {
            let [
                TokenTree::Ident(key),
                TokenTree::Punct(eq),
                value @ ..,
            ] = entry
            else {
                self.values(entry);
                continue;
            };
            if eq.as_char() != '=' || eq.spacing() != Spacing::Alone {
                self.values(entry);
                continue;
            }
            match Key::of(&key.to_string()) {
                Some(Key::Domain) => self.paths(value),
                Some(key) if VOCABULARY.contains(&key) => {}
                _ => self.values(value),
            }
        }
    }

    /// The first name of each path in a domain, whose other words are
    /// typekin's: `check` of `self::check(_)`, which the module writes
    /// `super::check`, and `checks` of `checks::odd(_)`.
    fn paths(
        &mut self,
        tokens: &[TokenTree],
    ) {
        for (index, token) in tokens.iter().enumerate() {
            let TokenTree::Ident(ident) = token
            else {
                continue;
            };
            let anchored = index
                .checked_sub(2)
                .is_some_and(|it| is_path_separator(tokens, it))
                && matches!(
                    index.checked_sub(3).map(|it| &tokens[it]),
                    Some(TokenTree::Ident(it)) if it == "self" || it == "super"
                );
            let head = is_path_separator(tokens, index + 1)
                && !index
                    .checked_sub(2)
                    .is_some_and(|it| is_path_separator(tokens, it));
            if anchored || head {
                self.0.insert(ident.to_string());
            }
        }
    }

    /// A value's identifiers but a path's later segments (after `::`),
    /// which no binding meets; a bracketed list holds entries.
    fn values(
        &mut self,
        tokens: &[TokenTree],
    ) {
        for (index, token) in tokens.iter().enumerate() {
            match token {
                TokenTree::Group(group)
                    if group.delimiter() == Delimiter::Bracket =>
                {
                    self.entries(group.stream());
                }
                TokenTree::Group(group) => {
                    self.values(
                        &group.stream().into_iter().collect::<Vec<_>>(),
                    );
                }
                TokenTree::Ident(ident) => {
                    let segment = index
                        .checked_sub(2)
                        .is_some_and(|it| is_path_separator(tokens, it));
                    if !segment {
                        self.0.insert(ident.to_string());
                    }
                }
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
        self.paths(tokens);
    }

    /// Every identifier of `tokens`, at every depth: an item's.
    fn add(
        &mut self,
        tokens: TokenStream,
    ) {
        for token in tokens {
            match token {
                TokenTree::Group(group) => self.add(group.stream()),
                TokenTree::Ident(ident) => {
                    self.0.insert(ident.to_string());
                }
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }
}

/// The names of the standard prelude (`std::prelude::rust_2024`), the one
/// table of them: a caller path starting with one stays bare inside the
/// module, where it resolves as at the call site, while `super::String`
/// does not resolve (E0425).
const PRELUDE: &[&str] = &[
    // `core::marker`
    "Copy",
    "Send",
    "Sized",
    "Sync",
    "Unpin",
    // `core::ops`
    "Drop",
    "Fn",
    "FnMut",
    "FnOnce",
    "AsyncFn",
    "AsyncFnMut",
    "AsyncFnOnce",
    // `core::mem`
    "drop",
    "align_of",
    "align_of_val",
    "size_of",
    "size_of_val",
    // `alloc`
    "Box",
    "String",
    "ToString",
    "Vec",
    "ToOwned",
    // `core::clone`, `core::cmp`, `core::convert`, `core::default`
    "Clone",
    "PartialEq",
    "PartialOrd",
    "Eq",
    "Ord",
    "AsRef",
    "AsMut",
    "Into",
    "From",
    "Default",
    // `core::iter`
    "Iterator",
    "Extend",
    "IntoIterator",
    "DoubleEndedIterator",
    "ExactSizeIterator",
    // `core::option`, `core::result`
    "Option",
    "Some",
    "None",
    "Result",
    "Ok",
    "Err",
    // `rust_2021`
    "TryFrom",
    "TryInto",
    "FromIterator",
    // `rust_2024`
    "Future",
    "IntoFuture",
];

/// The crates every crate names bare: `super::core::…` does not resolve
/// (E0433).
const CRATES: [&str; 3] = [
    "core",
    "alloc",
    "std",
];

/// First segments of a path that is anchored already.
const ANCHORS: [&str; 5] = [
    "crate",
    "self",
    "super",
    "Self",
    "$crate",
];

/// The primitive types besides the numbers (`Num`).
const PRIMITIVES: [&str; 3] = [
    "bool",
    "char",
    "str",
];

/// Rewrites a path the caller wrote for emission inside the hidden module
/// (ADR 0013). A path stays as written where it is anchored (`::`,
/// `crate`, `self`, `super`, `Self`, `$crate`) or names a primitive; it
/// stays bare where its first segment is a name of the standard prelude
/// ([`PRELUDE`]), `core`, `alloc`, or `std`, or one of `bare`, declared in
/// the module: a generic parameter of the item, a node of its embedded
/// tree, the item, or an item exported beside it. Every other path gains
/// `super::`, which reaches the caller's items, its `use` imports, and its
/// glob imports. Generic arguments, qualified selves, bounds, and `where`
/// clauses are rewritten alike; attributes are not. Diagnostics and
/// messages read the path as written.
#[derive(Clone, Debug, Default)]
pub(crate) struct Anchor {
    bare: BTreeSet<String>,
}

thread_local! {
    /// The anchor of the hidden expansion being emitted; `None` where
    /// nothing is hidden.
    static ANCHOR: RefCell<Option<Anchor>> = const { RefCell::new(None) };
}

/// Installs an [`Anchor`] while it lives ([`Envelope`]), restored on drop.
#[must_use]
pub(crate) struct Anchored {
    previous: Option<Anchor>,
}

impl Anchored {
    /// Keeps `name`, an item the module declares, bare from here on.
    fn declare(
        &self,
        name: &Ident,
    ) {
        ANCHOR.with_borrow_mut(|anchor| {
            if let Some(anchor) = anchor {
                anchor.bare.insert(name.to_string());
            }
        });
    }
}

impl Drop for Anchored {
    fn drop(&mut self) {
        ANCHOR.set(self.previous.take());
    }
}

impl Anchor {
    /// Keeps the paths starting with one of `bare` bare.
    pub(crate) fn new(bare: impl IntoIterator<Item = String>) -> Self {
        return Self {
            bare: bare.into_iter().collect(),
        };
    }

    /// `path` as the module names it.
    pub(crate) fn path(
        &self,
        path: &Path,
    ) -> Path {
        let mut path = path.clone();
        Anchoring::new(self).visit_path_mut(&mut path);
        return path;
    }

    /// `ty` as the module names it.
    pub(crate) fn ty(
        &self,
        ty: &Type,
    ) -> Type {
        let mut ty = ty.clone();
        Anchoring::new(self).visit_type_mut(&mut ty);
        return ty;
    }

    /// `bound` as the module names it.
    pub(crate) fn bound(
        &self,
        bound: &TypeParamBound,
    ) -> TypeParamBound {
        let mut bound = bound.clone();
        Anchoring::new(self).visit_type_param_bound_mut(&mut bound);
        return bound;
    }

    /// Rewrites `generics`' bounds, defaults, and `where` clause in place.
    pub(crate) fn generics(
        &self,
        generics: &mut Generics,
    ) {
        Anchoring::new(self).visit_generics_mut(generics);
    }

    /// `expr` as the module names it. A macro call cannot be rewritten: it
    /// is an error at the call.
    pub(crate) fn expr(
        &self,
        expr: &Expr,
    ) -> syn::Result<Expr> {
        let mut expr = expr.clone();
        let mut anchoring = Anchoring::new(self);
        anchoring.visit_expr_mut(&mut expr);
        if let Some(call) = anchoring.call {
            return call.fail(
                "typekin writes this expression in the type's hidden module \
                and cannot anchor the paths inside a macro call; write a \
                constant or an anchored path (`crate::…`, `::…`)",
            );
        }
        return Ok(expr);
    }

    /// Installs the anchor for [`anchor_path`] and [`anchor_type`].
    pub(crate) fn enter(self) -> Anchored {
        return Anchored {
            previous: ANCHOR.replace(Some(self)),
        };
    }

    /// Whether `path` needs `super::` to resolve from the module.
    fn needs_super(
        &self,
        path: &Path,
    ) -> bool {
        if path.leading_colon.is_some() {
            return false;
        }
        let Some(first) = path.segments.first()
        else {
            return false;
        };
        let name = first.ident.to_string();
        let kept = ANCHORS.contains(&name.as_str())
            || PRIMITIVES.contains(&name.as_str())
            || Num::of(&name).is_some()
            || PRELUDE.contains(&name.as_str())
            || CRATES.contains(&name.as_str())
            || self.bare.contains(&name);
        return !kept;
    }
}

/// `path` as the installed anchor writes it ([`Anchor::path`]); as written
/// where none is installed (nothing is hidden).
pub(crate) fn anchor_path(path: &Path) -> Path {
    return ANCHOR.with_borrow(|anchor| {
        return match anchor {
            Some(anchor) => anchor.path(path),
            None => path.clone(),
        };
    });
}

/// `ty` as the installed anchor writes it ([`Anchor::ty`]); as written
/// where none is installed (nothing is hidden).
pub(crate) fn anchor_type(ty: &Type) -> Type {
    return ANCHOR.with_borrow(|anchor| {
        return match anchor {
            Some(anchor) => anchor.ty(ty),
            None => ty.clone(),
        };
    });
}

/// `expr` as the installed anchor writes it ([`Anchor::expr`]), failing at
/// a macro call; as written where none is installed (nothing is hidden).
pub(crate) fn anchor_expr(expr: &Expr) -> syn::Result<Expr> {
    return ANCHOR.with_borrow(|anchor| {
        return match anchor {
            Some(anchor) => anchor.expr(expr),
            None => Ok(expr.clone()),
        };
    });
}

/// The type and const parameters of `generics`, by name: bare in the module.
fn parameter_names(generics: &Generics) -> impl Iterator<Item = String> {
    return generics.params.iter().filter_map(|it| {
        return match it {
            GenericParam::Type(it) => Some(it.ident.to_string()),
            GenericParam::Const(it) => Some(it.ident.to_string()),
            GenericParam::Lifetime(_) => None,
        };
    });
}

/// The visitor [`Anchor`] rewrites with; `call` is the first macro call met.
struct Anchoring<'a> {
    anchor: &'a Anchor,
    call: Option<Span>,
}

impl<'a> Anchoring<'a> {
    fn new(anchor: &'a Anchor) -> Self {
        return Self { anchor, call: None };
    }

    /// Prefixes `super::` where `path` needs it; whether it did.
    fn prefix(
        &self,
        path: &mut Path,
    ) -> bool {
        if !self.anchor.needs_super(path) {
            return false;
        }
        let span = path.segments.first().map_or_else(Span::call_site, |it| {
            return it.ident.span();
        });
        path.segments
            .insert(0, PathSegment::from(Ident::new("super", span)));
        return true;
    }

    /// A path behind an optional qualified self: `<T>::X` names an
    /// associated item, which stays; `<T as Trait>::X` anchors `Trait`.
    fn qualified(
        &mut self,
        qself: Option<&mut QSelf>,
        path: &mut Path,
    ) {
        match qself {
            None => self.visit_path_mut(path),
            Some(qself) => {
                self.visit_type_mut(&mut qself.ty);
                if qself.position > 0 && self.prefix(path) {
                    qself.position += 1;
                }
                syn::visit_mut::visit_path_mut(self, path);
            }
        }
    }
}

impl VisitMut for Anchoring<'_> {
    fn visit_path_mut(
        &mut self,
        path: &mut Path,
    ) {
        self.prefix(path);
        syn::visit_mut::visit_path_mut(self, path);
    }

    fn visit_type_path_mut(
        &mut self,
        it: &mut TypePath,
    ) {
        self.qualified(it.qself.as_mut(), &mut it.path);
    }

    fn visit_expr_path_mut(
        &mut self,
        it: &mut ExprPath,
    ) {
        self.qualified(it.qself.as_mut(), &mut it.path);
    }

    fn visit_macro_mut(
        &mut self,
        it: &mut Macro,
    ) {
        self.call.get_or_insert_with(|| it.span());
    }

    fn visit_attribute_mut(
        &mut self,
        _: &mut Attribute,
    ) {
    }

    fn visit_visibility_mut(
        &mut self,
        _: &mut Visibility,
    ) {
    }
}

fn is_punct(
    token: Option<&TokenTree>,
    char: char,
) -> bool {
    return matches!(token, Some(TokenTree::Punct(it)) if it.as_char() == char);
}

/// `tokens[index]` and the one after it are `::`.
fn is_path_separator(
    tokens: &[TokenTree],
    index: usize,
) -> bool {
    let joint = matches!(
        tokens.get(index),
        Some(TokenTree::Punct(it))
            if it.as_char() == ':' && it.spacing() == Spacing::Joint
    );
    return joint && is_punct(tokens.get(index + 1), ':');
}

/// Re-anchors paths for code that moves one module deeper: `self::x` becomes
/// `super::x` and `super::x` becomes `super::super::x`. Other paths are
/// anchored where they are emitted ([`Anchor`]). String literals are left
/// alone, and so are visibilities (`pub(in …)`): each consumer re-anchors
/// those for where its item lands ([`inner_visibility`]).
pub(crate) fn rewrite_child_paths(tokens: TokenStream) -> TokenStream {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    let mut result = Vec::with_capacity(tokens.len());

    for (index, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Group(group) if restricts_visibility(&tokens, index) => {
                result.push(TokenTree::Group(group.clone()));
            }
            TokenTree::Group(group) => {
                let mut rewritten = Group::new(
                    group.delimiter(),
                    rewrite_child_paths(group.stream()),
                );
                rewritten.set_span(group.span());
                result.push(TokenTree::Group(rewritten));
            }
            TokenTree::Ident(ident)
                if starts_path(&tokens, index)
                    && (*ident == "self" || *ident == "super") =>
            {
                let span = ident.span();
                if *ident == "super" {
                    result.push(TokenTree::Ident(Ident::new("super", span)));
                    result.extend(quote_spanned! { span=> :: });
                }
                result.push(TokenTree::Ident(Ident::new("super", span)));
            }
            other => result.push(other.clone()),
        }
    }

    return result.into_iter().collect();
}

/// `tokens[index]` is a parenthesized group right after `pub`: the
/// restriction of a visibility.
fn restricts_visibility(
    tokens: &[TokenTree],
    index: usize,
) -> bool {
    let parenthesized = matches!(
        tokens.get(index),
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis
    );
    let after_pub = index.checked_sub(1).is_some_and(|before| {
        return matches!(
            tokens.get(before),
            Some(TokenTree::Ident(ident)) if ident == "pub"
        );
    });
    return parenthesized && after_pub;
}

/// `tokens[index]` is followed by `::` and not preceded by `::`.
fn starts_path(
    tokens: &[TokenTree],
    index: usize,
) -> bool {
    let is_colon = |at: Option<&TokenTree>| {
        return matches!(at, Some(TokenTree::Punct(punct)) if punct.as_char() == ':');
    };
    let followed =
        is_colon(tokens.get(index + 1)) && is_colon(tokens.get(index + 2));
    let preceded = index >= 2
        && is_colon(tokens.get(index - 1))
        && is_colon(tokens.get(index - 2));
    return followed && !preceded;
}

/// A field moved one module deeper keeps its reach: restricted visibilities
/// are re-anchored ([`inner_visibility`]), except `pub(self)`, which stays
/// private to the hidden module like an unmarked field.
fn rewrite_field_visibility(fields: &mut Fields) {
    for field in fields.iter_mut() {
        let Visibility::Restricted(restricted) = &field.vis
        else {
            continue;
        };
        if !restricted.path.is_ident("self") {
            field.vis = inner_visibility(&field.vis);
        }
    }
}

/// `#[allow(unused_imports)] #visibility use #module::#name;`
pub(crate) fn reexport(
    visibility: &impl ToTokens,
    module: &Ident,
    name: &Ident,
) -> TokenStream {
    return quote! {
        #[allow(unused_imports)]
        #visibility use #module::#name;
    };
}

/// rustdoc resolves an item's intra-doc links in the module that declares
/// it: whether one of `attrs` may hold one (a `[`, or a `#[doc]` that is
/// no string literal).
fn links<'a>(attrs: impl IntoIterator<Item = &'a Attribute>) -> bool {
    return attrs.into_iter().any(|attr| {
        if !attr.path().is_ident("doc") {
            return false;
        }
        return match &attr.meta {
            syn::Meta::NameValue(it) => match &it.value {
                Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(text),
                    ..
                }) => text.value().contains('['),
                _ => true,
            },
            _ => false,
        };
    });
}

/// Wraps `item` and its generated code `rest` in the private module, with
/// `item` first, and re-exports each `(visibility, name)` at the call site.
/// `links`: rustdoc reads the caller's names in the module, for the item's
/// intra-doc links; builds never do.
fn wrap(
    module: &Ident,
    exports: &[(Visibility, Ident)],
    item: TokenStream,
    rest: TokenStream,
    links: bool,
) -> TokenStream {
    let exports = exports
        .iter()
        .map(|(visibility, export)| reexport(visibility, module, export));
    let docs = links.then(|| {
        return quote! {
            #[cfg(doc)]
            #[allow(unused_imports)]
            use super::*;
        };
    });

    return quote! {
        #[doc(hidden)]
        mod #module {
            #item

            #docs

            #rest
        }

        #(#exports)*
    };
}

/// The annotated item's visibility inside the hidden module: the declared
/// visibility re-anchored one module deeper, so the nominal visibility seen
/// by privacy checks (E0446 on associated types) is unchanged. Private
/// becomes `pub(super)`, `pub(super)` becomes `pub(in super::super)`;
/// `pub` and `pub(crate)` stay.
pub(crate) fn inner_visibility(declared: &Visibility) -> Visibility {
    let Visibility::Restricted(restricted) = declared
    else {
        return match declared {
            Visibility::Inherited => parse_quote! { pub(super) },
            other => other.clone(),
        };
    };

    let path = &restricted.path;
    if path.is_ident("crate") {
        return declared.clone();
    }
    if path.is_ident("self") {
        return parse_quote! { pub(super) };
    }
    if path.is_ident("super") {
        return parse_quote! { pub(in super::super) };
    }
    let path = rewrite_child_paths(quote! { #path });
    return parse_quote! { pub(in #path) };
}

/// An annotated item `hide_in` can move: its name picks the default module and
/// its declared visibility goes on the re-export.
pub(crate) trait Hideable: Parse + ToTokens {
    fn ident(&self) -> &Ident;
    fn visibility_mut(&mut self) -> &mut Visibility;
    fn generics_mut(&mut self) -> &mut Generics;
    /// Its own attributes.
    fn attrs(&self) -> &[Attribute];
    /// Its fields' or variants' attributes.
    fn nested_attributes(&self) -> impl Iterator<Item = &Attribute>;
    /// Re-anchors nested visibilities one module deeper: a struct's fields;
    /// an enum has none.
    fn rewrite_nested_visibility(&mut self);
}

impl Hideable for syn::ItemStruct {
    fn ident(&self) -> &Ident {
        return &self.ident;
    }

    fn visibility_mut(&mut self) -> &mut Visibility {
        return &mut self.vis;
    }

    fn generics_mut(&mut self) -> &mut Generics {
        return &mut self.generics;
    }

    fn attrs(&self) -> &[Attribute] {
        return &self.attrs;
    }

    fn nested_attributes(&self) -> impl Iterator<Item = &Attribute> {
        return self.fields.iter().flat_map(|field| &field.attrs);
    }

    fn rewrite_nested_visibility(&mut self) {
        rewrite_field_visibility(&mut self.fields);
    }
}

impl Hideable for syn::ItemEnum {
    fn ident(&self) -> &Ident {
        return &self.ident;
    }

    fn visibility_mut(&mut self) -> &mut Visibility {
        return &mut self.vis;
    }

    fn generics_mut(&mut self) -> &mut Generics {
        return &mut self.generics;
    }

    fn attrs(&self) -> &[Attribute] {
        return &self.attrs;
    }

    fn nested_attributes(&self) -> impl Iterator<Item = &Attribute> {
        return self.variants.iter().flat_map(|variant| &variant.attrs);
    }

    fn rewrite_nested_visibility(&mut self) {}
}

/// A family's embedded marker tree (`tree = ...`).
pub(crate) trait EmbeddedTree {
    /// The tree's items for an owner declared with `visibility`: `hidden`,
    /// in the owner's module after the item, its nodes re-anchored one
    /// module deeper and its caller paths anchored ([`Anchor`]); else beside
    /// the owner, as written.
    fn embed(
        &self,
        visibility: &Visibility,
        hidden: bool,
    ) -> syn::Result<Embedded>;
}

/// An embedded tree's items, and its nodes with their declared visibility,
/// which a hidden owner re-exports and whose names its caller paths keep
/// bare.
pub(crate) struct Embedded {
    pub(crate) items: TokenStream,
    pub(crate) nodes: Vec<(Visibility, Ident)>,
}

/// How an annotated item and its generated code leave the macro: in place,
/// or moved into the hidden module with re-exports, with the embedded tree
/// after the item. While it lives, a hidden expansion's anchor is installed
/// ([`anchor_path`], [`anchor_type`]).
pub(crate) struct Envelope {
    module: Option<Ident>,
    declared: Visibility,
    /// Re-exported after the item's own name, in order.
    exports: Vec<(Visibility, Ident)>,
    /// The item's own name, its carrier's, then every type-namespace item
    /// exported beside it or declared beside its carrier, for
    /// `check_beside`.
    beside: Vec<ItemName>,
    tree: Option<Embedded>,
    /// The item's, its fields', or its variants' documentation may hold an
    /// intra-doc link ([`links`]).
    links: bool,
    /// The identifiers of the attribute and the item as written.
    written: Written,
    /// The anchor, installed until the module is written; it keeps what
    /// [`Self::export`] adds bare.
    anchored: Option<Anchored>,
    /// Keep the naming policy installed until the re-exports are written.
    _readable: Option<Readable>,
}

impl Envelope {
    /// Hidden: anchors the item's generic bounds and `where` clause, and
    /// installs the anchor for everything emitted before [`Self::finish`],
    /// with the item's generic parameters and the tree's nodes bare.
    pub(crate) fn new(
        cfg: &impl HideCfg,
        item: &mut impl Hideable,
        tree: Option<&impl EmbeddedTree>,
    ) -> syn::Result<Self> {
        let declared = item.visibility_mut().clone();
        let mut written = cfg.written().clone();
        written.add(item.to_token_stream());
        let readable = cfg
            .human_readable()
            .then(|| Readable::enter(written.0.clone()));
        let module = cfg.hide_in().module_for(item.ident());
        let tree = tree
            .map(|tree| tree.embed(&declared, module.is_some()))
            .transpose()?;
        let anchored = module.as_ref().map(|_| {
            let nodes = tree.iter().flat_map(|it| &it.nodes);
            let own = item.ident().to_string();
            let anchor = Anchor::new(
                parameter_names(item.generics_mut())
                    .chain([own])
                    .chain(nodes.map(|(_, it)| it.to_string())),
            );
            anchor.generics(item.generics_mut());
            return anchor.enter();
        });
        let links = links(item.attrs().iter().chain(item.nested_attributes()));
        return Ok(Self {
            module,
            declared,
            exports: Vec::new(),
            beside: vec![
                ItemName::derived(item.ident().clone()),
                // Every family's names table names the carrier so.
                ItemName::derived(Ident::new(
                    &items_name(&item.ident().unraw().to_string()),
                    item.ident().span(),
                )),
            ],
            tree,
            links,
            written,
            anchored,
            _readable: readable,
        });
    }

    /// How the implementation writes generated names, installed before any
    /// is written. Hidden, they are released, since no caller name reaches
    /// the module, except where their names are taken: by an identifier of
    /// the attribute or the item as written (or one written `__name`), its
    /// generic parameters among them, by the item, its carrier, a tree
    /// node, or a type exported beside it so far ([`Self::export`],
    /// [`Self::carrier`]). The names exported later are the derived error
    /// names, which end in `Error` as no generated name does, the text
    /// literal proof, which keeps its `__`, and the literal macro's
    /// ([`Self::lit_definition`]), which lives in the macro namespace,
    /// where no generated name stands. Where nothing is hidden, the code
    /// stands among the caller's names, and they stay reserved.
    pub(crate) fn emission(&self) -> Emission {
        if !self.is_hidden() {
            return Emission::reserve();
        }
        let names = self.written.0.iter().cloned();
        let exports = self.exports.iter().map(|(_, it)| it.to_string());
        let beside = self.beside.iter().map(|it| it.name.to_string());
        let nodes = self.tree.iter().flat_map(|it| &it.nodes);
        let nodes = nodes.map(|(_, it)| it.to_string());
        let mut taken = names.chain(exports).chain(beside).chain(nodes).set();
        let released = taken
            .iter()
            .filter_map(|it| generated_name(it).map(str::to_owned))
            .vec();
        taken.extend(released);
        return Emission::release(taken);
    }

    pub(crate) fn is_hidden(&self) -> bool {
        return self.module.is_some();
    }

    /// The item's visibility as written.
    pub(crate) fn declared(&self) -> &Visibility {
        return &self.declared;
    }

    /// The visibility of an item generated beside the annotated one: the
    /// declared visibility, re-anchored one module deeper when hidden.
    pub(crate) fn beside(&self) -> Visibility {
        return match self.is_hidden() {
            true => inner_visibility(&self.declared),
            false => self.declared.clone(),
        };
    }

    /// Hidden: re-anchors nested visibilities.
    pub(crate) fn prepare(
        &self,
        item: &mut impl Hideable,
    ) {
        if self.is_hidden() {
            item.rewrite_nested_visibility();
        }
    }

    /// Re-exports `item` with `visibility` after the item, failing at the
    /// key where its chosen name clashes beside the type
    /// (`check_beside`).
    pub(crate) fn export(
        &mut self,
        visibility: Visibility,
        item: ItemName,
    ) -> syn::Result<()> {
        check_beside(&self.beside[0].name, &self.beside, &item)?;
        if let Some(anchored) = &self.anchored {
            anchored.declare(&item.name);
        }
        self.exports.push((visibility, item.name.clone()));
        self.beside.push(item);
        return Ok(());
    }

    /// Declares `name`, the carrier of another type the declaration
    /// generates (a bitflag's value type), beside the item, unexported,
    /// failing as [`Self::export`] fails.
    pub(crate) fn carrier(
        &mut self,
        name: Ident,
    ) -> syn::Result<()> {
        let item = ItemName::derived(name);
        check_beside(&self.beside[0].name, &self.beside, &item)?;
        self.beside.push(item);
        return Ok(());
    }

    /// The literal macro's definition, re-exported with the item's
    /// visibility. Its arms expand where the caller's names are: their
    /// bindings stay reserved, and take no name.
    pub(crate) fn lit_definition(
        &mut self,
        lit: &LitMacro,
    ) -> TokenStream {
        let definition = {
            let _body = Emission::reserve();
            lit.definition(&self.declared, self.is_hidden())
        };
        self.exports
            .push((self.declared.clone(), lit.name().clone()));
        return definition;
    }

    /// In place: the attributed item, the tree, then the implementation.
    /// Hidden: the item, re-anchored one module deeper, the tree, and the
    /// implementation in the module, then the re-exports: the item, what
    /// [`Self::export`] added, and the tree's nodes.
    pub(crate) fn finish(
        self,
        attributes: TokenStream,
        mut item: impl Hideable,
        implementation: TokenStream,
    ) -> TokenStream {
        let _outside = Emission::reserve();
        let tree = self.tree.as_ref().map(|it| &it.items);
        let Some(module) = &self.module
        else {
            return quote! {
                #attributes
                #item
                #tree

                #implementation
            };
        };

        *item.visibility_mut() = inner_visibility(&self.declared);
        let mut exports = vec![(self.declared.clone(), item.ident().clone())];
        exports.extend(self.exports);
        exports
            .extend(self.tree.iter().flat_map(|it| it.nodes.iter().cloned()));
        return wrap(
            module,
            &exports,
            quote! { #attributes #item },
            quote! {
                #tree

                #implementation
            },
            self.links,
        );
    }
}

/// Re-parses attribute and item tokens after re-anchoring their paths;
/// visibilities stay as written ([`rewrite_child_paths`]).
pub(crate) fn reparse<A, I>(
    attr: TokenStream,
    item: TokenStream,
    parse_attr: impl FnOnce(TokenStream) -> syn::Result<A>,
) -> syn::Result<(A, I)>
where
    I: Parse,
{
    REWRITTEN.set(true);
    let attr = parse_attr(rewrite_child_paths(attr));
    REWRITTEN.set(false);
    let item = syn::parse2::<I>(rewrite_child_paths(item))?;
    return Ok((attr?, item));
}

thread_local! {
    /// Whether [`reparse`] is parsing an attribute it rewrote.
    static REWRITTEN: Cell<bool> = const { Cell::new(false) };
}

/// `path`, just parsed from the attribute, as the caller spelled it: undoes
/// [`rewrite_child_paths`].
pub(crate) fn as_written(path: &Path) -> String {
    let is_super = |index: usize| {
        return path
            .segments
            .iter()
            .nth(index)
            .is_some_and(|it| it.ident == "super");
    };
    if !REWRITTEN.get() || path.leading_colon.is_some() || !is_super(0) {
        return spelled(path);
    }
    let rest = path.segments.iter().skip(1).map(spelled).vec().join("::");
    return match is_super(1) {
        true => rest,
        false => format!("self::{rest}"),
    };
}
