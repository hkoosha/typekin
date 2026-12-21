use std::collections::BTreeSet;
use std::fmt::{
    Debug,
    Formatter,
};

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::ToTokens;
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned as _;
use syn::{
    Item,
    Token,
    Type,
};

use crate::zmachinery::zz_flags::{
    Flag,
    FlagRow,
    FlagSettings,
};
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
    VIA_TARGET,
};
use crate::zmachinery::zz_hide::{
    Anchor,
    inner_visibility,
    rewrite_child_paths,
};
use crate::zmachinery::zz_lib::{
    Key,
    Named as _,
    PathIdentity,
    one_or_list,
};
use crate::zmachinery::zz_names::{
    ItemName,
    NameKey,
    Names,
    ResolvedNames,
    check_beside,
};
use crate::zmachinery::zz_quote::{
    Readable,
    quote,
    quote_into,
    quote_spanned,
};
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::{
    zz_lib as zz,
    zz_runner,
};

/// A name the `friends` macro generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum FriendsName {
    /// `Seal` unless `seal` names one; `{Item}Seal` beside the item.
    Seal,
    /// The `Make` capability's trait: `Make`; `{Item}Make` beside the item.
    Make,
    /// `to_{snake}` of the relation's last path segment, or `convert`,
    /// unless `conversion` names one.
    Conversion,
    /// `of`, the constructor.
    Of,
}

/// What the `friends` defaults derive from.
pub(crate) struct FriendsOwner {
    /// The relation's last path segment.
    relation: Option<Ident>,
    /// The item, under `scope = self`: the protocol's traits sit beside
    /// it, so two protocols in one module must not share their names.
    beside: Option<Ident>,
}

impl FriendsOwner {
    /// `name`, prefixed by the item's name beside the item.
    fn traits(
        &self,
        name: &str,
    ) -> String {
        return match &self.beside {
            Some(item) => format!("{}{name}", item.unraw()),
            None => name.to_string(),
        };
    }
}

impl NameKey for FriendsName {
    type Owner = FriendsOwner;

    fn default_name(
        self,
        owner: &FriendsOwner,
    ) -> String {
        return match self {
            Self::Seal => owner.traits("Seal"),
            Self::Make => owner.traits(Capability::Make.name()),
            Self::Of => "of".to_string(),
            Self::Conversion => owner.relation.as_ref().map_or_else(
                || "convert".to_string(),
                |relation| {
                    format!(
                        "to_{}",
                        zz_runner::snake_case_of(&relation.to_string())
                    )
                },
            ),
        };
    }
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum FriendsFlag {
    HumanReadable,
}

impl Flag for FriendsFlag {
    const ROWS: &'static [FlagRow<Self>] =
        &[FlagRow::off(Self::HumanReadable, "human_readable")];

    fn index(self) -> u32 {
        return self as u32;
    }
}

const _: () = assert!(FriendsFlag::ROWS[0].flag as usize == 0);

pub(crate) struct Cfg {
    relation: Option<Type>,
    value: Option<Type>,
    /// `seal` and `conversion`.
    names: Names<FriendsName>,
    scope: Option<Scope>,
    settings: FlagSettings<FriendsFlag>,
    /// One entry per source: repeated declarations name one conversion.
    friends: BTreeSet<Friend>,
}

/// A `friend` entry and where it starts, for the diagnostics of a repeated
/// source.
struct Declared {
    friend: Friend,
    span: Span,
}

/// `scope = [visibility] name`: the module the protocol's items go into.
struct ModuleCfg {
    visibility: syn::Visibility,
    name: Ident,
}

impl Parse for ModuleCfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let visibility = input.parse()?;
        let name = input.parse()?;

        return Ok(Self { visibility, name });
    }
}

/// Where the protocol's items go: `self` (beside the item), `_` (an
/// anonymous `const` scope) or a module, which names the item's module's
/// items through anchored paths ([`anchored`]).
enum Scope {
    Self_,
    Const,
    Module(ModuleCfg),
}

