use std::cmp::Ordering;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::Formatter;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    ToTokens,
    format_ident,
};
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned as _;
use syn::{
    ImplGenerics,
    Path,
    Token,
    Type,
    TypeGenerics,
    WhereClause,
    bracketed,
};

use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::hide::anchor_path;
use crate::zmachinery::lib as zz;
use crate::zmachinery::lib::{
    FnAttrs,
    Konst,
    Named,
    Output,
    PathIdentity,
};
use crate::zmachinery::quote::{
    quote,
    quote_into,
    quote_spanned,
};
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
    spelled,
};
use crate::zmachinery::values::Num;

/// A type that may take part in the annotated type's operations. `friend`
/// declares one that proves its values, `mapped` one that a function
/// converts.
#[derive(Clone)]
pub(crate) struct Friend {
    pub(crate) ty: PathIdentity,
    pub(crate) capabilities: BTreeSet<Ident>,
    /// The function of a `mapped` entry. Its result is always checked.
    pub(crate) conv: Option<Path>,
}

/// The key that declares an entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Declaration {
    /// `friend = Type`: read through the type itself, whose domain is known.
    Friend,
    /// `mapped = function(Type)`.
    Mapped,
}

/// A capability name with a fixed meaning. Friend capability sets stay
/// `Ident`s because standalone `friends` accepts any capability name.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Capability {
    Make,
    Math,
    Bit,
    Rel,
    /// `Make` without validation, after rustc has proven at compile time
    /// that every source value lies in the target's domain.
    Within,
    /// The source's hull mapped linearly onto the target's, proven at
    /// expansion or at compile time to be one interval on both sides.
    Rescale,
}

impl Named for Capability {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Make, "Make"),
        (Self::Math, "Math"),
        (Self::Bit, "Bit"),
        (Self::Rel, "Rel"),
        (Self::Within, "Within"),
        (Self::Rescale, "Rescale"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Capability::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl Capability {
    /// The capability a written identifier names: the one conversion from
    /// an identifier, which compares it with the table's names.
    pub(crate) fn of(name: &Ident) -> Option<Self> {
        return Self::items().find(|it| *name == it.name());
    }

    pub(crate) fn ident(self) -> Ident {
        return format_ident!("{}", self.name());
    }

    /// The capability's trait name in a bitflag root protocol.
    pub(crate) fn flag_ident(self) -> Ident {
        return format_ident!("Flag{}", self.name());
    }
}

/// Which capabilities a friend site accepts, grants, and rejects.
/// Messages are diagnostics.
pub(crate) struct CapabilityPolicy {
    pub(crate) accepts: &'static [Capability],
    /// What an entry without capabilities grants; or why it must name them.
    pub(crate) defaults: Result<&'static [Capability], &'static str>,
    pub(crate) implies: &'static [(Capability, &'static [Capability])],
    /// Checked after `implies`, over the whole list, row by row per friend.
    pub(crate) rejects: &'static [(Capability, &'static str)],
    /// A name outside `accepts`.
    pub(crate) unknown: &'static str,
}

/// The capabilities an integral friend can name.
const INTEGRAL_ACCEPTS: &[Capability] = &[
    Capability::Make,
    Capability::Math,
    Capability::Bit,
    Capability::Rel,
    Capability::Within,
    Capability::Rescale,
];

/// Integral root friends: `Math` implies `Make` and `Bit`; `Bit` implies
/// `Make`, since `0 | friend` already builds the friend's value; and
/// `Within` constructs, so it implies `Make`. `Make` validates either way.
pub(crate) const INTEGRAL: CapabilityPolicy = CapabilityPolicy {
    accepts: INTEGRAL_ACCEPTS,
    defaults: Ok(&[Capability::Math]),
    implies: &[
        (
            Capability::Math,
            &[
                Capability::Make,
                Capability::Bit,
            ],
        ),
        (Capability::Bit, &[Capability::Make]),
        (Capability::Within, &[Capability::Make]),
    ],
    rejects: &[],
    unknown: "unknown capability",
};

/// Float root friends: `Math` and `Within` imply `Make`. Floats have no
/// bitwise operations or exact `Rescale`.
pub(crate) const FLOAT: CapabilityPolicy = CapabilityPolicy {
    accepts: INTEGRAL_ACCEPTS,
    defaults: Ok(&[Capability::Math]),
    implies: &[
        (Capability::Math, &[Capability::Make]),
        (Capability::Within, &[Capability::Make]),
    ],
    rejects: &[
        (
            Capability::Bit,
            "the Bit capability requires an integer type",
        ),
        (
            Capability::Rescale,
            "`Rescale` supports integer-backed types only",
        ),
    ],
    unknown: "unknown capability",
};

/// Text friends: `Make`, from another text type or through a function.
/// Text always compares with itself, so a `Rel` friend would generate
/// nothing: it is rejected.
pub(crate) const TEXT: CapabilityPolicy = CapabilityPolicy {
    accepts: &[
        Capability::Make,
        Capability::Rel,
    ],
    defaults: Err("a text friend needs its capability: write `Make for Type`"),
    implies: &[],
    rejects: &[
        (
            Capability::Rel,
            "text always compares with itself; remove the `Rel` friend",
        ),
    ],
    unknown: "unknown text capability",
};

const BITFLAG_ROOT_VALUE: &str = "bitflag root friends only support `Bit`; \
    declare value capabilities in `integral = [friend = ...]`";

