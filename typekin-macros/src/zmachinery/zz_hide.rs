//! Hiding: moves a generated wrapper and everything typekin emits for it into
//! a private module and re-exports the public surface at the call site, so
//! the tuple constructor and the value field are unreachable even from the
//! defining module. Every family hides; no configuration turns it off or
//! names the module (ADR 0013).
//!
//! The module sees the caller's names only where the expansion names them
//! ([`Imports`]): a callback through an expression-local import, items that
//! name caller types through a glob in their `const _` scope, and the whole
//! module only where a declaration beside the item needs it. Generated
//! bindings are written `__name`, with `@ _` in refutable patterns, and
//! lose both where no caller name reaches them: the expansion decides that
//! before it emits ([`Envelope::emission`]), and `zz_quote` writes each
//! binding with its final name (ADR 0001).

use std::collections::BTreeSet;

use proc_macro2::{
    Delimiter,
    Group,
    Ident,
    Spacing,
    TokenStream,
    TokenTree,
};
use quote::ToTokens;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::visit_mut::VisitMut;
use syn::{
    Attribute,
    Expr,
    Fields,
    Path,
    Type,
    TypeMacro,
    Visibility,
    parse_quote,
};

use crate::zmachinery::zz_friend::{
    Friend,
    primitive,
};
use crate::zmachinery::zz_lib::{
    Key,
    Named as _,
    ScopeLint,
    lint_scope,
};
use crate::zmachinery::zz_lit::LitMacro;
use crate::zmachinery::zz_names::{
    ItemName,
    NameKey,
    Names,
    check_beside,
};
use crate::zmachinery::zz_quote::{
    Emission,
    Readable,
    quote,
    quote_spanned,
    releasing,
    reserved,
};
use crate::zmachinery::zz_runner::{
    ToCollection,
    snake_case_of,
};

