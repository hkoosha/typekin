//! The settings `friend = …` and `mapped = …`, and the traits behind them.
//!
//! A friend is another type that can be used with yours:
//!
//! - `friend = Math for Port`: another typekin type or a primitive. It
//!   publishes its domain, so the compiler knows which values it can have.
//! - `mapped = Make for to_u32(User)`: any type. Your function turns it into a
//!   primitive, and the result is always checked. If it returns another integer
//!   than ours, it says so: `mapped = Make for to_u64(User) -> u64`.
//!
//! The words before `for` are capabilities. They say what the friend can be
//! used for:
//!
//! - `Make`: make a value of it, with `of` and `try_of`.
//! - `Math`: calculate with it. Includes `Make`, and also `Bit` for integers.
//! - `Bit`: use it for `&`, `|` and `^`. Includes `Make` for integers.
//! - `Rel`: compare with it.
//! - `Within`: every value of the friend is also valid here. The compiler
//!   proves that, so nothing has to be checked.
//! - `Rescale`: map its whole range onto ours, such as `0..=255` onto
//!   `0..=100`.
//!
//! # The generated traits
//!
//! Each capability is a trait of the facet module, and each friend implements
//! the traits it has (ADR 0024). A private token keeps the friends of two types
//! apart. The function `of` accepts every type that implements `Make`. The seal
//! is one more trait, which turns a friend into the primitive (the relation).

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
    quote,
    quote_spanned,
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
    WhereClause,
    bracketed,
};

use crate::machinery::facet::base::facet_item;
use crate::machinery::hide::anchor_path;
use crate::machinery::lib as zz;
use crate::machinery::lib::{
    FnAttrs,
    Konst,
    Named,
    Output,
    PathIdentity,
    assert_in_order,
};
use crate::machinery::runner::{
    MkErr,
    ToCollection,
    spelled,
};
use crate::machinery::values::Num;

/// A friend.
#[derive(Clone)]
pub(crate) struct Friend {
    /// Its type.
    pub(crate) ty: PathIdentity,
    /// What it can be used for.
    pub(crate) capabilities: BTreeSet<Ident>,
    /// Your function, if it was declared with `mapped`.
    pub(crate) conv: Option<Path>,
    /// The type after `->`. `None` if your function returns the primitive of
    /// this type.
    pub(crate) returns: Option<Path>,
}

/// The setting it was written in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Declaration {
    /// `friend = Port`
    Friend,
    /// `mapped = to_u32(User)`
    Mapped,
}

/// What a friend can be used for. The introduction explains each of them.
/// `#[typekin::friend]` also accepts other names, so a friend stores the names
/// and not this enum.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Capability {
    Make,
    Math,
    Bit,
    Rel,
    /// Every value is valid here. Only if the friend doesn't promise that its
    /// domain is right, its values are still checked.
    Within,
    /// Its range is mapped onto ours. Both ranges must have no gaps.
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

assert_in_order!(Capability::TABLE, 0);

impl Capability {
    /// The capability with this name.
    pub(crate) fn of(name: &Ident) -> Option<Self> {
        return Self::items().find(|it| *name == it.name());
    }

    /// Its name as code.
    pub(crate) fn ident(self) -> Ident {
        return format_ident!("{}", self.name());
    }
}

/// Which capabilities make sense for a kind of type, and the error messages for
/// all others.
pub(crate) struct CapabilityPolicy {
    /// Those that are known.
    accepts: &'static [Capability],
    /// What you get if you don't write any. If that is not allowed, the error
    /// message.
    defaults: Result<&'static [Capability], &'static str>,
    /// Capabilities that include others.
    implies: &'static [(Capability, &'static [Capability])],
    /// Those that are known but not possible here, and why.
    rejects: &'static [(Capability, &'static str)],
    /// Whether `mapped` can have a return type. If not, the error message.
    returns: Result<(), &'static str>,
    /// The error for all other names.
    unknown: &'static str,
}

/// All of them.
const EVERY_CAPABILITY: &[Capability] = &[
    Capability::Make,
    Capability::Math,
    Capability::Bit,
    Capability::Rel,
    Capability::Within,
    Capability::Rescale,
];

/// For integer types. `Bit` includes `Make`, because `0 | friend` makes a value
/// anyway.
pub(crate) const INTEGRAL: CapabilityPolicy = CapabilityPolicy {
    accepts: EVERY_CAPABILITY,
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
    returns: Ok(()),
    unknown: "unknown capability",
};