/// Bitflag root friends bound the enum's bit operators only: every other
/// capability would be accepted without generating anything.
pub(crate) const BITFLAG_ROOT: CapabilityPolicy = CapabilityPolicy {
    accepts: &[
        Capability::Make,
        Capability::Math,
        Capability::Bit,
        Capability::Within,
        Capability::Rescale,
    ],
    defaults: Err(
        "a bitflag root friend needs its capability: write `Bit for Type`",
    ),
    implies: &[],
    rejects: &[
        (
            Capability::Within,
            "`Within` belongs in the nested `integral = [...]` friend list",
        ),
        (
            Capability::Rescale,
            "`Rescale` belongs in the nested `integral = [...]` friend list",
        ),
        (Capability::Make, BITFLAG_ROOT_VALUE),
        (Capability::Math, BITFLAG_ROOT_VALUE),
    ],
    unknown: "unknown capability",
};

impl CapabilityPolicy {
    /// Adds the entries of one `friend` or `mapped` key, one or a bracketed
    /// list, to `friends`: an `accepts` pass over every entry, then
    /// `implies`, then a `rejects` pass. A type declared twice, under either
    /// key, is an error at the second declaration.
    pub(crate) fn parse_into(
        &self,
        friends: &mut BTreeSet<Friend>,
        declaration: Declaration,
        input: ParseStream,
    ) -> syn::Result<()> {
        let mut added = Vec::new();
        let mut add = |input: ParseStream| {
            let defaults = self.defaults.unwrap_or(&[]);
            let friend = Friend::parse(input, declaration, defaults)?;
            if let Some(earlier) =
                friends.iter().chain(&added).find(|it| **it == friend)
            {
                let twice = earlier.conv.is_some() == friend.conv.is_some();
                return friend.ty.path().fail(match twice {
                    true => "duplicated friend",
                    false => {
                        "declared under both `friend` and `mapped`; keep one"
                    }
                });
            }
            added.push(friend);
            return Ok(());
        };
        if input.peek(syn::token::Bracket) {
            let content;
            let _ = bracketed!(content in input);
            while !content.is_empty() {
                add(&content)?;
                if !content.is_empty() {
                    let _ = content.parse::<Token![,]>()?;
                }
            }
        }
        else {
            add(input)?;
        }

        for friend in &added {
            self.check(friend)?;
        }
        for friend in &mut added {
            for (capability, implied) in self.implies {
                if friend.has(*capability) {
                    friend
                        .capabilities
                        .extend(implied.iter().map(|it| it.ident()));
                }
            }
        }
        self.reject(&added)?;
        friends.extend(added);
        return Ok(());
    }

    /// The `rejects` pass: per friend, the first row it holds.
    fn reject(
        &self,
        friends: &[Friend],
    ) -> syn::Result<()> {
        for friend in friends {
            for (capability, message) in self.rejects {
                if let Some(written) = friend.capability(*capability) {
                    return written.fail(*message);
                }
            }
        }

        return Ok(());
    }

    /// The capabilities of one entry, in name order: known ones, and for a
    /// `mapped` entry none that needs a proof.
    fn check(
        &self,
        friend: &Friend,
    ) -> syn::Result<()> {
        if let Err(message) = self.defaults
            && friend.capabilities.is_empty()
        {
            return friend.ty.path().fail(message);
        }
        for written in &friend.capabilities {
            if !Capability::of(written)
                .is_some_and(|it| self.accepts.contains(&it))
            {
                return written.fail(self.unknown);
            }
        }
        if friend.conv.is_none() {
            return Ok(());
        }
        for capability in [
            Capability::Within,
            Capability::Rescale,
        ] {
            if let Some(written) = friend.capability(capability) {
                return written.fail(format!(
                    "`{written}` needs a proof, and a conversion has none; \
                    write `friend = {written} for Type`, or `Make` here",
                ));
            }
        }
        return Ok(());
    }
}

struct CapabilityName(Ident);

impl Parse for CapabilityName {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // `unsafe` is a keyword; read it as a name so it is reported as an
        // unknown capability.
        if input.peek(Token![unsafe]) {
            let keyword = input.parse::<Token![unsafe]>()?;
            return Ok(Self(Ident::new("unsafe", keyword.span)));
        }

        return input.parse::<Ident>().map(Self);
    }
}

/// `CAPABILITY + CAPABILITY for`, before the type of an entry; `None`
/// where the entry starts with its type.
fn parse_grant(input: ParseStream) -> syn::Result<Option<BTreeSet<Ident>>> {
    let ahead = input.fork();
    let granted = ahead.parse::<CapabilityName>().is_ok()
        && (ahead.peek(Token![+]) || ahead.peek(Token![for]));
    if !granted {
        return Ok(None);
    }
    let mut capabilities = BTreeSet::new();
    loop {
        let CapabilityName(capability) = input.parse()?;
        capabilities.insert(capability);
        if !input.peek(Token![+]) {
            break;
        }
        input.parse::<Token![+]>()?;
    }
    input.parse::<Token![for]>()?;
    return Ok(Some(capabilities));
}

/// `grant` as an entry writes it: `Make + Rel for `, or nothing.
fn spelled_grant(grant: Option<&BTreeSet<Ident>>) -> String {
    let Some(grant) = grant
    else {
        return String::new();
    };
    let names = grant.iter().map(|it| it.to_string()).vec();
    return format!("{} for ", names.join(" + "));
}

