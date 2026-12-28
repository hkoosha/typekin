//! `#[typekin::friend]`: gives your own type a function `of` that accepts
//! several types.
//!
//! ```text
//! #[typekin::friend(relation = u64, mapped = [from_user(User), from_group(Group)])]
//! struct Id(u64);
//!
//! impl Id {
//!     fn of_parts(it: u64) -> Self { … }
//! }
//! ```
//!
//! Now `Id::of` accepts a `User`, a `Group` or a `u64`. Each of them is first
//! turned into a `u64`, the relation. Then `Id` is made by its own function
//! `of_parts`, which you write.
//!
//! This is for types that are not made by typekin. All others have `friend = …`
//! and `mapped = …` as settings. There is also no check here, because typekin
//! doesn't know which values are valid.
//!
//! The generated code has private traits: `Seal`, `Make`, and one for each
//! other capability. `scope` says where they go, so that you can use them in
//! your own functions.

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

use crate::zmachinery::flags::{
    Flag,
    FlagRow,
    FlagSettings,
};
use crate::zmachinery::friend::{
    Capability,
    Declaration,
    Friend,
};
use crate::zmachinery::hide::{
    Anchor,
    inner_visibility,
    rewrite_child_paths,
};
use crate::zmachinery::lib::{
    Key,
    Named as _,
    PathIdentity,
    assert_in_order,
    one_or_list,
};
use crate::zmachinery::names::{
    ItemName,
    NameKey,
    Names,
    ResolvedNames,
    check_beside,
};
use crate::zmachinery::quote::{
    Readable,
    quote,
    quote_into,
    quote_spanned,
};
use crate::zmachinery::runner::MkErr;
use crate::zmachinery::{
    lib as zz,
    runner,
};

/// The names of generated items.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum FriendsName {
    /// The private trait: `Seal`, or `IdSeal` if it is next to the type `Id`.
    Seal,
    /// The trait of all friends: `Make` or `IdMake`.
    Make,
    /// The method that turns a friend into the relation: `to_u64`, or `convert`
    /// if the relation has no simple name.
    Method,
    /// `of`.
    Of,
}

/// What the names are made of.
pub(crate) struct FriendsOwner {
    /// The name of the relation, without its path.
    relation: Option<Ident>,
    /// The type, if the traits are next to it (`scope = self`). Two types in
    /// one module must not use the same names.
    beside: Option<Ident>,
}

impl FriendsOwner {
    /// The name of a trait, with the name of the type in front if needed.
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
            Self::Method => owner.relation.as_ref().map_or_else(
                || "convert".to_string(),
                |relation| {
                    format!(
                        "to_{}",
                        runner::snake_case_of(&relation.to_string())
                    )
                },
            ),
        };
    }
}

/// Everything that can be in `with = …`.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum FriendsFlag {
    /// Leaves out the `__` in front of generated names, so that the generated
    /// code is easier to read.
    HumanReadable,
}

impl Flag for FriendsFlag {
    const ROWS: &'static [FlagRow<Self>] =
        &[FlagRow::off(Self::HumanReadable, "human_readable")];

    fn index(self) -> u32 {
        return self as u32;
    }
}

assert_in_order!(<FriendsFlag as Flag>::ROWS, flag);

/// All settings of `#[typekin::friend]`.
pub(crate) struct Cfg {
    /// `relation = …`: the type that all friends are turned into.
    relation: Option<Type>,
    /// `value = …`: what `of_parts` takes, if that is another type.
    value: Option<Type>,
    /// `seal = …` and `method = …`: your own names.
    names: Names<FriendsName>,
    /// `scope = …`: where the traits go.
    scope: Option<Scope>,
    settings: FlagSettings<FriendsFlag>,
    /// `mapped = …`: the friends. Each type is there only once.
    friends: BTreeSet<Friend>,
}

/// A friend, and where it was written.
struct Declared {
    friend: Friend,
    span: Span,
}

/// A new module for the traits, such as `scope = pub(crate) things`.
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

