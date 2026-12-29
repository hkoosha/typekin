//! Moves your type into a private module, so that nobody can make an invalid
//! value (ADR 0013).
//!
//! In Rust, a private field is visible in the whole module. Without this file,
//! `Port(0)` would work in the module that declares `Port`. So typekin writes
//! this:
//!
//! ```text
//! mod __port {
//!     pub(super) struct Port(u16);
//!     // everything else typekin generates
//! }
//! use __port::Port;
//! ```
//!
//! This happens for every type, and there is no setting for it.
//!
//! # Your paths
//!
//! Inside the module, your names mean something else. So every path of yours
//! gets `super::` in front, if it needs it: `checks::odd` becomes
//! `super::checks::odd` ([`Anchor`]). Importing everything with `use super::*`
//! would be simpler, but then your names could get in the way of the generated
//! code.
//!
//! # Generated names
//!
//! Variables in generated code are called `__value`, so that they never clash
//! with yours. Inside the module they can be called `value`, unless you use
//! this name yourself in the attribute or the type ([`Envelope::emission`]).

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
    Item,
    Macro,
    PatIdent,
    Path,
    PathSegment,
    QSelf,
    Type,
    TypeParamBound,
    TypePath,
    Visibility,
    parse_quote,
};
use testable::testable;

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

/// Whether a type is hidden.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum HideIn {
    /// In a module named after the type.
    #[default]
    Default,
    /// Not at all. Only typekin's own tests use this. Other code in the same
    /// module could then make invalid values, so the generated code trusts no
    /// value.
    #[cfg_attr(not(test), allow(dead_code))]
    Off,
}

/// The name of the module: `__port` for `Port`.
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
    /// The module for this type. `None` if it is not hidden.
    #[testable]
    fn module_for(
        &self,
        ty: &Ident,
    ) -> Option<Ident> {
        if *self == Self::Off {
            return None;
        }
        return Some(Names::default().resolve(ty.clone()).get(ModuleName));
    }
}

/// The settings that this file needs. Every kind of type has them.
pub(crate) trait HideCfg {
    /// Whether the type is hidden.
    fn hide_in(&self) -> &HideIn;
    /// Whether `with = human_readable` is set.
    fn human_readable(&self) -> bool;
    /// The names you used in the attribute.
    fn written(&self) -> &Written;
}

/// The names you used in the attribute and in the type. Generated variables
/// can't have the same names. Words of typekin, such as `domain` or `nightly`,
/// don't count, because they are not in the generated code.
#[derive(Clone, Debug, Default)]
pub(crate) struct Written(BTreeSet<String>);

/// The settings whose values are only words of typekin, text or numbers.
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
    /// The names in the attribute.
    pub(crate) fn of(input: ParseStream) -> Self {
        let mut this = Self::default();
        this.entries(input.cursor().token_stream());
        return this;
    }

    /// Reads a list such as `domain = 1..=5, friend = Port`.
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

    /// The names in a domain. Only the start of a path can be yours: `checks`
    /// in `checks::odd(_)`. In `self::check(_)`, it is the name after `self`.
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
            if anchored || starts_path(tokens, index) {
                self.0.insert(ident.to_string());
            }
        }
    }

    /// The names in any other value. After `::`, a name can't clash with a
    /// variable, so it doesn't count.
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

    /// All names in the type.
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

/// Names that work everywhere without an import. They get no `super::`, because
/// `super::String` doesn't exist. If you have your own type with such a name,
/// write `self::Result`.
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

/// Crates that you can use everywhere. They get no `super::` either.
const CRATES: [&str; 3] = [
    "core",
    "alloc",
    "std",
];

/// If a path starts with one of these, it already says where to look.
const ANCHORS: [&str; 5] = [
    "crate",
    "self",
    "super",
    "Self",
    "$crate",
];

/// The primitives that are not numbers.
const PRIMITIVES: [&str; 3] = [
    "bool",
    "char",
    "str",
];