impl Friend {
    pub(crate) fn has(
        &self,
        capability: Capability,
    ) -> bool {
        return self.capabilities.contains(&capability.ident());
    }

    /// The written name of `capability`, when the friend holds it.
    pub(crate) fn capability(
        &self,
        capability: Capability,
    ) -> Option<&Ident> {
        return self
            .capabilities
            .iter()
            .find(|it| Capability::of(it) == Some(capability));
    }

    /// The friend's type as generated code names it: a primitive by its full
    /// path (`::core::primitive::u8`), which a caller's item of the same
    /// name cannot shadow, any other type as written, anchored where the
    /// code is hidden ([`anchor_path`]).
    pub(crate) fn ty_tokens(&self) -> TokenStream {
        return match primitive(self.ty.path()) {
            Some(num) => quote! { #num },
            None => anchor_path(self.ty.path()).to_token_stream(),
        };
    }

    /// The friend's type as generated code reads its published domain,
    /// anchored where the code is hidden ([`anchor_path`]).
    pub(crate) fn source_path(&self) -> Path {
        return anchor_path(self.ty.path());
    }

    /// `method`, which reads the friend's value, located at its type: rustc
    /// reports a type without the method there.
    pub(crate) fn reader(
        &self,
        mut method: Ident,
    ) -> Ident {
        let span = self.ty.path().span();
        method.set_span(method.span().located_at(span));
        return method;
    }

    /// The primitive number the friend is, if any: its domain is its whole
    /// type.
    pub(crate) fn source_primitive(&self) -> Option<Num> {
        return primitive(self.ty.path());
    }

    /// The friend as messages name it, without token spacing.
    pub(crate) fn spelled(&self) -> String {
        return spelled(self.ty.path());
    }

    /// `[CAPABILITY + ... for] Type` under `friend`, and
    /// `[CAPABILITY + ... for] function(Type)` under `mapped`.
    pub(crate) fn parse(
        input: ParseStream,
        declaration: Declaration,
        defaults: &[Capability],
    ) -> syn::Result<Self> {
        let grant = parse_grant(input)?;
        let path = input.parse::<Path>()?;
        let types = match input.peek(syn::token::Paren) {
            true => Some(zz::tuple::<Path>(input)?.vec()),
            false => None,
        };
        let granted = spelled_grant(grant.as_ref());
        let (ty, conv) = match (declaration, types) {
            (Declaration::Friend, None) => (path, None),
            (Declaration::Friend, Some(types)) => {
                let types = types.iter().map(spelled).vec().join(", ");
                let function = spelled(&path);
                return path.fail(format!(
                    "`friend` takes a type, not a conversion; conversions \
                    are for `mapped`: `mapped = {granted}{function}({types})`"
                ));
            }
            (Declaration::Mapped, None) => {
                let ty = spelled(&path);
                return path.fail(format!(
                    "`mapped` needs a conversion: `mapped = \
                    {granted}function({ty})`; a type that proves its own \
                    values is for `friend`: `friend = {granted}{ty}`"
                ));
            }
            (Declaration::Mapped, Some(mut types)) => {
                let ty = types.pop().filter(|_| types.is_empty());
                let Some(ty) = ty
                else {
                    return path
                        .fail("a conversion takes exactly one source type");
                };
                (ty, Some(path))
            }
        };
        let capabilities = grant.unwrap_or_else(|| {
            return defaults.iter().map(|it| it.ident()).collect();
        });

        return Ok(Self {
            ty: PathIdentity::new(ty),
            capabilities,
            conv,
        });
    }
}

/// The `Copy` of a `Rel` friend, asserted where it is declared: its
/// comparisons take it by value from a reference, so rustc reports a
/// friend without `Copy` at `span`, the declaration, even where no `==`
/// uses it. `ty` names the friend as the generated code does; the block
/// goes into a constant context.
pub(crate) fn assert_copy(
    ty: &TokenStream,
    span: Span,
) -> TokenStream {
    return quote_spanned! {span=>
        {
            const fn copy<__T: ::core::marker::Copy>() {}
            copy::<#ty>();
        }
    };
}

/// The primitive number type `path` names, if any.
pub(crate) fn primitive(path: &Path) -> Option<Num> {
    return path.get_ident().and_then(|it| Num::of(it.to_string()));
}

/// Takes `key`'s friend out of `friends` (else `key` itself), edits it, and
/// puts it back.
pub(crate) fn upsert_friend(
    friends: &mut BTreeSet<Friend>,
    key: Friend,
    edit: impl FnOnce(&mut Friend),
) {
    let mut friend = friends.take(&key).unwrap_or(key);
    edit(&mut friend);
    assert!(friends.insert(friend));
}

/// Whether any of `friends` holds `capability`.
pub(crate) fn any_friend_has(
    friends: &BTreeSet<Friend>,
    capability: Capability,
) -> bool {
    return friends.iter().any(|friend| friend.has(capability));
}

impl Eq for Friend {}

impl PartialOrd for Friend {
    fn partial_cmp(
        &self,
        that: &Self,
    ) -> Option<Ordering> {
        return Some(self.cmp(that));
    }
}

impl PartialEq for Friend {
    fn eq(
        &self,
        that: &Self,
    ) -> bool {
        return self.ty == that.ty;
    }
}

impl Ord for Friend {
    fn cmp(
        &self,
        that: &Self,
    ) -> Ordering {
        return self.ty.cmp(&that.ty);
    }
}

impl From<&Path> for Friend {
    fn from(it: &Path) -> Self {
        return Self {
            ty: PathIdentity::new(it.clone()),
            conv: None,
            capabilities: BTreeSet::new(),
        };
    }
}

impl ::std::fmt::Debug for Friend {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f
            .debug_struct("Friend")
            .field("identity", &self.ty.identity())
            .field("capabilities", &self.capabilities)
            .finish();
    }
}