/// For float types. They have no bit operators, and `Rescale` would not be
/// exact.
pub(crate) const FLOAT: CapabilityPolicy = CapabilityPolicy {
    accepts: EVERY_CAPABILITY,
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
    returns: Err("only a conversion to an integer type declares its return \
        type; the function returns the primitive float"),
    unknown: "unknown capability",
};

/// For text types. They can only be made of a friend. `Rel` would do nothing,
/// so it is an error.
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
    returns: Err("only a conversion to an integer type declares its return \
        type; the function returns the text"),
    unknown: "unknown text capability",
};

const BITFLAG_ROOT_VALUE: &str = "bitflag root friends only support `Bit`; \
    declare value capabilities in `integral = [friend = ...]`";

/// For the enum of a bitflag. There, a friend can only be used in
/// `flag | friend`. Everything else belongs to the value type.
pub(crate) const BITFLAG_ROOT: CapabilityPolicy = CapabilityPolicy {
    accepts: EVERY_CAPABILITY,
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
        (Capability::Rel, BITFLAG_ROOT_VALUE),
    ],
    returns: Err(
        "a bitflag root friend declares no return type; the function \
        returns the primitive",
    ),
    unknown: "unknown capability",
};

impl CapabilityPolicy {
    /// Reads the setting: one friend, or a list. Each type can only be declared
    /// once.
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

    /// Stops the build if a capability is not possible for this kind of type.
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

    /// Stops the build if a capability is unknown. `Within` and `Rescale` are
    /// not possible with `mapped`, because typekin doesn't know what your
    /// function returns.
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
        if let Some(written) = &friend.returns {
            if let Err(message) = self.returns {
                return written.fail(message);
            }
            if !matches!(friend.returned(), Some(Num::Int(_))) {
                return written.fail(
                    "the return type of a conversion must be a primitive \
                    integer, such as `u64`",
                );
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

/// A name before `for`.
struct CapabilityName(Ident);

impl Parse for CapabilityName {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // `unsafe` is a keyword. It is read as a name, so that the error says
        // "unknown capability".
        if input.peek(Token![unsafe]) {
            let keyword = input.parse::<Token![unsafe]>()?;
            return Ok(Self(Ident::new("unsafe", keyword.span)));
        }

        return input.parse::<Ident>().map(Self);
    }
}

/// Reads the names before `for`. `None` if there are none.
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
        if capabilities.contains(&capability) {
            return capability.fail("duplicated capability");
        }
        capabilities.insert(capability);
        if !input.peek(Token![+]) {
            break;
        }
        input.parse::<Token![+]>()?;
    }
    input.parse::<Token![for]>()?;
    return Ok(Some(capabilities));
}

/// The names as text: `Make + Rel for `.
fn spelled_grant(grant: Option<&BTreeSet<Ident>>) -> String {
    let Some(grant) = grant
    else {
        return String::new();
    };
    let names = grant.iter().map(|it| it.to_string()).vec();
    return format!("{} for ", names.join(" + "));
}

impl Friend {
    /// Whether it has this capability.
    pub(crate) fn has(
        &self,
        capability: Capability,
    ) -> bool {
        return self.capabilities.contains(&capability.ident());
    }

    /// The name as you wrote it, for errors. `None` if it doesn't have this
    /// capability.
    pub(crate) fn capability(
        &self,
        capability: Capability,
    ) -> Option<&Ident> {
        return self
            .capabilities
            .iter()
            .find(|it| Capability::of(it) == Some(capability));
    }