/// Where the traits go.
enum Scope {
    /// `scope = self`: next to the type.
    Self_,
    /// `scope = _`: nowhere that you could reach. This is the default.
    Const,
    /// `scope = things`: into a new module.
    Module(ModuleCfg),
}

impl Scope {
    /// The module, if there is one.
    fn module(&self) -> Option<&ModuleCfg> {
        return match self {
            Self::Module(module) => Some(module),
            Self::Self_ | Self::Const => None,
        };
    }

    /// Puts the code there.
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
        let friend = Friend::parse(input, Declaration::Mapped, &[])?;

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
    /// The names to use.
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

    /// All traits that are needed. `Make` is always one of them.
    fn capabilities(&self) -> BTreeSet<Ident> {
        let mut capabilities: BTreeSet<Ident> = self
            .friends
            .iter()
            .flat_map(|friend| friend.capabilities.iter().cloned())
            .collect();
        capabilities.insert(Capability::Make.ident());

        return capabilities;
    }

    /// Adds a friend. A type can be listed twice to give it more capabilities,
    /// but it must always use the same function.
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
                Key::Method => {
                    this.names.choose(FriendsName::Method, stream.parse()?);
                }
                Key::Scope => this.scope = Some(stream.parse()?),
                Key::With => this.settings.parse(stream, true)?,
                Key::Without => this.settings.parse(stream, false)?,
                Key::Friend => {
                    return stream.span().fail(
                        "a `friend` proves its values against a domain, and \
                        `relation` has none; write `mapped = Capability for \
                        function(Type)`",
                    );
                }
                Key::Mapped => {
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

/// The types, as the generated code has to write them.
struct FriendshipTypes {
    relation: TokenStream,
    value: TokenStream,
    /// The code that turns the relation into the value.
    relation_value: TokenStream,
    target: TokenStream,
    /// Whether the traits are in a module. Then all paths must be changed.
    in_module: bool,
}

impl FriendshipTypes {
    /// Prepares these types.
    fn new(
        cfg: &Cfg,
        target: &Ident,
        in_module: bool,
    ) -> Self {
        let relation = anchored(
            cfg.relation.as_ref().expect("`ekran` requires a relation"),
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

/// The start: turns the type and its settings into code.
pub(crate) fn ekran(
    mut friendship: Cfg,
    item: Item,
) -> syn::Result<TokenStream> {
    let (target, visibility) = zz::get_concrete_type(&item)?;
    let target = target.clone();
    let scope = friendship.scope.take().unwrap_or(Scope::Const);
    // In a module, the visibility must be one level wider to mean the same.
    let visibility = match scope.module() {
        Some(_) => inner_visibility(visibility),
        None => visibility.clone(),
    };

    if friendship.relation.is_none() {
        return item.fail("missing required argument: `relation`");
    }

    // `of` accepts every friend, so each of them needs `Make`.
    friendship.friends = friendship
        .friends
        .into_iter()
        .map(|mut friend| {
            friend.capabilities.insert(Capability::Make.ident());
            return friend;
        })
        .collect();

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

/// Stops the build if your name for the private trait is already used.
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

/// The function `of`. The relation itself is always a friend too.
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
    let conversion = names.get(FriendsName::Method);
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

/// The name of the trait for a capability.
fn capability_trait(
    names: &ResolvedNames<FriendsName>,
    capability: &Ident,
) -> Ident {
    return match Capability::of(capability) {
        Some(Capability::Make) => names.get(FriendsName::Make),
        _ => capability.clone(),
    };
}

/// The traits, and all friends.
fn emit_friendship(
    cfg: &Cfg,
    names: &ResolvedNames<FriendsName>,
    types: &FriendshipTypes,
    constructor: TokenStream,
    scope: &Scope,
) -> TokenStream {
    let seal = names.get(FriendsName::Seal);
    let conversion = names.get(FriendsName::Method);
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

/// One friend.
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
        friend
            .conv
            .as_ref()
            .expect("a `mapped` entry has a function"),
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

/// A type or path that you wrote, as it has to be written in a module: `User`
/// becomes `super::User`.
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