impl From<&Ident> for Friend {
    fn from(it: &Ident) -> Self {
        let ty: Path = syn::parse_quote! { #it };
        return <Self as From<&Path>>::from(&ty);
    }
}

/// A primitive friend, keyed as a declaration writes it (`u8`).
impl From<Num> for Friend {
    fn from(it: Num) -> Self {
        return Self::from(&Ident::new(it.name(), Span::call_site()));
    }
}

#[derive(Clone)]
pub(crate) struct ProtocolFriend {
    pub(crate) ty: Type,
    /// Each capability with its trait, in the order of the capabilities'
    /// names, whatever the traits are spelled.
    pub(crate) capabilities: Vec<(Ident, Capability)>,
    pub(crate) conversion: Option<TokenStream>,
    /// Whether the seal conversion can panic: on a value that the friend's
    /// type does not vouch for.
    pub(crate) conversion_panics: bool,
    pub(crate) seal_cfg: TokenStream,
    pub(crate) capability_cfgs: BTreeMap<Capability, TokenStream>,
    /// The `make` doc of a friend that does not construct through
    /// `or_panic`: a `Within` friend.
    pub(crate) doc: Option<TokenStream>,
    /// The constructor `make` calls in place of `or_panic`: `within` for
    /// a `Within` friend.
    pub(crate) make_with: Option<TokenStream>,
    /// What `Make`'s `try_make` builds through.
    pub(crate) try_make_with: TryMakeWith,
    /// Whether the friend's `make` can panic: the constructor it calls
    /// can.
    pub(crate) make_panics: bool,
    /// Whether its `try_make` can panic: the constructor it calls can.
    pub(crate) try_make_panics: bool,
    /// The `make` of a `Rescale` friend's own trait, which does not convert
    /// through the seal.
    pub(crate) rescale: Option<RescaleMake>,
    /// How `Make` reads a friend whose raw value may lie outside the
    /// relation; `None` converts through the seal.
    pub(crate) narrow: Option<Narrow>,
    /// What `Make` skips validation on; `None`: it always validates.
    pub(crate) implied: Option<Implied>,
}

/// Where a friend's domain can prove the target's validation: a constant
/// says whether it does.
#[derive(Clone)]
pub(crate) struct Implied {
    /// The constant.
    pub(crate) holds: TokenStream,
    /// The constructor that skips validation.
    pub(crate) constructor: TokenStream,
}

/// How `Make`'s `make` and `try_make` read a friend whose raw value may lie
/// outside the relation's range: a range test on the value itself, `wide`,
/// so a truncated one is never what gets validated.
#[derive(Clone)]
pub(crate) struct Narrow {
    /// The friend's raw value in its own type, an expression of `self`.
    pub(crate) wide: TokenStream,
    /// Whether `wide` lies in the relation's range.
    pub(crate) fits: TokenStream,
    /// What `make` panics with where it does not.
    pub(crate) panic: TokenStream,
    /// What `try_make` reports where it does not, an expression of `raw`,
    /// the value cast.
    pub(crate) rejected: TokenStream,
}

impl Narrow {
    /// `let raw = ..;`: the friend's value cast, failing as `fail` says
    /// where it does not fit.
    fn raw(
        &self,
        relation: &Type,
        fail: &TokenStream,
    ) -> TokenStream {
        let Self { wide, fits, .. } = self;
        return quote! {
            let __wide = #wide;
            let __raw = __wide as #relation;
            if !(#fits) {
                #fail
            }
        };
    }
}

/// What a friend's `try_make` builds the target through.
#[derive(Clone, Copy)]
pub(crate) enum TryMakeWith {
    /// The target's reporting constructor (`Construction::reporting`).
    Target,
    /// `Ok` of what `make` builds: the friend's `make` cannot fail (a
    /// `Within` friend where `make` exists beside `try_make`).
    Make,
}

/// How a `Rescale` friend's `make` builds the target: the rescaled raw
/// value of `self`, then the constructor that skips validation.
#[derive(Clone)]
pub(crate) struct RescaleMake {
    /// The target's raw value, an expression of `self`.
    pub(crate) raw: TokenStream,
    /// The constructor `make` calls with it.
    pub(crate) constructor: TokenStream,
    /// The doc line saying why it cannot fail.
    pub(crate) doc: TokenStream,
    /// Whether the constructor can panic.
    pub(crate) panics: bool,
}

pub(crate) struct Construction {
    /// Path of the target's validating, panicking constructor.
    pub(crate) or_panic: TokenStream,
    /// The target's constructor `Make`'s `try_make` reports failure
    /// through.
    pub(crate) reporting: Reporting,
    /// `try_make`'s error: `error = Name`, or the type's own rejection
    /// (`None`: the relation, the rejected value).
    pub(crate) error: Option<TokenStream>,
    /// Whether the `Make` trait's provided `make` can panic: the one of a
    /// friend without a constructor or a range test of its own, through
    /// `or_panic`.
    pub(crate) make_panics: bool,
    /// Whether its provided `try_make` can panic: through `reporting`.
    pub(crate) try_make_panics: bool,
}

/// How `Make`'s `try_make` reports failure: every protocol that constructs
/// has it.
pub(crate) enum Reporting {
    /// Path of the target's `or_err` (`Option<Raw>` to `Result<Target,
    /// Failure>`), where an invalid value may not panic: `Make` has
    /// `try_make` instead of `make`, and without `error = Name` it maps
    /// `or_err`'s error back to the rejected value.
    Instead(TokenStream),
    /// Path of a constructor from the relation to `Result<Target, Error>`:
    /// `Make` has `try_make` beside `make`.
    Beside(TokenStream),
}

/// A capability trait the protocol declares, under its generated name.
pub(crate) struct ProtocolCapability {
    pub(crate) capability: Capability,
    pub(crate) name: Ident,
}

/// The slots of `Rights` in the facet crate. `TryMake` follows `Make` even
/// where the panicking `Make` impl itself is absent.
#[derive(Clone, Copy)]
pub(crate) enum Grant {
    TryMake,
    Direct(Capability),
}

impl Grant {
    pub(crate) const ALL: [Self; 5] = [
        Self::TryMake,
        Self::Direct(Capability::Make),
        Self::Direct(Capability::Math),
        Self::Direct(Capability::Bit),
        Self::Direct(Capability::Rel),
    ];