    /// The type as code. A primitive gets its full path, so that a type of
    /// yours with the same name can't get in the way.
    pub(crate) fn ty_tokens(&self) -> TokenStream {
        return match primitive(self.ty.path()) {
            Some(num) => quote! { #num },
            None => anchor_path(self.ty.path()).to_token_stream(),
        };
    }

    /// The type as code, for reading its domain.
    pub(crate) fn source_path(&self) -> Path {
        return anchor_path(self.ty.path());
    }

    /// A method of the friend, such as `raw`. If the type has no such method,
    /// the error points to the friend.
    pub(crate) fn reader(
        &self,
        mut method: Ident,
    ) -> Ident {
        let span = self.ty.path().span();
        method.set_span(method.span().located_at(span));
        return method;
    }

    /// The primitive, if the friend is one.
    pub(crate) fn source_primitive(&self) -> Option<Num> {
        return primitive(self.ty.path());
    }

    /// The primitive that your function returns, if it was written after `->`.
    pub(crate) fn returned(&self) -> Option<Num> {
        return primitive(self.returns.as_ref()?);
    }

    /// The type as text, for messages.
    pub(crate) fn spelled(&self) -> String {
        return spelled(self.ty.path());
    }

    /// Reads one friend: `Make for Port`, `Make for to_u32(User)`, or
    /// `Make for to_u64(User) -> u64`.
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
                    {granted}function({ty})`; a type that publishes its \
                    own values is for `friend`: `friend = {granted}{ty}`"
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
        let returns = match conv.is_some() && input.peek(Token![->]) {
            true => {
                let _ = input.parse::<Token![->]>()?;
                Some(input.parse()?)
            }
            false => None,
        };
        let capabilities = grant.unwrap_or_else(|| {
            return defaults.iter().map(|it| it.ident()).collect();
        });

        return Ok(Self {
            ty: PathIdentity::new(ty),
            capabilities,
            conv,
            returns,
        });
    }
}

/// The code that makes sure that a friend with `Rel` is `Copy`. Comparing needs
/// that. Without this, the error would only appear when you use `==`.
pub(crate) fn assert_copy(
    ty: &TokenStream,
    span: Span,
) -> TokenStream {
    return quote_spanned! {span=>
        {
            const fn copy<T: ::core::marker::Copy>() {}
            copy::<#ty>();
        }
    };
}

/// The primitive with this name.
pub(crate) fn primitive(path: &Path) -> Option<Num> {
    return path.get_ident().and_then(|it| Num::of(it.to_string()));
}

/// Changes a friend. If it doesn't exist yet, it is added.
pub(crate) fn upsert_friend(
    friends: &mut BTreeSet<Friend>,
    key: Friend,
    edit: impl FnOnce(&mut Friend),
) {
    let mut friend = friends.take(&key).unwrap_or(key);
    edit(&mut friend);
    assert!(friends.insert(friend));
}

/// Whether any of them has this capability.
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
            returns: None,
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

/// A primitive as a friend.
impl From<Num> for Friend {
    fn from(it: Num) -> Self {
        return Self::from(&Ident::new(it.name(), Span::call_site()));
    }
}

/// A friend, with all the code that its traits need.
#[derive(Clone)]
pub(crate) struct ProtocolFriend {
    pub(crate) ty: Type,
    pub(crate) capabilities: Vec<Capability>,
    /// The code that turns it into the primitive.
    pub(crate) conversion: Option<TokenStream>,
    /// Whether that can panic.
    pub(crate) conversion_panics: bool,
    /// The `#[cfg(…)]` for this friend.
    pub(crate) seal_cfg: TokenStream,
    /// The `#[cfg(…)]` for single capabilities.
    pub(crate) capability_cfgs: BTreeMap<Capability, TokenStream>,
    /// The documentation of `make`. Only for `Within`, which can't fail.
    pub(crate) doc: Option<TokenStream>,
    /// The function that makes the value. `None` for the usual one, which
    /// checks it.
    pub(crate) make_with: Option<TokenStream>,
    /// The same for `try_make`.
    pub(crate) try_make_with: TryMakeWith,
    /// Whether `make` can panic.
    pub(crate) make_panics: bool,
    /// Whether `try_make` can panic.
    pub(crate) try_make_panics: bool,
    /// The code for `Rescale`.
    pub(crate) rescale: Option<RescaleMake>,
    /// For friends that have larger values than our primitive.
    pub(crate) narrow: Option<Narrow>,
    /// For friends that may need no check.
    pub(crate) implied: Option<Implied>,
}

/// The compiler finds out if all values of the friend are valid here. The macro
/// can't, because it only sees the name of the friend.
#[derive(Clone)]
pub(crate) struct Implied {
    /// The constant with the answer.
    pub(crate) holds: TokenStream,
    /// The function that makes a value without a check.
    pub(crate) constructor: TokenStream,
}

/// A friend that has larger values than our primitive, such as a `u32` for a
/// `u8`. Its value must be tested before `as` cuts it off. Otherwise 300 would
/// become 44, which may be valid.
#[derive(Clone)]
pub(crate) struct Narrow {
    /// The value of the friend, before it is converted.
    pub(crate) wide: TokenStream,
    /// The code that tests if it fits.
    pub(crate) fits: TokenStream,
    /// What `make` does if it doesn't fit.
    pub(crate) panic: TokenStream,
    /// The error of `try_make` that says that the value doesn't fit.
    pub(crate) rejected: TokenStream,
}

impl Narrow {
    /// The code that tests the value and converts it. `fail` is what happens if
    /// it doesn't fit.
    fn raw(
        &self,
        relation: &Type,
        fail: &TokenStream,
    ) -> TokenStream {
        let Self { wide, fits, .. } = self;
        return quote! {
            let wide = #wide;
            let raw = wide as #relation;
            if !(#fits) {
                #fail
            }
        };
    }
}

/// How `try_make` makes the value.
#[derive(Clone, Copy)]
pub(crate) enum TryMakeWith {
    /// With the function that checks it and returns an error.
    Target,
    /// Like `make`, because it can't fail.
    Make,
}

/// The code for `Rescale`.
#[derive(Clone)]
pub(crate) struct RescaleMake {
    /// The new value.
    pub(crate) raw: TokenStream,
    /// The function that makes our type of it.
    pub(crate) constructor: TokenStream,
    /// The documentation, which says why it can't fail.
    pub(crate) doc: TokenStream,
    /// Whether it can still panic. For example, if the friend doesn't promise
    /// that its domain is right, its value is tested.
    pub(crate) panics: bool,
}

/// The functions that make a value and check it.
pub(crate) struct Construction {
    /// The one that panics.
    pub(crate) or_panic: TokenStream,
    /// The one that returns an error.
    pub(crate) reporting: Reporting,
    /// The error type of the overlay `error`. `None` if the error is the value
    /// itself.
    pub(crate) error: Option<TokenStream>,
}

/// How an error is returned.
pub(crate) enum Reporting {
    /// There is no `make`, because nothing may panic (overlay `checked`).
    Instead(TokenStream),
    /// There are both `make` and `try_make`.
    Beside(TokenStream),
}

/// What a friend can have in the facet module. There, `TryMake` is a trait of
/// its own, because `Make` doesn't always exist.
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