impl Scope {
    fn module(&self) -> Option<&ModuleCfg> {
        return match self {
            Self::Module(module) => Some(module),
            Self::Self_ | Self::Const => None,
        };
    }

    fn wrap(
        &self,
        items: TokenStream,
    ) -> TokenStream {
        return match self {
            Self::Self_ => items,
            Self::Const => zz::lint_scope(&[], items),
            Self::Module(module) => {
                let visibility = &module.visibility;
                let name = &module.name;

                quote! {
                    #visibility mod #name {
                        #items
                    }
                }
            }
        };
    }
}

impl Parse for Scope {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(Token![self]) {
            let _: Token![self] = input.parse()?;
            return Ok(Self::Self_);
        }
        if input.peek(Token![_]) {
            let _: Token![_] = input.parse()?;
            return Ok(Self::Const);
        }

        return Ok(Self::Module(input.parse()?));
    }
}

impl Parse for Declared {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let friend = input.parse::<Friend>()?;
        if let Some(marker) = &friend.typekin {
            return marker.fail(
                "`typekin` friends need an integer, float, or text target",
            );
        }
        if let Some(via) = &friend.via {
            return via.fail(VIA_TARGET);
        }

        return Ok(Self { friend, span });
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f.debug_struct("FriendsCfg").finish_non_exhaustive();
    }
}

impl Cfg {
    /// The generated names; the defaults derive from the relation's last
    /// path segment and, beside the item, from the item's name.
    fn resolved_names(
        &self,
        target: &Ident,
        scope: &Scope,
    ) -> ResolvedNames<FriendsName> {
        let relation = match self.relation.as_ref().map(zz::peeled) {
            Some(Type::Path(path)) if path.qself.is_none() => path
                .path
                .segments
                .last()
                .map(|segment| segment.ident.clone()),
            _ => None,
        };
        let beside = match scope {
            Scope::Self_ => Some(target.clone()),
            Scope::Const | Scope::Module(_) => None,
        };
        let owner = FriendsOwner { relation, beside };
        return self.names.clone().resolve(owner);
    }

    /// Every capability trait the protocol declares; the constructor
    /// always adds `Make`.
    fn capabilities(&self) -> BTreeSet<Ident> {
        let mut capabilities: BTreeSet<Ident> = self
            .friends
            .iter()
            .flat_map(|friend| friend.capabilities.iter().cloned())
            .collect();
        capabilities.insert(Capability::Make.ident());

        return capabilities;
    }

    /// Adds a `friend` entry. A repeated source merges into its first
    /// entry when it names the same conversion and other capabilities:
    /// every entry grants `Make`, so two conversions would compete for it.
    fn declare(
        &mut self,
        declared: Declared,
    ) -> syn::Result<()> {
        let Declared { friend, span } = declared;
        let friend = match self.friends.take(&friend) {
            Some(mut existing) => {
                let conversion = |it: &Friend| {
                    return it.conv.clone().map(PathIdentity::new);
                };
                if conversion(&existing) != conversion(&friend) {
                    return span.fail(
                        "a source declared again must name the same \
                        conversion",
                    );
                }
                if !existing.capabilities.is_disjoint(&friend.capabilities) {
                    return span
                        .fail("friend capabilities overlap for a source type");
                }

                existing.capabilities.extend(friend.capabilities);
                existing
            }
            None => friend,
        };

        self.friends.insert(friend);
        return Ok(());
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            relation: None,
            value: None,
            names: Names::default(),
            scope: None,
            settings: FlagSettings::default(),
            friends: BTreeSet::new(),
        };

        zz::parse_inner(input, zz::Site::Root, |attr, stream| {
            match attr {
                Key::Relation => this.relation = Some(stream.parse()?),
                Key::Value => this.value = Some(stream.parse()?),
                Key::Seal => {
                    this.names.choose(FriendsName::Seal, stream.parse()?);
                }
                Key::Conversion => {
                    this.names.choose(FriendsName::Conversion, stream.parse()?);
                }
                Key::Scope => this.scope = Some(stream.parse()?),
                Key::With => this.settings.parse(stream, true)?,
                Key::Without => this.settings.parse(stream, false)?,
                Key::Friend => {
                    for declared in one_or_list(stream)? {
                        this.declare(declared)?;
                    }
                }
                _ => return Ok(false),
            };

            return Ok(true);
        })?;