    #[cfg(test)]
    pub(crate) fn name(self) -> &'static str {
        return match self {
            Self::TryMake => "TryMake",
            Self::Direct(it) => FacetProtocol::capability_trait(it),
        };
    }
}

/// Where a protocol's traits live under `with = external` (ADR 0038): the
/// facet's, under the item's private token.
#[derive(Clone)]
pub(crate) struct FacetProtocol {
    pub(crate) facet: Facet,
    /// The zero-sized type the protocol declares and names in every impl.
    pub(crate) token: Ident,
}

impl FacetProtocol {
    /// The facet crate's trait `name` for `target` under the token.
    pub(crate) fn path(
        &self,
        name: &str,
        target: &dyn ToTokens,
    ) -> TokenStream {
        let path = self.facet.item(name);
        let token = &self.token;
        return quote! { #path<#target, #token> };
    }

    /// Public for privacy checks, unnameable outside the `const _` scope.
    pub(crate) fn declaration(&self) -> TokenStream {
        let token = &self.token;
        return quote! { pub struct #token; };
    }

    /// The facet crate's per-type trait `name` under the token.
    pub(crate) fn tokened(
        &self,
        name: &str,
    ) -> TokenStream {
        let path = self.facet.item(name);
        let token = &self.token;
        return quote! { #path<#token> };
    }

    /// The facet crate's trait of `capability`; `Make` is `TryMake` and `Make`.
    pub(crate) fn capability_trait(capability: Capability) -> &'static str {
        return match capability {
            Capability::Make => "Make",
            Capability::Math => "Math",
            Capability::Bit => "Bit",
            Capability::Rel => "Rel",
            Capability::Within => "Within",
            Capability::Rescale => "Rescale",
        };
    }
}

pub(crate) struct Protocol {
    pub(crate) target: TokenStream,
    pub(crate) generics: syn::Generics,
    pub(crate) relation: Type,
    pub(crate) seal: Ident,
    pub(crate) conversion: Ident,
    pub(crate) capabilities: Vec<ProtocolCapability>,
    pub(crate) friends: Vec<ProtocolFriend>,
    pub(crate) emit_seal: bool,
    pub(crate) target_conversion: Option<TokenStream>,
    pub(crate) construction: Option<Construction>,
    pub(crate) konst: bool,
    /// The facet crate's traits under `with = external`; `None` declares them.
    pub(crate) facet: Option<FacetProtocol>,
}

/// What every protocol item repeats: the `const` markers and the split
/// generics.
struct ProtocolHeader<'a> {
    konst: Option<TokenStream>,
    bonst: Option<TokenStream>,
    parameters: ImplGenerics<'a>,
    arguments: TypeGenerics<'a>,
    where_clause: Option<&'a WhereClause>,
}

impl<'a> ProtocolHeader<'a> {
    fn new(protocol: &'a Protocol) -> Self {
        let (parameters, arguments, where_clause) =
            protocol.generics.split_for_impl();

        return Self {
            konst: Konst::konst(protocol.konst),
            bonst: Konst::bonst(protocol.konst),
            parameters,
            arguments,
            where_clause,
        };
    }
}

impl Protocol {
    /// The seal with its arguments: the declared one, or the facet crate's.
    fn seal_path(
        &self,
        header: &ProtocolHeader,
    ) -> TokenStream {
        return match &self.facet {
            Some(facet) => facet.path("Seal", &self.target),
            None => {
                let seal = &self.seal;
                let arguments = &header.arguments;
                quote! { #seal #arguments }
            }
        };
    }

    /// The seal's conversion method: the facet crate's is `conversion`.
    fn conversion_name(&self) -> Ident {
        return match &self.facet {
            Some(_) => format_ident!("conversion"),
            None => self.conversion.clone(),
        };
    }

    /// `make` belongs to `Make` when the protocol constructs, unless
    /// failure is reported instead; to `Within` where that trait is
    /// declared, and to `Rescale`.
    fn makes(
        &self,
        capability: Capability,
    ) -> bool {
        let instead = self.construction.as_ref().is_some_and(|it| {
            return matches!(it.reporting, Reporting::Instead(_));
        });
        return self.construction.is_some()
            && match capability {
                Capability::Make => !instead,
                Capability::Within | Capability::Rescale => true,
                _ => false,
            };
    }

    /// `try_make` belongs to `Make` when the protocol constructs. `Within`
    /// and `Rescale` never report failure; their friends' values are
    /// valid by proof or by the map.
    fn tries(
        &self,
        capability: Capability,
    ) -> bool {
        return self.construction.is_some() && capability == Capability::Make;
    }

    /// Whether the `Make` trait provides `make` and `try_make`: where some
    /// friend holding it constructs as they do (`custom_make`,
    /// `custom_try_make`), so that its impl leaves them out.
    fn provides(&self) -> bool {
        return self.friends.iter().any(|friend| {
            let mut capabilities = friend.capabilities.iter();
            return capabilities.any(|(_, it)| *it == Capability::Make)
                && !(custom_make(friend) && custom_try_make(friend));
        });
    }

    /// `try_make`'s error: `error = Name`, else the relation.
    fn error(&self) -> TokenStream {
        let relation = &self.relation;
        return self
            .construction
            .as_ref()
            .and_then(|it| it.error.as_ref())
            .map_or_else(|| quote! { #relation }, |it| quote! { #it });
    }
}

/// The protocol's items and the helper required by its emitted bodies.
#[derive(Default)]
pub(crate) struct EmittedProtocol {
    pub(crate) tokens: TokenStream,
    pub(crate) try_make_friend: bool,
}

pub(crate) fn emit_protocol(protocol: Protocol) -> EmittedProtocol {
    let header = ProtocolHeader::new(&protocol);
    let mut out = EmittedProtocol::default();
    match &protocol.facet {
        Some(facet) => out.tokens = facet.declaration(),
        None => {
            if protocol.emit_seal {
                emit_seal_declaration(&protocol, &header, &mut out.tokens);
            }
            for capability in &protocol.capabilities {
                emit_capability_declaration(
                    &protocol,
                    &header,
                    capability,
                    &mut out,
                );
            }
        }
    }
    if let Some(body) = &protocol.target_conversion {
        emit_seal_impl(
            &protocol,
            &header,
            &protocol.target,
            &TokenStream::new(),
            false,
            body,
            &mut out.tokens,
        );
    }
    for friend in &protocol.friends {
        emit_protocol_friend(&protocol, &header, friend, &mut out);
    }
    return out;
}

fn emit_seal_declaration(
    protocol: &Protocol,
    header: &ProtocolHeader,
    out: &mut TokenStream,
) {
    let ProtocolHeader {
        konst,
        parameters,
        where_clause,
        ..
    } = header;
    let seal = &protocol.seal;
    let conversion = &protocol.conversion;
    let relation = &protocol.relation;

    quote_into! { out =>
        #konst trait #seal #parameters #where_clause {
            fn #conversion(self) -> #relation;
        }
    };
}

fn emit_capability_declaration(
    protocol: &Protocol,
    header: &ProtocolHeader,
    capability: &ProtocolCapability,
    out: &mut EmittedProtocol,
) {
    let ProtocolHeader {
        konst,
        bonst,
        parameters,
        arguments,
        where_clause,
    } = header;
    let name = &capability.name;
    let seal = &protocol.seal;
    let capability = capability.capability;
    let target = &protocol.target;
    let provided = (capability == Capability::Make)
        .then_some(protocol.construction.as_ref())
        .flatten()
        .filter(|_| protocol.provides());
    let make = protocol.makes(capability).then(|| {
        return match provided {
            Some(construction) => emit_friend_make(
                protocol,
                header,
                None,
                construction,
                capability,
            ),
            None => quote! { fn make(self) -> #target; },
        };
    });
    let try_make = protocol.tries(capability).then(|| {
        return match provided {
            Some(construction) => emit_friend_try_make(
                protocol,
                header,
                None,
                construction,
                &mut out.try_make_friend,
            ),
            None => {
                let error = protocol.error();
                quote! {
                    fn try_make(self) -> ::core::result::Result<#target, #error>;
                }
            }
        };
    });

    quote_into! { &mut out.tokens =>
        #konst trait #name #parameters:
            #bonst #seal #arguments
        #where_clause {
            #make
            #try_make
        }
    };
}

/// Target seal (no cfg) and friend seal impls share one shape.
fn emit_seal_impl(
    protocol: &Protocol,
    header: &ProtocolHeader,
    ty: &dyn ToTokens,
    cfg: &TokenStream,
    panics: bool,
    body: &TokenStream,
    out: &mut TokenStream,
) {
    let ProtocolHeader {
        konst,
        parameters,
        where_clause,
        ..
    } = header;
    let seal = protocol.seal_path(header);
    let conversion = protocol.conversion_name();
    let relation = &protocol.relation;
    let FnAttrs { track_caller, .. } = FnAttrs::of(panics, Output::Unmarked);

    quote_into! { out =>
        #cfg
        #konst impl #parameters #seal for #ty
        #where_clause {
            #[inline(always)]
            #track_caller
            fn #conversion(self) -> #relation {
                #body
            }
        }
    };
}

/// One capability impl of `friend`; `make` constructs through the proven
/// constructor for a `Within` friend and the validating one otherwise, and
/// `Make`'s `try_make` reports what validation rejects. Where `Make`
/// reports failure instead, it has `try_make` alone and only the `Within`
/// trait keeps `make`. A `Rescale` friend's `make` rescales `self` instead
/// of converting it through the seal.
fn emit_friend_capability(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: &ProtocolFriend,
    name: &Ident,
    capability: Capability,
    out: &mut EmittedProtocol,
) {
    if let Some(facet) = &protocol.facet {
        return emit_facet_capability(
            protocol,
            header,
            friend,
            facet,
            capability,
            out,
        );
    }
    let ProtocolHeader {
        konst,
        parameters,
        arguments,
        where_clause,
        ..
    } = header;
    let ty = &friend.ty;
    let capability_cfg = friend.capability_cfgs.get(&capability);
    let make = protocol.construction.as_ref().and_then(|construction| {
        let custom = capability != Capability::Make || custom_make(friend);
        return (protocol.makes(capability) && custom).then(|| {
            emit_friend_make(
                protocol,
                header,
                Some(friend),
                construction,
                capability,
            )
        });
    });
    let try_make = protocol.construction.as_ref().and_then(|construction| {
        return (protocol.tries(capability) && custom_try_make(friend)).then(
            || {
                emit_friend_try_make(
                    protocol,
                    header,
                    Some(friend),
                    construction,
                    &mut out.try_make_friend,
                )
            },
        );
    });

    quote_into! { &mut out.tokens =>
        #capability_cfg
        #konst impl #parameters #name #arguments for #ty
        #where_clause {
            #make
            #try_make
        }
    };
}