    /// Its name.
    #[cfg(test)]
    #[testable::testable]
    fn name(self) -> &'static str {
        return match self {
            Self::TryMake => "TryMake",
            Self::Direct(it) => it.name(),
        };
    }
}

/// The traits of the facet module (ADR 0038).
#[derive(Clone)]
pub(crate) struct FacetProtocol {
    /// A type of its own for each of your types. It keeps their friends apart,
    /// and other code can't write its name.
    pub(crate) token: Ident,
}

impl FacetProtocol {
    /// The path of a trait for `target`.
    pub(crate) fn path(
        &self,
        name: &str,
        target: &dyn ToTokens,
    ) -> TokenStream {
        let path = facet_item(name);
        let token = &self.token;
        return quote! { #path<#target, #token> };
    }

    /// The token itself. It is `pub`, but nobody can reach it.
    pub(crate) fn declaration(&self) -> TokenStream {
        let token = &self.token;
        return quote! { pub struct #token; };
    }

    /// The path of a trait that only needs the token.
    pub(crate) fn tokened(
        &self,
        name: &str,
    ) -> TokenStream {
        let path = facet_item(name);
        let token = &self.token;
        return quote! { #path<#token> };
    }

    /// `TryMake` for `target`, but only for friends that it rejects with this
    /// error.
    pub(crate) fn try_make_bound(
        &self,
        target: &dyn ToTokens,
        rejection: &dyn ToTokens,
    ) -> TokenStream {
        let path = facet_item("TryMake");
        let token = &self.token;
        return quote! { #path<#target, #token, Rejection = #rejection> };
    }
}

/// Everything that is needed to write the impls.
pub(crate) struct Protocol {
    /// Your type.
    pub(crate) target: TokenStream,
    pub(crate) generics: syn::Generics,
    /// The primitive that friends are turned into.
    pub(crate) relation: Type,
    pub(crate) friends: Vec<ProtocolFriend>,
    /// The code that turns your type itself into the primitive.
    pub(crate) target_conversion: Option<TokenStream>,
    /// How values are made. `None` if friends can't make any.
    pub(crate) construction: Option<Construction>,
    /// Whether everything is `const`.
    pub(crate) konst: bool,
    pub(crate) facet: FacetProtocol,
}

/// Parts that every impl needs.
struct ProtocolHeader<'a> {
    konst: Option<TokenStream>,
    parameters: ImplGenerics<'a>,
    where_clause: Option<&'a WhereClause>,
}

impl<'a> ProtocolHeader<'a> {
    /// Prepares them.
    fn new(protocol: &'a Protocol) -> Self {
        let (parameters, _, where_clause) = protocol.generics.split_for_impl();

        return Self {
            konst: Konst::konst(protocol.konst),
            parameters,
            where_clause,
        };
    }
}

impl Protocol {
    /// The path of the seal.
    fn seal_path(&self) -> TokenStream {
        return self.facet.path("Seal", &self.target);
    }

    /// Whether the trait of this capability has a method `make`.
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

    /// The error type of `try_make`: the one of the overlay `error`, or the value. If
    /// the value of the friend may not fit, there may be none to return, so it
    /// is an `Option`.
    fn rejection(
        &self,
        friend: &ProtocolFriend,
    ) -> TokenStream {
        let relation = &self.relation;
        let error = self.construction.as_ref().and_then(|it| it.error.as_ref());
        return match error {
            Some(error) => quote! { #error },
            None if friend.narrow.is_some() => {
                quote! { ::core::option::Option<#relation> }
            }
            None => quote! { #relation },
        };
    }
}

/// The code of all impls. `try_make_friend` says whether it uses a
/// certain helper function, which must then be written too.
pub(crate) struct EmittedProtocol {
    pub(crate) tokens: TokenStream,
    pub(crate) try_make_friend: bool,
}

/// Writes all of it.
pub(crate) fn emit_protocol(protocol: Protocol) -> EmittedProtocol {
    let header = ProtocolHeader::new(&protocol);
    let mut out = EmittedProtocol {
        tokens: protocol.facet.declaration(),
        try_make_friend: false,
    };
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

/// The seal for one type.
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
    let seal = protocol.seal_path();
    let relation = &protocol.relation;
    let FnAttrs { track_caller, .. } = FnAttrs::of(panics, Output::Unmarked);

    out.extend(quote! {
        #cfg
        #konst impl #parameters #seal for #ty
        #where_clause {
            #[inline(always)]
            #track_caller
            fn conversion(self) -> #relation {
                #body
            }
        }
    });
}

/// One capability of a friend. Every friend says what its error is, so it has its
/// own `try_make`. But `make` has a default that checks the value, and only
/// friends that need something else get their own.
fn emit_friend_capability(
    protocol: &Protocol,
    header: &ProtocolHeader,
    friend: &ProtocolFriend,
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
        let path = protocol.facet.path(name, target);
        out.tokens.extend(quote! {
            #cfg
            #konst impl #parameters #path for #ty
            #where_clause {
                #methods
            }
        });
    };
    let Some(construction) = &protocol.construction
    else {
        return implementation(capability.name(), None);
    };
    if capability == Capability::Make {
        let method = emit_friend_try_make(
            protocol,
            friend,
            construction,
            &mut out.try_make_friend,
        );
        implementation("TryMake", Some(method));
        if !protocol.makes(capability) {
            return;
        }
    }
    let custom = capability != Capability::Make || custom_make(friend);
    let method = (protocol.makes(capability) && custom).then(|| {
        return emit_friend_make(protocol, friend, construction, capability);
    });
    implementation(capability.name(), method);
}

/// Whether the friend needs its own `make`.
fn custom_make(friend: &ProtocolFriend) -> bool {
    return friend.make_with.is_some()
        || friend.narrow.is_some()
        || friend.implied.is_some();
}

/// Whether the friend needs its own `try_make`.
fn custom_try_make(friend: &ProtocolFriend) -> bool {
    return !matches!(friend.try_make_with, TryMakeWith::Target)
        || friend.narrow.is_some()
        || friend.implied.is_some();
}

/// The code that skips the check if all values of the friend are valid. `wrap`
/// turns the value into what is returned.
fn implied_branch(
    protocol: &Protocol,
    friend: &ProtocolFriend,
    wrap: impl FnOnce(TokenStream) -> TokenStream,
) -> Option<TokenStream> {
    let Implied { holds, constructor } = friend.implied.as_ref()?;
    let seal = protocol.seal_path();
    let made = wrap(quote! {
        #constructor(<Self as #seal>::conversion(self))
    });
    return Some(quote! {
        if #holds {
            return #made;
        }
    });
}

/// The code that turns the friend into the primitive. `fail` is what happens if
/// its value is too large.
fn friend_raw(
    protocol: &Protocol,
    friend: &ProtocolFriend,
    fail: impl FnOnce(&Narrow) -> TokenStream,
) -> TokenStream {
    if let Some(narrow) = &friend.narrow {
        return narrow.raw(&protocol.relation, &fail(narrow));
    }
    let seal = protocol.seal_path();
    return quote! {
        let raw = <Self as #seal>::conversion(self);
    };
}

/// The method `make`.
fn emit_friend_make(
    protocol: &Protocol,
    friend: &ProtocolFriend,
    construction: &Construction,
    capability: Capability,
) -> TokenStream {
    let target = &protocol.target;
    if let (Capability::Rescale, Some(rescale)) = (capability, &friend.rescale)
    {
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
                let raw = #raw;
                return #constructor(raw);
            }
        };
    }
    let raw = friend_raw(protocol, friend, |it| it.panic.clone());
    let FnAttrs { track_caller, .. } =
        FnAttrs::of(friend.make_panics, Output::Unmarked);
    let constructor =
        friend.make_with.as_ref().unwrap_or(&construction.or_panic);
    let doc = &friend.doc;
    let implied = implied_branch(protocol, friend, |it| it);
    return quote! {
        #doc
        #[inline(always)]
        #track_caller
        fn make(self) -> #target {
            #implied
            #raw
            return #constructor(raw);
        }
    };
}

