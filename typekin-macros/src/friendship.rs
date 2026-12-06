use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::{
    Debug,
    Formatter,
};

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    ToTokens,
    quote,
};
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::{
    Item,
    Path,
    Token,
    Type,
};

use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
    VIA_TARGET,
    parse_capabilities,
};
use crate::zmachinery::zz_hide::{
    inner_visibility,
    rewrite_child_paths,
};
use crate::zmachinery::zz_lib::{
    Key,
    PathIdentity,
    one_or_list,
};
use crate::zmachinery::zz_names::{
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::{
    zz_lib as zz,
    zz_runner,
};

/// A name the `friends` macro generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum FriendsName {
    /// `Seal` unless `seal` names one.
    Seal,
    /// `to_{snake}` of the relation's last path segment, or `convert`,
    /// unless `conversion` names one.
    Conversion,
    /// `of`, the constructor.
    Of,
}

impl NameKey for FriendsName {
    /// The relation's last path segment.
    type Owner = Option<Ident>;

    fn default_name(
        self,
        relation: &Option<Ident>,
    ) -> String {
        return match self {
            Self::Seal => "Seal".to_string(),
            Self::Of => "of".to_string(),
            Self::Conversion => relation.as_ref().map_or_else(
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

pub(crate) struct Cfg {
    relation: Option<Type>,
    value: Option<Type>,
    /// `seal` and `conversion`.
    names: Names<FriendsName>,
    scope: Option<Scope>,
    friends: BTreeSet<Friend>,
    /// Per friend, the conversion each capability was declared with:
    /// merged declarations (`[a(T) -> Make, b(T) -> Math]`) keep their own.
    conversions: BTreeMap<PathIdentity, BTreeMap<Ident, Path>>,
    extra_caps: BTreeSet<Ident>,
}

/// A `friend` entry and the conversion it names (`self` included) for
/// each capability it grants.
struct Declared {
    friend: Friend,
    conversions: BTreeMap<Ident, Path>,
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
/// anonymous `const` scope) or a module, which sees the item's module
/// through `use super::*`.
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
            Self::Const => quote! {
                const _: () = {
                    #items
                };
            },
            Self::Module(module) => {
                let visibility = &module.visibility;
                let name = &module.name;

                quote! {
                    #visibility mod #name {
                        #[allow(unused_imports)]
                        use super::*;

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
        let conversion = match input.peek(Token![_]) {
            true => None,
            false => input.fork().parse::<Path>().ok(),
        };
        let friend = input.parse::<Friend>()?;
        if let Some(marker) = &friend.typekin {
            return marker
                .fail("`typekin` friends need an integer or text target");
        }
        if let Some(via) = &friend.via {
            return via.fail(VIA_TARGET);
        }
        let conversions = conversion
            .map(|conversion| {
                return friend
                    .capabilities
                    .iter()
                    .map(|capability| (capability.clone(), conversion.clone()))
                    .collect();
            })
            .unwrap_or_default();

        return Ok(Self {
            friend,
            conversions,
        });
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f.debug_struct("Cfg").finish_non_exhaustive();
    }
}

impl Cfg {
    /// The generated names; the defaults derive from the relation's last
    /// path segment.
    fn resolved_names(&self) -> ResolvedNames<FriendsName> {
        let relation = match &self.relation {
            Some(Type::Path(path)) if path.qself.is_none() => path
                .path
                .segments
                .last()
                .map(|segment| segment.ident.clone()),
            _ => None,
        };
        return self.names.clone().resolve(relation, BTreeSet::new());
    }

    /// Every capability trait the protocol declares; the constructor
    /// always adds `Make`.
    fn capabilities(&self) -> BTreeSet<Ident> {
        let mut capabilities = self.extra_caps.clone();
        capabilities.extend(
            self.friends
                .iter()
                .flat_map(|friend| friend.capabilities.iter().cloned()),
        );
        capabilities.insert(Capability::Make.ident());

        return capabilities;
    }

    /// Adds a `friend` entry; a repeated source type merges into its first
    /// entry when their capabilities are disjoint.
    fn declare(
        &mut self,
        stream: ParseStream,
        declared: Declared,
    ) -> syn::Result<()> {
        let Declared {
            friend,
            conversions,
        } = declared;
        let friend = match self.friends.take(&friend) {
            Some(mut existing) => {
                if !existing.capabilities.is_disjoint(&friend.capabilities) {
                    return stream
                        .span()
                        .fail("friend capabilities overlap for a source type");
                }

                existing.capabilities.extend(friend.capabilities);
                existing.conv = friend.conv;
                existing
            }
            None => friend,
        };

        self.conversions
            .entry(friend.ty.clone())
            .or_default()
            .extend(conversions);
        self.friends.insert(friend);
        return Ok(());
    }

    /// The conversion `friend` calls for `capability`.
    fn conversion<'a>(
        &'a self,
        friend: &'a Friend,
        capability: &Ident,
    ) -> &'a Path {
        return self
            .conversions
            .get(&friend.ty)
            .and_then(|conversions| conversions.get(capability))
            .or(friend.conv.as_ref())
            .expect("friend conversion missing");
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            relation: None,
            value: None,
            names: Names::default(),
            scope: None,
            friends: BTreeSet::new(),
            conversions: BTreeMap::new(),
            extra_caps: BTreeSet::new(),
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
                Key::Friend => {
                    for declared in one_or_list(stream)? {
                        this.declare(stream, declared)?;
                    }
                }
                Key::ExtraCaps => this.extra_caps = parse_capabilities(stream)?,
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
        );
        let value = cfg.value.as_ref().map_or_else(
            || relation.clone(),
            |value| anchored(value, in_module),
        );
        let target = match in_module {
            true => quote! { super::#target },
            false => quote! { #target },
        };

        return Self {
            relation,
            value,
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

    let names = friendship.resolved_names();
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
        target,
        ..
    } = types;
    let of = names.get(FriendsName::Of);
    let seal = names.get(FriendsName::Seal);
    let conversion = names.get(FriendsName::Conversion);
    let make = Capability::Make.ident();

    return quote! {
        impl #target {
            #[allow(private_bounds)]
            #[inline(always)]
            #visibility fn #of<T>(it: T) -> Self
            where
                T: #make + #seal,
            {
                return Self::of_parts(<T as #make>::#conversion(it));
            }
        }

        impl #seal for #relation {}

        impl #make for #relation {
            #[inline(always)]
            fn #conversion(self) -> #value {
                return self;
            }
        }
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

    let friend_impls = cfg
        .friends
        .iter()
        .map(|friend| emit_friend(cfg, friend, &seal, &conversion, types));

    let capability_declarations =
        cfg.capabilities().into_iter().map(|capability| {
            return quote! {
                #[allow(unused, dead_code)]
                #trait_visibility trait #capability: #seal {
                    fn #conversion(self) -> #value;
                }
            };
        });

    let items = quote! {
        #trait_visibility trait #seal {
        }

        #(#capability_declarations)*

        #(#friend_impls)*

        #constructor
    };

    return scope.wrap(items);
}

fn emit_friend(
    cfg: &Cfg,
    friend: &Friend,
    seal: &Ident,
    conversion: &Ident,
    types: &FriendshipTypes,
) -> TokenStream {
    let ty = match friend.ty.path().is_ident("Self") {
        true => types.target.clone(),
        false => anchored(friend.ty.path(), types.in_module),
    };
    let value = &types.value;

    let capability_impls = friend.capabilities.iter().map(|capability| {
        let callback =
            anchored(cfg.conversion(friend, capability), types.in_module);

        return quote! {
            impl #capability for #ty {
                #[inline(always)]
                fn #conversion(self) -> #value {
                    return #callback(self);
                }
            }
        };
    });

    return quote! {
        impl #seal for #ty {}
        #(#capability_impls)*
    };
}

/// `tokens`, a type or path written in the item's module, as the protocol's
/// items see it: inside a module, a leading `self::` or `super::` gains one
/// level ([`rewrite_child_paths`]), and every other path resolves through
/// the module's `use super::*`.
fn anchored(
    tokens: &impl ToTokens,
    in_module: bool,
) -> TokenStream {
    let tokens = tokens.to_token_stream();
    return match in_module {
        true => rewrite_child_paths(tokens),
        false => tokens,
    };
}