/// `friend`'s impls of the facet crate's trait of `capability`: `Make` is
/// `TryMake`, and `Make` beside it where `make` exists. A method is
/// written only where the friend constructs otherwise than the facet crate's
/// default, which validates through `try_construct`.
fn emit_facet_capability(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: &ProtocolFriend,
    facet: &FacetProtocol,
    capability: Capability,
    out: &mut EmittedProtocol,
) {
    let ProtocolHeader {
        konst,
        parameters,
        where_clause,
        ..
    } = header;
    let ty = &friend.ty;
    let target = &protocol.target;
    let cfg = friend.capability_cfgs.get(&capability);
    let mut implementation = |name: &str, methods: Option<TokenStream>| {
        let path = facet.path(name, target);
        quote_into! { &mut out.tokens =>
            #cfg
            #konst impl #parameters #path for #ty
            #where_clause {
                #methods
            }
        };
    };
    let Some(construction) = &protocol.construction
    else {
        let name = FacetProtocol::capability_trait(capability);
        return implementation(name, None);
    };
    match capability {
        Capability::Make => {
            if protocol.tries(capability) {
                let custom = custom_try_make(friend);
                let method = custom.then(|| {
                    return emit_friend_try_make(
                        protocol,
                        header,
                        Some(friend),
                        construction,
                        &mut out.try_make_friend,
                    );
                });
                implementation("TryMake", method);
            }
            if protocol.makes(capability) {
                let custom = custom_make(friend);
                let method = custom.then(|| {
                    return emit_friend_make(
                        protocol,
                        header,
                        Some(friend),
                        construction,
                        capability,
                    );
                });
                implementation("Make", method);
            }
        }
        Capability::Within | Capability::Rescale => {
            let make = protocol.makes(capability).then(|| {
                return emit_friend_make(
                    protocol,
                    header,
                    Some(friend),
                    construction,
                    capability,
                );
            });
            let name = FacetProtocol::capability_trait(capability);
            implementation(name, make)
        }
        _ => {
            let name = FacetProtocol::capability_trait(capability);
            implementation(name, None)
        }
    };
}