        return Ok(this);
    }
}

/// The relation, value and target as the protocol's items name them.
struct FriendshipTypes {
    relation: TokenStream,
    value: TokenStream,
    /// The relation as the value: itself, or through `Into` when `value`
    /// names another type, spanned at `value` for rustc's error.
    relation_value: TokenStream,
    target: TokenStream,
    /// The items sit in a module one level below the item: written types
    /// and paths are re-anchored ([`anchored`]).
    in_module: bool,
}

impl FriendshipTypes {
    fn new(
        cfg: &Cfg,
        target: &Ident,
        in_module: bool,
    ) -> Self {
        let relation = anchored(
            cfg.relation.as_ref().expect("friendship relation is empty"),
            in_module,
            Anchor::ty,
        );
        let (value, relation_value) = match &cfg.value {
            Some(written) => {
                let value = anchored(written, in_module, Anchor::ty);
                let relation_value = quote_spanned! {written.span()=>
                    ::core::convert::Into::<#value>::into(self)
                };
                (value, relation_value)
            }
            None => (relation.clone(), quote! { self }),
        };
        let target = match in_module {
            true => quote! { super::#target },
            false => quote! { #target },
        };

        return Self {
            relation,
            value,
            relation_value,
            target,
            in_module,
        };
    }
}

pub(crate) fn ekran(
    mut friendship: Cfg,
    item: Item,
) -> syn::Result<TokenStream> {
    let (target, visibility) = zz::get_concrete_type(&item)?;
    let target = target.clone();
    let scope = friendship.scope.take().unwrap_or(Scope::Const);
    // A module scope moves `of` one level deeper; it keeps the item's reach.
    let visibility = match scope.module() {
        Some(_) => inner_visibility(visibility),
        None => visibility.clone(),
    };

    if friendship.relation.is_none() {
        return item.fail("missing required argument: `relation`");
    }

    // `of` takes every friend, so each one is `Make`.
    friendship.friends = friendship
        .friends
        .into_iter()
        .map(|mut friend| {
            friend.capabilities.insert(Capability::Make.ident());
            return friend;
        })
        .collect();

    for friend in &friendship.friends {
        if friend.conv.is_none() {
            return item.fail(
                "concrete friendship requires `conversion(Type) -> Capabilities`",
            );
        }
    }

    let names = friendship.resolved_names(&target, &scope);
    check_seal(&friendship, &names, &target, &scope)?;
    let _readable = friendship
        .settings
        .flag(FriendsFlag::HumanReadable)
        .filter(|(on, _)| *on)
        .map(|_| {
            Readable::enter(BTreeSet::from([
                target.to_string(),
                names.get(FriendsName::Seal).to_string(),
                names.get(FriendsName::Make).to_string(),
            ]))
        });
    let types =
        FriendshipTypes::new(&friendship, &target, scope.module().is_some());
    let constructor = emit_constructor(&names, &types, &visibility);
    let protocol =
        emit_friendship(&friendship, &names, &types, constructor, &scope);

    return Ok(quote! {
        #item

        #protocol
    });
}

/// Fails at `seal` where its name clashes with a capability trait the
/// protocol declares or, beside the item (`scope = self`), with the item.
fn check_seal(
    cfg: &Cfg,
    names: &ResolvedNames<FriendsName>,
    target: &Ident,
    scope: &Scope,
) -> syn::Result<()> {
    let mut earlier = cfg
        .capabilities()
        .iter()
        .map(|it| ItemName::derived(capability_trait(names, it)))
        .collect::<Vec<_>>();
    if matches!(scope, Scope::Self_) {
        earlier.push(ItemName::derived(target.clone()));
    }
    return check_beside(target, &earlier, &names.item(FriendsName::Seal));
}

/// The relation's own `Make` impl and `of`, which builds the target through
/// `Self::of_parts` from any `Make` friend.
fn emit_constructor(
    names: &ResolvedNames<FriendsName>,
    types: &FriendshipTypes,
    visibility: &syn::Visibility,
) -> TokenStream {
    let FriendshipTypes {
        relation,
        value,
        relation_value,
        target,
        ..
    } = types;
    let of = names.get(FriendsName::Of);
    let seal = names.get(FriendsName::Seal);
    let conversion = names.get(FriendsName::Conversion);
    let make = names.get(FriendsName::Make);

    return quote! {
        impl #target {
            #[allow(private_bounds)]
            #[inline(always)]
            #visibility fn #of<__T>(__it: __T) -> Self
            where
                __T: #make + #seal,
            {
                return Self::of_parts(<__T as #make>::#conversion(__it));
            }
        }

        impl #seal for #relation {}

        impl #make for #relation {
            #[inline(always)]
            fn #conversion(self) -> #value {
                return #relation_value;
            }
        }
    };
}