/// Puts `super::` in front of your paths. `bare` are names that exist inside
/// the module and so don't need it, such as your type and its generic
/// parameters.
///
/// Paths inside of other things are changed too, for example in `Vec<Meters>`
/// or in a `where`. Error messages always show what you wrote.
#[derive(Clone, Debug, Default)]
pub(crate) struct Anchor {
    bare: BTreeSet<String>,
}

thread_local! {
    /// The anchor for the type that is generated right now. `None` if it is not
    /// hidden.
    static ANCHOR: RefCell<Option<Anchor>> = const { RefCell::new(None) };
}

/// Keeps [`ANCHOR`] set. When it is dropped, the previous one is back.
#[must_use]
pub(crate) struct Anchored {
    previous: Option<Anchor>,
}

impl Anchored {
    /// This name also exists inside the module.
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
    /// An anchor that leaves these names alone.
    pub(crate) fn new(bare: impl IntoIterator<Item = String>) -> Self {
        return Self {
            bare: bare.into_iter().collect(),
        };
    }

    /// Changes a path.
    pub(crate) fn path(
        &self,
        path: &Path,
    ) -> Path {
        let mut path = path.clone();
        Anchoring::new(self).visit_path_mut(&mut path);
        return path;
    }

    /// Changes a type.
    pub(crate) fn ty(
        &self,
        ty: &Type,
    ) -> Type {
        let mut ty = ty.clone();
        Anchoring::new(self).visit_type_mut(&mut ty);
        return ty;
    }

    /// Changes a bound, such as `Into<Meters>`.
    pub(crate) fn bound(
        &self,
        bound: &TypeParamBound,
    ) -> TypeParamBound {
        let mut bound = bound.clone();
        Anchoring::new(self).visit_type_param_bound_mut(&mut bound);
        return bound;
    }

    /// Changes the generic parameters and the `where`.
    pub(crate) fn generics(
        &self,
        generics: &mut Generics,
    ) {
        Anchoring::new(self).visit_generics_mut(generics);
    }

    /// Changes an expression, such as the value of an enum variant. Two things
    /// are errors:
    ///
    /// - A macro call: the paths inside can't be changed.
    /// - A new name. In `match BASE { OTHER => 1, _ => 2 }`, `OTHER` can be
    ///   your constant or a new variable, and typekin can't tell. If it is a
    ///   constant, it doesn't exist in the module. Rust would then take it as a
    ///   variable, and the value would be wrong.
    pub(crate) fn expr(
        &self,
        expr: &Expr,
    ) -> syn::Result<Expr> {
        let mut expr = expr.clone();
        let mut anchoring = Anchoring::new(self);
        anchoring.visit_expr_mut(&mut expr);
        if let Some((span, message)) = anchoring.refused {
            return span.fail(message);
        }
        return Ok(expr);
    }

    /// Sets this anchor.
    pub(crate) fn enter(self) -> Anchored {
        return Anchored {
            previous: ANCHOR.replace(Some(self)),
        };
    }

    /// Whether the path needs `super::`.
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

/// Changes a path, if the type is hidden.
pub(crate) fn anchor_path(path: &Path) -> Path {
    return ANCHOR.with_borrow(|anchor| {
        return match anchor {
            Some(anchor) => anchor.path(path),
            None => path.clone(),
        };
    });
}

/// Changes a type, if the type is hidden.
pub(crate) fn anchor_type(ty: &Type) -> Type {
    return ANCHOR.with_borrow(|anchor| {
        return match anchor {
            Some(anchor) => anchor.ty(ty),
            None => ty.clone(),
        };
    });
}

/// Changes an expression, if the type is hidden.
pub(crate) fn anchor_expr(expr: &Expr) -> syn::Result<Expr> {
    return ANCHOR.with_borrow(|anchor| {
        return match anchor {
            Some(anchor) => anchor.expr(expr),
            None => Ok(expr.clone()),
        };
    });
}

/// The names of the generic parameters, without lifetimes.
fn parameter_names(generics: &Generics) -> impl Iterator<Item = String> {
    return generics.params.iter().filter_map(|it| {
        return match it {
            GenericParam::Type(it) => Some(it.ident.to_string()),
            GenericParam::Const(it) => Some(it.ident.to_string()),
            GenericParam::Lifetime(_) => None,
        };
    });
}

const MACRO_CALL: &str = "typekin writes this expression in the type's hidden \
    module and cannot anchor the paths inside a macro call; write a constant \
    or an anchored path (`crate::…`, `::…`)";

const OWN_NAME: &str = "typekin writes this expression in the type's hidden \
    module and cannot tell a name declared here from a constant of yours; \
    calculate the value in a constant and write its name";

/// Walks through the code and changes all paths. `refused` is the first thing
/// it can't change, and why.
struct Anchoring<'a> {
    anchor: &'a Anchor,
    refused: Option<(Span, &'static str)>,
}

impl<'a> Anchoring<'a> {
    fn new(anchor: &'a Anchor) -> Self {
        return Self {
            anchor,
            refused: None,
        };
    }