/// Whether `friend`'s `Make::make` is its own: it constructs through its
/// own constructor (`within`), reads its raw value with a range test
/// (`narrow`), or skips proven validation (`implied`). Otherwise the
/// provided one (the trait's, or under `external` the facet crate's
/// default) constructs.
fn custom_make(friend: &ProtocolFriend) -> bool {
    return friend.make_with.is_some()
        || friend.narrow.is_some()
        || friend.implied.is_some();
}

/// Whether `friend`'s `Make::try_make` is its own, as `custom_make` says
/// for `make`.
fn custom_try_make(friend: &ProtocolFriend) -> bool {
    return !matches!(friend.try_make_with, TryMakeWith::Target)
        || friend.narrow.is_some()
        || friend.implied.is_some();
}

/// `if IMPLIED { return ..; }`: `friend`'s value built without validation
/// where its domain proves it valid, as `wrap` returns it.
fn implied_branch(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: Option<&ProtocolFriend>,
    wrap: impl FnOnce(TokenStream) -> TokenStream,
) -> Option<TokenStream> {
    let Implied { holds, constructor } = friend?.implied.as_ref()?;
    let seal = protocol.seal_path(header);
    let conversion = protocol.conversion_name();
    let made = wrap(quote! {
        #constructor(<Self as #seal>::#conversion(self))
    });
    return Some(quote! {
        if #holds {
            return #made;
        }
    });
}

/// `let raw = ..;`: `self` converted through the seal, or read as
/// `friend.narrow` says, failing as `fail` says where it does not fit.
/// `None`: the `Make` trait's provided methods, which convert.
fn friend_raw(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: Option<&ProtocolFriend>,
    fail: impl FnOnce(&Narrow) -> TokenStream,
) -> TokenStream {
    if let Some(narrow) = friend.and_then(|it| it.narrow.as_ref()) {
        return narrow.raw(&protocol.relation, &fail(narrow));
    }
    let seal = protocol.seal_path(header);
    let conversion = protocol.conversion_name();
    return quote! {
        let __raw = <Self as #seal>::#conversion(self);
    };
}