/// Whether a family's expansion is hidden.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum HideIn {
    /// Hide in `__` + the snake-cased type name: every configuration.
    #[default]
    Default,
    /// No hiding. Disabled: no configuration selects it, since an unhidden
    /// private field is reachable from the defining module, whose code can
    /// then build a value outside the domain; an integral wrapper then does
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
const VOCABULARY: [Key; 20] = [
    Key::Allow,
    Key::Case,
    Key::Chars,
    Key::Domain,
    Key::Forbid,
    Key::Konst,
    Key::Len,
    Key::Math,
    Key::Message,
    Key::Noun,
    Key::Profile,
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
            let vocabulary = Key::of(&key.to_string())
                .is_some_and(|key| VOCABULARY.contains(&key));
            if !vocabulary {
                self.values(value);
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

/// How far the caller's names reach into the hidden module, ordered: an
/// expansion takes the greatest any of its parts needs. `None`: only
/// expression-local imports ([`callback`]), so generated bindings meet no
/// caller name. `Block`: the `const _` scope of the generated impls holds a
/// glob import ([`Imports::scope`]). `Module`: the module itself does, for a
/// declaration beside the item that names a caller type, a generic item's
/// bounds, or documentation that may link to the caller's items.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Imports {
    #[default]
    None,
    Block,
    Module,
}

impl Imports {
    /// What `path`, emitted as written, needs ([`Callers::path`]).
    pub(crate) fn path(path: &Path) -> Self {
        return Callers::path(path).imports;
    }

    /// What `ty`, emitted as written, needs ([`Callers::ty`]).
    pub(crate) fn ty(ty: &Type) -> Self {
        return Callers::ty(ty).imports;
    }

    /// What a friend's source, `via` type, and conversion need
    /// ([`Callers::friend`]).
    pub(crate) fn friend(friend: &Friend) -> Self {
        return Callers::friend(friend).imports;
    }

    /// rustdoc resolves an item's intra-doc links in the module that
    /// declares it: `Module` where a doc comment may hold one (a `[`, or a
    /// `#[doc]` that is no string literal).
    fn docs<'a>(attrs: impl IntoIterator<Item = &'a Attribute>) -> Self {
        let links = attrs.into_iter().any(|attr| {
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
        return match links {
            true => Self::Module,
            false => Self::None,
        };
    }

    /// `items`, written by `emit`, in a `const _` scope under `lints`, with
    /// a glob import of the caller's names at `Block`, beside which `emit`
    /// writes every binding reserved.
    pub(crate) fn scope<E>(
        self,
        lints: &[ScopeLint],
        emit: impl FnOnce() -> Result<TokenStream, E>,
    ) -> Result<TokenStream, E> {
        if self != Self::Block {
            return Ok(lint_scope(lints, emit()?));
        }
        let items = {
            let _reserve = Emission::reserve();
            emit()?
        };
        return Ok(lint_scope(lints, quote! { #GLOB #items }));
    }
}

/// The glob import of the caller's names, as typekin writes it in a block.
/// The code beside it keeps its bindings reserved.
const GLOB: Glob = Glob;

struct Glob;

impl ToTokens for Glob {
    fn to_tokens(
        &self,
        tokens: &mut TokenStream,
    ) {
        tokens.extend(quote! {
            #[allow(unused_imports)]
            use super::*;
        });
    }
}

/// How far the caller's names a configuration's paths and types need reach
/// ([`Imports`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Callers {
    imports: Imports,
}

impl Callers {
    /// What `path`, emitted as written, needs: nothing where it is
    /// anchored (`::`, `crate`, `self`, `super`, `Self`, `$crate`) or names
    /// a primitive, and neither do its generic arguments; else `Block`.
    pub(crate) fn path(path: &Path) -> Self {
        let mut callers = Self::default();
        callers.visit_path_mut(&mut path.clone());
        return callers;
    }

    /// What `ty`, emitted as written, needs: its paths ([`Self::path`]);
    /// a macro or a non-literal length needs `Block`.
    pub(crate) fn ty(ty: &Type) -> Self {
        let mut callers = Self::default();
        callers.visit_type_mut(&mut ty.clone());
        return callers;
    }

    /// What a friend's source, `via` type, and conversion need. `Self`
    /// and primitives need nothing.
    pub(crate) fn friend(friend: &Friend) -> Self {
        let mut callers = match primitive(friend.ty.path()) {
            Some(_) => Self::default(),
            None => Self::path(friend.ty.path()),
        };
        if let Some(via) = &friend.via {
            callers.add(Self::path(via));
        }
        if let Some(conversion) = &friend.conv {
            callers.add(Self::path(conversion));
        }
        return callers;
    }

    /// How far the names reach.
    pub(crate) fn imports(&self) -> Imports {
        return self.imports;
    }

    /// What `self` or `other` needs.
    pub(crate) fn add(
        &mut self,
        other: Self,
    ) {
        self.imports = self.imports.max(other.imports);
    }

    fn opaque(&mut self) {
        self.imports = Imports::Block;
    }
}

impl VisitMut for Callers {
    fn visit_path_mut(
        &mut self,
        path: &mut Path,
    ) {
        let anchored = path.leading_colon.is_some()
            || path.segments.first().is_some_and(|it| {
                return [
                    "crate",
                    "self",
                    "super",
                    "Self",
                    "$crate",
                ]
                .iter()
                .any(|anchor| it.ident == anchor);
            })
            || primitive(path).is_some()
            || path.get_ident().is_some_and(|it| {
                return [
                    "bool",
                    "char",
                    "str",
                ]
                .iter()
                .any(|ty| it == ty);
            });
        if !anchored {
            self.imports = self.imports.max(Imports::Block);
        }
        syn::visit_mut::visit_path_mut(self, path);
    }

    fn visit_expr_mut(
        &mut self,
        expr: &mut Expr,
    ) {
        if !matches!(expr, Expr::Lit(_)) {
            self.opaque();
        }
    }

    fn visit_type_macro_mut(
        &mut self,
        _: &mut TypeMacro,
    ) {
        self.opaque();
    }
}

/// A caller's callback, resolved where its configuration was written: an
/// expression-local glob import (`{ use super::*; check }`) wins over every
/// generated name around the call, so the call's arguments keep their own.
/// An anchored path, and a typekin item (`__`), stand as written.
pub(crate) fn callback(path: &Path) -> TokenStream {
    let generated = path
        .segments
        .first()
        .is_some_and(|it| it.ident.to_string().starts_with("__"));
    if generated || Imports::path(path) == Imports::None {
        return quote! { #path };
    }
    return quote! { ({ #GLOB #path }) };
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
/// `super::x` and `super::x` becomes `super::super::x`. Other paths resolve
/// through the module's `use super::*`. String literals are left alone, and
/// so are visibilities (`pub(in …)`): each consumer re-anchors those for
/// where its item lands ([`inner_visibility`]).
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

/// Wraps `item` and its generated code `rest` in the private module, with
/// `item` first, and re-exports each `(visibility, name)` at the call site.
fn wrap(
    module: &Ident,
    exports: &[(Visibility, Ident)],
    item: TokenStream,
    rest: TokenStream,
    imports: Imports,
) -> TokenStream {
    let exports = exports
        .iter()
        .map(|(visibility, export)| reexport(visibility, module, export));
    let glob = (imports == Imports::Module).then_some(GLOB);

    return quote! {
        #[doc(hidden)]
        mod #module {
            #item

            #glob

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
    /// The tree's nodes for `owner`, declared with `visibility`.
    /// `anchored`: the tree's paths were already re-anchored one module
    /// deeper, as `hide_in` does.
    fn embed(
        &self,
        owner: &Ident,
        visibility: &Visibility,
        anchored: bool,
    ) -> syn::Result<TokenStream>;
}

/// How an annotated item and its generated code leave the macro: in place,
/// or moved into the `hide_in` module with re-exports, followed by the
/// embedded tree.
pub(crate) struct Envelope {
    module: Option<Ident>,
    declared: Visibility,
    /// Re-exported after the item's own name, in order.
    exports: Vec<(Visibility, Ident)>,
    /// The item's own name, then every type-namespace item exported beside
    /// it, for `check_beside`.
    beside: Vec<ItemName>,
    tree: Option<TokenStream>,
    /// How far the caller's names reach into the module; `Module` where
    /// nothing is hidden, since the code then stands among them.
    imports: Imports,
    /// The identifiers of the attribute and the item as written.
    written: Written,
    /// Keep the naming policy installed until the re-exports are written.
    _readable: Option<Readable>,
}

impl Envelope {
    pub(crate) fn new(
        cfg: &impl HideCfg,
        item: &impl Hideable,
        declared: &Visibility,
    ) -> Self {
        let mut written = cfg.written().clone();
        written.add(item.to_token_stream());
        let readable = cfg
            .human_readable()
            .then(|| Readable::enter(written.0.clone()));
        let module = cfg.hide_in().module_for(item.ident());
        let imports = match module {
            Some(_) => Imports::docs(
                item.attrs().iter().chain(item.nested_attributes()),
            ),
            None => Imports::Module,
        };
        return Self {
            module,
            declared: declared.clone(),
            exports: Vec::new(),
            beside: vec![ItemName::derived(item.ident().clone())],
            tree: None,
            imports,
            written,
            _readable: readable,
        };
    }

    /// How the implementation writes generated bindings, installed while it
    /// is emitted, once the caller's names are settled ([`Self::callers`],
    /// [`Self::imports`]). Where no caller name reaches the module (`None`,
    /// `Block`), bindings are released, except where their names are
    /// taken: by an identifier of the attribute or the item as written (or
    /// one written `__name`), by the item, or by a name exported beside it
    /// so far ([`Self::export`], [`Self::lit_definition`]); the names
    /// exported later are the derived error, parse error, and value names,
    /// which no binding takes. Where the module imports the caller's names
    /// (`Module`), and where nothing is hidden, they stay reserved.
    pub(crate) fn emission(&self) -> Emission {
        if !self.is_hidden() || self.imports == Imports::Module {
            return Emission::reserve();
        }
        let names = self.written.0.iter();
        let exports = self.exports.iter().map(|(_, it)| it.to_string());
        let beside = self.beside.iter().map(|it| it.name.to_string());
        let mut taken = names.cloned().chain(exports).chain(beside).set();
        let released = taken
            .iter()
            .filter_map(|it| reserved(it).map(str::to_owned))
            .vec();
        taken.extend(released);
        return Emission::release(taken);
    }

    /// Lets the caller's names reach as far as `imports` says, at least.
    pub(crate) fn imports(
        &mut self,
        imports: Imports,
    ) {
        self.imports = self.imports.max(imports);
    }

    /// Lets the caller's names `callers` reach into the module.
    pub(crate) fn callers(
        &mut self,
        callers: Callers,
    ) {
        self.imports = self.imports.max(callers.imports);
    }

    /// The items `emit` writes in a `const _` scope under `lints`
    /// ([`Imports::scope`]).
    pub(crate) fn scope(
        &self,
        lints: &[ScopeLint],
        emit: impl FnOnce() -> syn::Result<TokenStream>,
    ) -> syn::Result<TokenStream> {
        return self.imports.scope(lints, emit);
    }

    /// What `write` writes for a scope ([`Self::scope`]) before the scope
    /// is written, under each setting the scope is written under: bitflag's
    /// and packed's own items, written before their integral core takes
    /// the configuration they read.
    pub(crate) fn prewrite<T>(
        &self,
        write: impl Fn() -> T,
    ) -> Prewritten<T> {
        let reserved = (self.imports == Imports::Block).then(|| {
            let _reserve = Emission::reserve();
            return write();
        });
        return Prewritten {
            reserved,
            current: write(),
        };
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

    /// Hidden: re-anchors nested visibilities. Always: expands the embedded
    /// tree.
    pub(crate) fn prepare(
        &mut self,
        item: &mut impl Hideable,
        tree: Option<&impl EmbeddedTree>,
    ) -> syn::Result<()> {
        if self.is_hidden() {
            item.rewrite_nested_visibility();
        }
        let anchored = self.is_hidden();
        self.tree = tree
            .map(|tree| tree.embed(item.ident(), &self.declared, anchored))
            .transpose()?;
        return Ok(());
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
        self.exports.push((visibility, item.name.clone()));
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
    /// Hidden: the item, re-anchored one module deeper, and the
    /// implementation in the module, then the re-exports and the tree.
    pub(crate) fn finish(
        self,
        attributes: TokenStream,
        mut item: impl Hideable,
        implementation: TokenStream,
    ) -> TokenStream {
        let _outside = Emission::reserve();
        let tree = &self.tree;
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
        let wrapped = wrap(
            module,
            &exports,
            quote! { #attributes #item },
            implementation,
            self.imports,
        );
        return quote! {
            #wrapped
            #tree
        };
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
    let attr = parse_attr(rewrite_child_paths(attr))?;
    let item = syn::parse2::<I>(rewrite_child_paths(item))?;
    return Ok((attr, item));
}

/// Code written ahead for a scope ([`Envelope::prewrite`]): with reserved
/// bindings where the scope holds the glob import, and under the
/// expansion's setting.
pub(crate) struct Prewritten<T> {
    reserved: Option<T>,
    current: T,
}

impl<T> Prewritten<T> {
    /// The code as the setting in force writes it.
    pub(crate) fn get(&self) -> &T {
        return match (&self.reserved, releasing()) {
            (Some(reserved), false) => reserved,
            _ => &self.current,
        };
    }
}