/// The method `try_make`.
fn emit_friend_try_make(
    protocol: &Protocol,
    friend: &ProtocolFriend,
    construction: &Construction,
    try_make_friend: &mut bool,
) -> TokenStream {
    let target = &protocol.target;
    let error = protocol.rejection(friend);
    let raw = friend_raw(protocol, friend, |it| {
        let rejected = &it.rejected;
        return quote! { return ::core::result::Result::Err(#rejected); };
    });
    let FnAttrs { track_caller, .. } =
        FnAttrs::of(friend.try_make_panics, Output::Unmarked);
    if !custom_try_make(friend) {
        let typekin = facet_item("Typekin");
        let seal = protocol.seal_path();
        return quote! {
            type Rejection = #error;

            #[inline(always)]
            #track_caller
            fn try_make(
                self,
            ) -> ::core::result::Result<#target, #error> {
                return <#target as #typekin>::try_construct(
                    <Self as #seal>::conversion(self),
                );
            }
        };
    }
    let reporting = match (friend.try_make_with, &construction.reporting) {
        (TryMakeWith::Make, _) => None,
        (TryMakeWith::Target, Reporting::Instead(it)) => Some(it),
        (TryMakeWith::Target, Reporting::Beside(it)) => {
            *try_make_friend = true;
            Some(it)
        }
    };
    // Whether the error is `Some` of the value.
    let optional = construction.error.is_none() && friend.narrow.is_some();
    let body = match (reporting, &construction.reporting) {
        (None, _) => {
            let constructor =
                friend.make_with.as_ref().unwrap_or(&construction.or_panic);
            quote! { ::core::result::Result::Ok(#constructor(raw)) }
        }
        (Some(constructor), Reporting::Beside(_)) if optional => quote! {
            match #constructor(raw) {
                ::core::result::Result::Ok(it) => {
                    ::core::result::Result::Ok(it)
                }
                ::core::result::Result::Err(_) => {
                    ::core::result::Result::Err(
                        ::core::option::Option::Some(raw),
                    )
                }
            }
        },
        (Some(constructor), Reporting::Beside(_)) => {
            quote! { #constructor(raw) }
        }
        (Some(constructor), Reporting::Instead(_))
            if optional || construction.error.is_some() =>
        {
            quote! { #constructor(::core::option::Option::Some(raw)) }
        }
        (Some(constructor), Reporting::Instead(_)) => quote! {
            match #constructor(::core::option::Option::Some(raw)) {
                ::core::result::Result::Ok(it) => {
                    ::core::result::Result::Ok(it)
                }
                ::core::result::Result::Err(_) => {
                    ::core::result::Result::Err(raw)
                }
            }
        },
    };
    let doc = match friend.try_make_with {
        TryMakeWith::Target => None,
        TryMakeWith::Make => friend.doc.as_ref(),
    };
    let implied = implied_branch(protocol, friend, |it| {
        return quote! { ::core::result::Result::Ok(#it) };
    });
    return quote! {
        type Rejection = #error;

        #doc
        #[inline(always)]
        #track_caller
        fn try_make(
            self,
        ) -> ::core::result::Result<#target, #error> {
            #implied
            #raw
            return #body;
        }
    };
}

/// All impls of a friend.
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
    for capability in &friend.capabilities {
        emit_friend_capability(protocol, header, friend, *capability, out);
    }
}