/// The trait of a capability: `Make` through the names table, every other
/// capability as written.
fn capability_trait(
    names: &ResolvedNames<FriendsName>,
    capability: &Ident,
) -> Ident {
    return match Capability::of(capability) {
        Some(Capability::Make) => names.get(FriendsName::Make),
        _ => capability.clone(),
    };
}

fn emit_friendship(
    cfg: &Cfg,
    names: &ResolvedNames<FriendsName>,
    types: &FriendshipTypes,
    constructor: TokenStream,
    scope: &Scope,
) -> TokenStream {
    let seal = names.get(FriendsName::Seal);
    let conversion = names.get(FriendsName::Conversion);
    let value = &types.value;
    let trait_visibility = match types.in_module {
        true => quote! { pub(super) },
        false => TokenStream::new(),
    };

    let mut items = quote! {
        #trait_visibility trait #seal {}
    };
    for capability in cfg.capabilities() {
        let capability = capability_trait(names, &capability);
        quote_into! { &mut items =>
            #[allow(unused, dead_code)]
            #trait_visibility trait #capability: #seal {
                fn #conversion(self) -> #value;
            }
        };
    }
    for friend in &cfg.friends {
        emit_friend(names, friend, &seal, &conversion, types, &mut items);
    }
    items.extend(constructor);

    return scope.wrap(items);
}

fn emit_friend(
    names: &ResolvedNames<FriendsName>,
    friend: &Friend,
    seal: &Ident,
    conversion: &Ident,
    types: &FriendshipTypes,
    out: &mut TokenStream,
) {
    let ty = match friend.ty.path().is_ident("Self") {
        true => types.target.clone(),
        false => anchored(friend.ty.path(), types.in_module, Anchor::path),
    };
    let value = &types.value;
    let callback = anchored(
        friend.conv.as_ref().expect("friend conversion missing"),
        types.in_module,
        Anchor::path,
    );

    quote_into! { out => impl #seal for #ty {} };
    for capability in &friend.capabilities {
        let capability = capability_trait(names, capability);
        quote_into! { out =>
            impl #capability for #ty {
                #[inline(always)]
                fn #conversion(self) -> #value {
                    return #callback(self);
                }
            }
        };
    }
}

/// `written`, a type or path written in the item's module, as the
/// protocol's items name it: inside a module, a leading `self::` or
/// `super::` gains one level ([`rewrite_child_paths`]), and every other path
/// is anchored ([`Anchor`]).
fn anchored<T: Parse + ToTokens>(
    written: &T,
    in_module: bool,
    anchor: impl FnOnce(&Anchor, &T) -> T,
) -> TokenStream {
    if !in_module {
        return written.to_token_stream();
    }
    let rewritten = syn::parse2(rewrite_child_paths(written.to_token_stream()))
        .expect("re-anchored paths parse again");
    return anchor(&Anchor::default(), &rewritten).to_token_stream();
}