    /// Puts `super::` in front, if needed. Returns whether it did.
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

    /// A path that may have a type in front. In `<T>::Base`, `Base` belongs to
    /// `T` and stays. In `<T as Unit>::Base`, `Unit` must be changed.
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
        self.refused.get_or_insert_with(|| (it.span(), MACRO_CALL));
    }

    fn visit_pat_ident_mut(
        &mut self,
        it: &mut PatIdent,
    ) {
        self.refused.get_or_insert_with(|| (it.span(), OWN_NAME));
    }

    fn visit_item_mut(
        &mut self,
        it: &mut Item,
    ) {
        self.refused.get_or_insert_with(|| (it.span(), OWN_NAME));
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

/// Whether the token is this character.
fn is_punct(
    token: Option<&TokenTree>,
    char: char,
) -> bool {
    return matches!(token, Some(TokenTree::Punct(it)) if it.as_char() == char);
}

/// Whether there is a `::` at this position.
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

/// The code is now one module deeper, so `self::x` becomes `super::x`, and
/// `super::x` becomes `super::super::x`. All other paths are changed later, by
/// [`Anchor`]. `pub(in …)` is changed later too, by [`inner_visibility`].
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

/// Whether this is the `(…)` of a `pub(…)`.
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

/// Whether a path starts here: `checks` in `checks::odd`.
fn starts_path(
    tokens: &[TokenTree],
    index: usize,
) -> bool {
    let followed = is_path_separator(tokens, index + 1);
    let preceded = index
        .checked_sub(2)
        .is_some_and(|it| is_path_separator(tokens, it));
    return followed && !preceded;
}

/// Fields stay as visible as they were. A `pub(self)` field is private, so it
/// needs no change.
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

/// The `use` that makes the type visible where you declared it.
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

/// Whether the documentation may have a link such as ``[`Port`]``. For rustdoc,
/// the module must then see your names. If the text comes from a macro, it is
/// assumed to have one.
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

/// Writes the module and the `use`s. With `links`, rustdoc also gets a
/// `use super::*`. A normal build never does.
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

/// The visibility of the type inside the module, so that it stays as visible as
/// you declared it. Private becomes `pub(super)`, and `pub(super)` becomes
/// `pub(in super::super)`.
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

/// What can be moved into the module: a struct or an enum.
pub(crate) trait Hideable: Parse + ToTokens {
    /// Its name.
    fn ident(&self) -> &Ident;
    /// Its visibility.
    fn visibility_mut(&mut self) -> &mut Visibility;
    /// Its generic parameters.
    fn generics_mut(&mut self) -> &mut Generics;
    /// Its attributes.
    fn attrs(&self) -> &[Attribute];
    /// The attributes of its fields or variants.
    fn nested_attributes(&self) -> impl Iterator<Item = &Attribute>;
    /// Keeps its fields as visible as they were. Variants have no visibility.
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

/// The setting `tree = …`.
pub(crate) trait EmbeddedTree {
    /// Writes the types of the tree. They are in the same module as your type
    /// if `hidden` is set, or else next to it.
    fn embed(
        &self,
        visibility: &Visibility,
        hidden: bool,
    ) -> syn::Result<Embedded>;
}

/// The code of the tree, and the names and visibility of its types.
pub(crate) struct Embedded {
    pub(crate) items: TokenStream,
    pub(crate) nodes: Vec<(Visibility, Ident)>,
}

/// Everything that is needed to move a type into its module. While it exists,
/// [`anchor_path`] and the others change your paths.
pub(crate) struct Envelope {
    /// The module. `None` if the type is not hidden.
    module: Option<Ident>,
    /// The visibility you declared.
    declared: Visibility,
    /// Other names that must be visible outside, such as the error type.
    exports: Vec<(Visibility, Ident)>,
    /// All types that exist next to yours. New ones must not have the same
    /// name.
    beside: Vec<ItemName>,
    /// The tree, if there is one.
    tree: Option<Embedded>,
    /// Whether the documentation may have links.
    links: bool,
    /// The names you used.
    written: Written,
    /// Keeps the anchor set.
    anchored: Option<Anchored>,
    /// Keeps the rules for `human_readable` set.
    _readable: Option<Readable>,
}

impl Envelope {
    /// Prepares everything. From here on, your paths are changed.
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

    /// The rules for generated names. Inside the module, `__value` can become
    /// `value`, except if one of your names, or another type in the module, is
    /// called that. If the type is not hidden, the names keep their `__`.
    ///
    /// Some names are only added later: error types, the proof for text
    /// literals and the macro for literals. They can't clash, because no
    /// generated variable has such a name.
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

    /// Whether the type is hidden.
    pub(crate) fn is_hidden(&self) -> bool {
        return self.module.is_some();
    }

    /// The visibility you declared.
    pub(crate) fn declared(&self) -> &Visibility {
        return &self.declared;
    }

    /// The visibility for other types that are generated.
    pub(crate) fn beside(&self) -> Visibility {
        return match self.is_hidden() {
            true => inner_visibility(&self.declared),
            false => self.declared.clone(),
        };
    }

    /// Adapts the visibility of the fields.
    pub(crate) fn prepare(
        &self,
        item: &mut impl Hideable,
    ) {
        if self.is_hidden() {
            item.rewrite_nested_visibility();
        }
    }

    /// Makes another type visible outside. It is an error if the name is
    /// already used.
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

    /// Adds a name that is used in the module but not visible outside.
    pub(crate) fn carrier(
        &mut self,
        name: Ident,
    ) -> syn::Result<()> {
        let item = ItemName::derived(name);
        check_beside(&self.beside[0].name, &self.beside, &item)?;
        self.beside.push(item);
        return Ok(());
    }

    /// The macro for literals. It is used in your code and not in the module,
    /// so its variables keep their `__`.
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

    /// Writes everything: the module with the type, the tree and all generated
    /// code, and then the `use`s. If the type is not hidden, there is no
    /// module.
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

/// Parses `attr` and `item`; where the family hides, parses them again with
/// `self::`/`super::` paths re-anchored for the private module. Then expands
/// them; an error becomes `compile_error!`.
pub(crate) fn expand_hideable<C, I>(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    parse_attr: impl Fn(TokenStream) -> syn::Result<C>,
    ekran: impl Fn(C, I) -> syn::Result<TokenStream>,
) -> proc_macro::TokenStream
where
    C: HideCfg,
    I: Hideable,
{
    let attr = TokenStream::from(attr);
    let item = TokenStream::from(item);
    let expand = || {
        let cfg = parse_attr(attr.clone())?;
        let parsed = syn::parse2::<I>(item.clone())?;
        let (cfg, item) = match cfg.hide_in().module_for(parsed.ident()) {
            None => (cfg, parsed),
            Some(_) => reparse(attr.clone(), item.clone(), &parse_attr)?,
        };
        return ekran(cfg, item);
    };
    return expand().unwrap_or_else(|it| it.to_compile_error()).into();
}

/// Reads the attribute and the type again, after `self::` and `super::` were
/// changed.
#[testable]
fn reparse<A, I>(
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
    /// Whether the attribute that is read right now was changed.
    static REWRITTEN: Cell<bool> = const { Cell::new(false) };
}

/// The path as you wrote it, for messages. It undoes [`rewrite_child_paths`].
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