/// A friend's `make`: through its own constructor (`within`) or the
/// validating one; a `Rescale` friend's rescales `self`. `None`: the `Make`
/// trait's provided `make`, which validates.
fn emit_friend_make(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: Option<&ProtocolFriend>,
    construction: &Construction,
    capability: Capability,
) -> TokenStream {
    let target = &protocol.target;
    let rescale = friend.and_then(|it| it.rescale.as_ref());
    if let (Capability::Rescale, Some(rescale)) = (capability, rescale) {
        let RescaleMake {
            raw,
            constructor,
            doc,
            panics,
        } = rescale;
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(*panics, Output::Unmarked);
        return quote! {
            #doc
            #[inline(always)]
            #track_caller
            fn make(self) -> #target {
                let __raw = #raw;
                return #constructor(__raw);
            }
        };
    }
    let raw = friend_raw(protocol, header, friend, |it| it.panic.clone());
    let panics = friend.map_or(construction.make_panics, |it| it.make_panics);
    let FnAttrs { track_caller, .. } = FnAttrs::of(panics, Output::Unmarked);
    let constructor = friend
        .and_then(|it| it.make_with.as_ref())
        .unwrap_or(&construction.or_panic);
    let doc = friend.and_then(|it| it.doc.as_ref());
    let sized = friend.is_none().then(provided_bound);
    let implied = implied_branch(protocol, header, friend, |it| it);
    return quote! {
        #doc
        #[inline(always)]
        #track_caller
        fn make(self) -> #target #sized {
            #implied
            #raw
            return #constructor(__raw);
        }
    };
}

/// A friend's `try_make`: the target's reporting constructor over its raw
/// value, or `Ok` of what `make` builds where that cannot fail. Through
/// `or_err` (`Reporting::Instead`) without `error = Name`, the error is the
/// rejected raw value. `None`: the `Make` trait's provided `try_make`,
/// through the reporting constructor.
fn emit_friend_try_make(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: Option<&ProtocolFriend>,
    construction: &Construction,
    try_make_friend: &mut bool,
) -> TokenStream {
    let target = &protocol.target;
    let error = protocol.error();
    let raw = friend_raw(protocol, header, friend, |it| {
        let rejected = &it.rejected;
        return quote! { return ::core::result::Result::Err(#rejected); };
    });
    let panics =
        friend.map_or(construction.try_make_panics, |it| it.try_make_panics);
    let FnAttrs { track_caller, .. } = FnAttrs::of(panics, Output::Unmarked);
    let try_make_with =
        friend.map_or(TryMakeWith::Target, |it| it.try_make_with);
    let make_with = friend.and_then(|it| it.make_with.as_ref());
    let reporting = match (try_make_with, &construction.reporting) {
        (TryMakeWith::Make, _) => None,
        (TryMakeWith::Target, Reporting::Instead(it)) => Some(it),
        (TryMakeWith::Target, Reporting::Beside(it)) => {
            *try_make_friend = true;
            Some(it)
        }
    };
    let body = match (reporting, &construction.reporting, &construction.error) {
        (None, ..) => {
            let constructor = make_with.unwrap_or(&construction.or_panic);
            quote! { ::core::result::Result::Ok(#constructor(__raw)) }
        }
        (Some(constructor), Reporting::Beside(_), _) => {
            quote! { #constructor(__raw) }
        }
        (Some(constructor), Reporting::Instead(_), Some(_)) => quote! {
            #constructor(::core::option::Option::Some(__raw))
        },
        (Some(constructor), Reporting::Instead(_), None) => quote! {
            match #constructor(::core::option::Option::Some(__raw)) {
                ::core::result::Result::Ok(__it @ _) => {
                    ::core::result::Result::Ok(__it)
                }
                ::core::result::Result::Err(_) => {
                    ::core::result::Result::Err(__raw)
                }
            }
        },
    };
    let doc = match try_make_with {
        TryMakeWith::Target => None,
        TryMakeWith::Make => friend.and_then(|it| it.doc.as_ref()),
    };
    let sized = friend.is_none().then(provided_bound);
    let implied = implied_branch(protocol, header, friend, |it| {
        return quote! { ::core::result::Result::Ok(#it) };
    });
    return quote! {
        #doc
        #[inline(always)]
        #track_caller
        fn try_make(
            self,
        ) -> ::core::result::Result<#target, #error> #sized {
            #implied
            #raw
            return #body;
        }
    };
}

/// The bound of a provided method that takes `self` by value.
fn provided_bound() -> TokenStream {
    return quote! { where Self: ::core::marker::Sized };
}

/// `friend`'s seal impl, then its capability impls.
fn emit_protocol_friend(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: &ProtocolFriend,
    out: &mut EmittedProtocol,
) {
    if let Some(body) = &friend.conversion {
        emit_seal_impl(
            protocol,
            header,
            &friend.ty,
            &friend.seal_cfg,
            friend.conversion_panics,
            body,
            &mut out.tokens,
        );
    }
    for (name, capability) in &friend.capabilities {
        emit_friend_capability(
            protocol,
            header,
            friend,
            name,
            *capability,
            out,
        );
    }
}
