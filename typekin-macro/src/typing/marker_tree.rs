//! Marker types: empty types that only say something to the compiler.
//!
//! ```text
//! #[typekin::tree(Open, Closed { Locked, Unlocked })]
//! trait State {}
//! ```
//!
//! This becomes the following code:
//!
//! ```text
//! struct Open;
//! struct Locked;
//! struct Unlocked;
//! trait Closed: State {}
//! ```
//!
//! A name with braces is a trait (a branch), and all others are structs
//! (leaves). `Locked` implements `Closed` and `State`, so a `Door<S: Closed>`
//! can only be locked or unlocked. As long as `State` is private, nobody else
//! can add a type.
//!
//! The other macros have the same as a setting:
//! `tree = State { Open, Closed }`. There, a private trait is added.
//!
//! # Associated types
//!
//! A leaf can also name another type:
//!
//! ```text
//! Side { type Other = Left <-> Right }
//! ```
//!
//! Here, `Left::Other` is `Right` and the other way round. The long form is
//! `Left { type Other = Right; }`. The trait `Side` gets `type Other`, even if
//! you don't write it (`infer`).

use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::Debug;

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
use syn::punctuated::Punctuated;
use syn::{
    Attribute,
    ItemTrait,
    Token,
    Type,
    TypeParamBound,
    Visibility,
    braced,
    bracketed,
    parse_quote,
};

use crate::zmachinery::flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::hide::{
    Anchor,
    Embedded,
    EmbeddedTree,
    inner_visibility,
};
use crate::zmachinery::lib::{
    self as zz,
    Named as _,
    assert_in_order,
};
use crate::zmachinery::quote::{
    Readable,
    quote,
};
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
};

/// A tree as you wrote it.
#[derive(Clone)]
pub(crate) struct Cfg {
    /// The names at the top.
    nodes: Vec<Node>,
    /// Which derives are on.
    flags: TreeFlags,
}

impl Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter
            .debug_struct("MarkerTreeCfg")
            .finish_non_exhaustive();
    }
}

/// Which derives are on.
pub(crate) type TreeFlags = Flags<TreeFlag>;

/// Everything that can be in `without = …`: the derives of the structs. Also
/// `human_readable`, which is only allowed in `#[typekin::tree]`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TreeFlag {
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    /// Leaves out the `__` in front of generated names, so that the generated
    /// code is easier to read.
    HumanReadable,
}

impl Flag for TreeFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Clone, "clone"),
        FlagRow::on(Self::Copy, "copy"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::on(Self::Default, "default"),
        FlagRow::on(Self::PartialEq, "partial_eq"),
        FlagRow::on(Self::Eq, "eq"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::PartialOrd, "partial_ord"),
        FlagRow::on(Self::Ord, "ord"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

assert_in_order!(<TreeFlag as Flag>::ROWS, flag);

impl TreeFlag {
    /// Which derive needs another one: there is no `Copy` without `Clone`.
    const REQUIRES: &'static [(Self, Self)] = &[
        (Self::Copy, Self::Clone),
        (Self::Eq, Self::PartialEq),
        (Self::PartialOrd, Self::PartialEq),
        (Self::Ord, Self::Eq),
        (Self::Ord, Self::PartialOrd),
    ];

    /// The path of the trait. The derive has the same one.
    fn path(self) -> Option<TokenStream> {
        return Some(match self {
            Self::Clone => quote! { ::core::clone::Clone },
            Self::Copy => quote! { ::core::marker::Copy },
            Self::Debug => quote! { ::core::fmt::Debug },
            Self::Default => quote! { ::core::default::Default },
            Self::PartialEq => quote! { ::core::cmp::PartialEq },
            Self::Eq => quote! { ::core::cmp::Eq },
            Self::Hash => quote! { ::core::hash::Hash },
            Self::PartialOrd => quote! { ::core::cmp::PartialOrd },
            Self::Ord => quote! { ::core::cmp::Ord },
            Self::HumanReadable => return None,
        });
    }
}

/// One name in the tree.
#[derive(Clone)]
struct Node {
    docs: Vec<Attribute>,
    /// Its visibility. If you don't write one, it is that of the parent.
    visibility: Visibility,
    ident: Ident,
    kind: NodeKind,
}

/// Whether it is a struct or a trait.
#[derive(Clone)]
enum NodeKind {
    /// A struct, and its associated types.
    Leaf(Vec<Binding>),
    /// A trait: its associated types, and what is in the braces.
    Branch {
        declarations: Vec<Declaration>,
        children: Vec<Node>,
    },
}

/// `type Other = Right;` in a struct.
#[derive(Clone)]
struct Binding {
    name: Ident,
    value: Type,
}

/// `type Other: Copy` in a trait.
#[derive(Clone)]
struct Declaration {
    docs: Vec<Attribute>,
    name: Ident,
    /// What comes after the colon. `None` if it was written as
    /// `Left <-> Right`. Then the bound makes sure that the other type points
    /// back.
    bounds: Option<Punctuated<TypeParamBound, Token![+]>>,
}

/// One thing in braces.
enum Entry {
    /// Another name.
    Node(Node),
    /// `type Other = Right;`
    Binding(Box<Binding>),
    /// `type Other: Copy`
    Declaration(Declaration),
    /// `type Other = Left <-> Right`
    Pairs(Declaration, Vec<(PairMember, PairMember)>),
}

/// One side of `Left <-> Right`. It also makes a struct.
#[derive(Clone)]
struct PairMember {
    docs: Vec<Attribute>,
    visibility: Visibility,
    ident: Ident,
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_entries(input, true);
    }
}

/// Reads documentation. Other attributes are not allowed.
fn parse_docs(input: ParseStream) -> syn::Result<Vec<Attribute>> {
    let attributes = input.call(Attribute::parse_outer)?;
    if let Some(other) = attributes.iter().find(|it| !it.path().is_ident("doc"))
    {
        return other.fail("marker tree nodes accept only doc comments");
    }
    return Ok(attributes);
}

impl Parse for PairMember {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return Ok(Self {
            docs: parse_docs(input)?,
            visibility: input.parse()?,
            ident: input.parse()?,
        });
    }
}

/// Reads `Left <-> Right`.
fn parse_pair(input: ParseStream) -> syn::Result<(PairMember, PairMember)> {
    let lhs = input.parse::<PairMember>()?;
    if !peeks_arrow(input) {
        return Err(input.error("expected `<->`"));
    }
    input.parse::<Token![<]>()?;
    input.parse::<Token![->]>()?;
    let rhs = input.parse::<PairMember>()?;
    return Ok((lhs, rhs));
}

/// Whether `<->` comes next.
fn peeks_arrow(input: ParseStream) -> bool {
    return input.peek(Token![<]) && input.peek2(Token![->]);
}

/// Whether something like `Left <->` comes next.
fn starts_pair(input: ParseStream) -> bool {
    let fork = input.fork();
    return fork.parse::<PairMember>().is_ok() && peeks_arrow(&fork);
}

impl Entry {
    /// Reads one thing in braces.
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let docs = parse_docs(input)?;
        if !input.peek(Token![type]) {
            let mut node = input.parse::<Node>()?;
            node.docs = docs;
            return Ok(Self::Node(node));
        }

        input.parse::<Token![type]>()?;
        let name: Ident = input.parse()?;
        if input.peek(Token![=]) {
            input.parse::<Token![=]>()?;
            if let Some(pairs) = Self::parse_pairs(input)? {
                let declaration = Declaration {
                    docs,
                    name,
                    bounds: None,
                };
                return Ok(Self::Pairs(declaration, pairs));
            }
            let value: Type = input.parse()?;
            input.parse::<Token![;]>()?;
            return Ok(Self::Binding(Box::new(Binding { name, value })));
        }

        let bounds = if input.peek(Token![:]) {
            input.parse::<Token![:]>()?;
            Punctuated::parse_separated_nonempty(input)?
        }
        else {
            Punctuated::new()
        };
        return Ok(Self::Declaration(Declaration {
            docs,
            name,
            bounds: Some(bounds),
        }));
    }

    /// Reads one pair, or a list such as `[A <-> B, C <-> D]`. `None` if it is
    /// an ordinary type.
    fn parse_pairs(
        input: ParseStream
    ) -> syn::Result<Option<Vec<(PairMember, PairMember)>>> {
        if !input.peek(syn::token::Bracket) {
            return match starts_pair(input) {
                true => Ok(Some(vec![parse_pair(input)?])),
                false => Ok(None),
            };
        }
        let fork = input.fork();
        let content;
        let _ = bracketed!(content in fork);
        if !content.is_empty() && !starts_pair(&content) {
            // An array type, such as `[u8; 3]`.
            return Ok(None);
        }
        let content;
        let _ = bracketed!(content in input);
        let pairs = content.parse_terminated(parse_pair, Token![,])?;
        return Ok(Some(pairs.into_iter().vec()));
    }
}

impl Parse for Node {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let docs = parse_docs(input)?;
        let visibility: Visibility = input.parse()?;
        let ident: Ident = input.parse()?;
        if !input.peek(syn::token::Brace) {
            return Ok(Self {
                docs,
                visibility,
                ident,
                kind: NodeKind::Leaf(Vec::new()),
            });
        }

        let content;
        let _ = braced!(content in input);
        let mut entries = Vec::new();
        while !content.is_empty() {
            let entry = Entry::parse(&content)?;
            let binding = matches!(entry, Entry::Binding(_));
            entries.push(entry);
            if !binding && !content.is_empty() {
                content.parse::<Token![,]>()?;
            }
        }

        return Ok(Self {
            docs,
            visibility,
            kind: NodeKind::of(&ident, entries)?,
            ident,
        });
    }
}

impl NodeKind {
    /// Makes a struct or a trait of what is in the braces. Only `type … = …;`
    /// makes a struct.
    fn of(
        ident: &Ident,
        entries: Vec<Entry>,
    ) -> syn::Result<Self> {
        if !entries.is_empty()
            && entries.iter().all(|it| matches!(it, Entry::Binding(_)))
        {
            let bindings = entries.into_iter().filter_map(|it| match it {
                Entry::Binding(binding) => Some(*binding),
                _ => None,
            });
            return Ok(Self::Leaf(bindings.vec()));
        }

        let mut declarations = Vec::new();
        let mut children = Vec::new();
        for entry in entries {
            match entry {
                Entry::Node(node) => children.push(node),
                Entry::Declaration(declaration) => {
                    declarations.push(declaration);
                }
                Entry::Pairs(declaration, pairs) => {
                    children.extend(Node::paired(&declaration.name, pairs));
                    declarations.push(declaration);
                }
                Entry::Binding(binding) => {
                    return binding.name.fail(
                        "a node holds either children or `type NAME = \
                        TYPE;` bindings",
                    );
                }
            }
        }
        if children.is_empty() {
            return ident
                .fail("marker tree branches require at least one child");
        }
        return Ok(Self::Branch {
            declarations,
            children,
        });
    }
}

impl Node {
    /// The two structs of each pair. `A <-> A` is a single one that points to
    /// itself.
    fn paired(
        name: &Ident,
        pairs: Vec<(PairMember, PairMember)>,
    ) -> Vec<Self> {
        let leaf = |member: PairMember, other: &Ident| {
            return Self {
                docs: member.docs,
                visibility: member.visibility,
                ident: member.ident,
                kind: NodeKind::Leaf(vec![
                    Binding {
                        name: name.clone(),
                        value: parse_quote! { #other },
                    },
                ]),
            };
        };

        let mut leaves = Vec::new();
        for (lhs, rhs) in pairs {
            if lhs.ident == rhs.ident {
                let ident = lhs.ident.clone();
                leaves.push(leaf(lhs, &ident));
                continue;
            }
            let (lhs_ident, rhs_ident) = (lhs.ident.clone(), rhs.ident.clone());
            leaves.push(leaf(lhs, &rhs_ident));
            leaves.push(leaf(rhs, &lhs_ident));
        }
        return leaves;
    }
}

impl Cfg {
    /// Reads the setting `tree = …` of other macros: one name, or a list with
    /// `[…]`.
    pub(crate) fn parse_attribute(input: ParseStream) -> syn::Result<Self> {
        if !input.peek(syn::token::Bracket) {
            let node = input.parse::<Node>()?;
            return Self::from_parts(
                vec![node],
                FlagSettings::default(),
                input.span(),
            );
        }

        let content;
        let _ = bracketed!(content in input);
        return Self::parse_entries(&content, false);
    }

    /// Reads names and flags. `standalone` is `true` for `#[typekin::tree]`,
    /// which has one more flag.
    fn parse_entries(
        input: ParseStream,
        standalone: bool,
    ) -> syn::Result<Self> {
        let mut nodes = Vec::new();
        let mut settings = FlagSettings::default();
        let mut with = None;
        let mut without = None;
        while !input.is_empty() {
            if input.peek2(Token![=]) {
                let key: Ident = input.parse()?;
                let (on, seen) = match zz::Key::of(&key.to_string()) {
                    Some(zz::Key::With) if standalone => (true, &mut with),
                    Some(zz::Key::Without) => (false, &mut without),
                    _ => return key.span().fail("unknown attribute"),
                };
                if seen.replace(key.span()).is_some() {
                    return key.span().fail("duplicated arg");
                }
                input.parse::<Token![=]>()?;
                settings.parse(input, on)?;
            }
            else {
                nodes.push(input.parse::<Node>()?);
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }

        for row in TreeFlag::ROWS {
            let Some((on, span)) = settings.flag(row.flag)
            else {
                continue;
            };
            if row.flag == TreeFlag::HumanReadable {
                if !standalone {
                    return span.fail(
                        "`human_readable` belongs on the enclosing type",
                    );
                }
            }
            else if on {
                return span
                    .fail("tree derives can only be removed with `without`");
            }
        }
        return Self::from_parts(nodes, settings, input.span());
    }

    /// Checks the flags. It is an error to turn off `Clone` but not `Copy`.
    fn from_parts(
        nodes: Vec<Node>,
        settings: FlagSettings<TreeFlag>,
        span: Span,
    ) -> syn::Result<Self> {
        if nodes.is_empty() {
            return Err(syn::Error::new(
                span,
                "marker tree requires at least one node",
            ));
        }

        let mut flags = TreeFlags::default();
        settings.apply(&mut flags);
        flags.check_requires(TreeFlag::REQUIRES, |_, needed| {
            let (_, removed) = settings
                .flag(needed)
                .expect("only `without` turns a tree flag off");
            return removed;
        })?;

        return Ok(Self { nodes, flags });
    }

    /// Checks the whole tree and prepares it. `seal` is the private trait.
    fn resolve(
        &self,
        visibility: &Visibility,
        seal: &Ident,
    ) -> syn::Result<Vec<EmittedNode>> {
        let root = vec![seal.clone()];
        let mut names = BTreeSet::from([seal.clone()]);
        let mut chains = BTreeMap::new();
        for node in &self.nodes {
            node.index(&root, &mut names, &mut chains)?;
        }

        let mut emitted = Vec::new();
        for node in &self.nodes {
            node.resolve(visibility, &root, &[], &chains, &mut emitted)?;
        }
        return Ok(emitted);
    }
}

/// For each struct, the names of all traits above it.
type Chains = BTreeMap<String, Vec<Ident>>;

/// Associated types that are known in a trait, and which trait declares each of
/// them.
type Declared = Vec<(Ident, Ident)>;

impl Node {
    /// Collects all names. It is an error if one is used twice.
    fn index(
        &self,
        ancestors: &[Ident],
        names: &mut BTreeSet<Ident>,
        chains: &mut Chains,
    ) -> syn::Result<()> {
        if !names.insert(self.ident.clone()) {
            return self.ident.fail("duplicated marker tree node");
        }
        match &self.kind {
            NodeKind::Leaf(_) => {
                chains.insert(self.ident.to_string(), ancestors.to_vec());
            }
            NodeKind::Branch { children, .. } => {
                let mut ancestors = ancestors.to_vec();
                ancestors.push(self.ident.clone());
                for child in children {
                    child.index(&ancestors, names, chains)?;
                }
            }
        }
        return Ok(());
    }

    /// Prepares this name and everything in its braces.
    fn resolve(
        &self,
        parent_visibility: &Visibility,
        ancestors: &[Ident],
        declared: &[(Ident, Ident)],
        chains: &Chains,
        emitted: &mut Vec<EmittedNode>,
    ) -> syn::Result<()> {
        let visibility = match &self.visibility {
            Visibility::Inherited => parent_visibility.clone(),
            visibility => visibility.clone(),
        };
        let mut node = EmittedNode {
            docs: self.docs.clone(),
            visibility: visibility.clone(),
            ident: self.ident.clone(),
            ancestors: ancestors.to_vec(),
            branch: None,
            bindings: Vec::new(),
        };

        let (declarations, children) = match &self.kind {
            NodeKind::Leaf(bindings) => {
                node.bindings = self.bind(bindings, ancestors, declared)?;
                emitted.push(node);
                return Ok(());
            }
            NodeKind::Branch {
                declarations,
                children,
            } => (declarations, children),
        };

        let mut declared = declared.to_vec();
        let mut own = Vec::new();
        for declaration in declarations {
            self.declare(&mut declared, &mut own, declaration.clone())?;
        }
        for declaration in Self::infer(children, &declared, chains) {
            self.declare(&mut declared, &mut own, declaration)?;
        }
        node.branch = Some(own);
        emitted.push(node);

        let mut ancestors = ancestors.to_vec();
        ancestors.push(self.ident.clone());
        for child in children {
            child.resolve(
                &visibility,
                &ancestors,
                &declared,
                chains,
                emitted,
            )?;
        }
        return Ok(());
    }

    /// Adds an associated type to this trait. It is an error if it already
    /// exists here or further up.
    fn declare(
        &self,
        declared: &mut Declared,
        own: &mut Vec<Declaration>,
        declaration: Declaration,
    ) -> syn::Result<()> {
        let name = &declaration.name;
        if let Some((_, owner)) = declared.iter().find(|(it, _)| it == name) {
            return match owner == &self.ident {
                true => name.fail(format!("duplicated `type {name}`")),
                false => name.fail(format!(
                    "`type {name}` is already declared by `{owner}`"
                )),
            };
        }
        declared.push((name.clone(), self.ident.clone()));
        own.push(declaration);
        return Ok(());
    }

    /// The associated types that you didn't declare. The macro finds them by
    /// looking at the structs.
    fn infer(
        children: &[Self],
        declared: &[(Ident, Ident)],
        chains: &Chains,
    ) -> Vec<Declaration> {
        let mut values = Vec::<(Ident, Vec<(&Ident, &Type)>)>::new();
        for child in children {
            let NodeKind::Leaf(bindings) = &child.kind
            else {
                continue;
            };
            for binding in bindings {
                if declared.iter().any(|(name, _)| name == &binding.name) {
                    continue;
                }
                let value = (&child.ident, &binding.value);
                match values.iter_mut().find(|(name, _)| name == &binding.name)
                {
                    Some((_, bound)) => bound.push(value),
                    None => values.push((binding.name.clone(), vec![value])),
                }
            }
        }

        return values
            .into_iter()
            .map(|(name, bound)| Declaration {
                docs: Vec::new(),
                bounds: Some(Self::common_bound(&bound, chains)),
                name,
            })
            .vec();
    }

    /// The bound for such a type: the lowest trait that all of the used types
    /// share. There is none if one of them is not from this tree.
    fn common_bound(
        values: &[(&Ident, &Type)],
        chains: &Chains,
    ) -> Punctuated<TypeParamBound, Token![+]> {
        let mut common: Option<Vec<Ident>> = None;
        for (leaf, value) in values {
            let target = match zz::peeled(value) {
                Type::Path(path) if path.qself.is_none() => {
                    path.path.get_ident()
                }
                _ => None,
            };
            let Some(target) = target
            else {
                return Punctuated::new();
            };
            let target = if target == "Self" { *leaf } else { target };
            let Some(chain) = chains.get(&target.to_string())
            else {
                return Punctuated::new();
            };
            common = Some(match common {
                None => chain.clone(),
                Some(prefix) => prefix
                    .into_iter()
                    .zip(chain)
                    .take_while(|(lhs, rhs)| lhs == *rhs)
                    .map(|(lhs, _)| lhs)
                    .vec(),
            });
        }
        let deepest = common
            .and_then(|it| it.last().cloned())
            .expect("leaf chains start at the seal");
        return parse_quote! { #deepest };
    }

    /// Assigns the associated types of a struct to the traits that declare
    /// them. Each one must be there exactly once.
    fn bind(
        &self,
        bindings: &[Binding],
        ancestors: &[Ident],
        declared: &[(Ident, Ident)],
    ) -> syn::Result<Vec<Vec<Binding>>> {
        let leaf = &self.ident;
        for (index, binding) in bindings.iter().enumerate() {
            let name = &binding.name;
            if bindings[..index].iter().any(|it| &it.name == name) {
                return name.fail(format!("duplicated `type {name}`"));
            }
            if !declared.iter().any(|(it, _)| it == name) {
                return name.fail(format!(
                    "`type {name}` needs a branch above `{leaf}` to declare it"
                ));
            }
        }
        for (name, owner) in declared {
            if !bindings.iter().any(|it| &it.name == name) {
                return leaf.fail(format!(
                    "`{leaf}` needs `type {name}`, declared by `{owner}`"
                ));
            }
        }

        return Ok(ancestors
            .iter()
            .map(|ancestor| {
                return declared
                    .iter()
                    .filter(|(_, owner)| owner == ancestor)
                    .filter_map(|(name, _)| {
                        bindings.iter().find(|it| &it.name == name).cloned()
                    })
                    .vec();
            })
            .vec());
    }
}

/// Where the code goes. Next to the trait (`Standalone`), or into the private
/// module of another type (`Hidden`). `InPlace` is only used by tests.
#[derive(Clone, Copy)]
enum Placement<'a> {
    Standalone,
    InPlace,
    Hidden(&'a Anchor),
}

impl Placement<'_> {
    /// How a type has to be written there.
    fn ty(
        self,
        ty: &Type,
    ) -> TokenStream {
        return match self {
            Self::Hidden(anchor) => anchor.ty(ty).into_token_stream(),
            Self::Standalone | Self::InPlace => ty.into_token_stream(),
        };
    }

    /// `bounds` as the items name them.
    fn bounds(
        self,
        bounds: &Punctuated<TypeParamBound, Token![+]>,
    ) -> TokenStream {
        return match self {
            Self::Hidden(anchor) => {
                let bounds = bounds.iter().map(|it| anchor.bound(it));
                quote! { #(#bounds)+* }
            }
            Self::Standalone | Self::InPlace => bounds.into_token_stream(),
        };
    }

    /// It is fine if some of the names are not used.
    fn lints(self) -> Option<TokenStream> {
        return match self {
            Self::Standalone => None,
            Self::InPlace | Self::Hidden(_) => {
                Some(quote! { #[allow(dead_code)] })
            }
        };
    }
}

/// A name that is ready to be written.
struct EmittedNode {
    docs: Vec<Attribute>,
    visibility: Visibility,
    ident: Ident,
    /// All traits above it.
    ancestors: Vec<Ident>,
    /// The associated types of a trait. `None` for a struct.
    branch: Option<Vec<Declaration>>,
    /// The associated types of a struct, for each of the traits above.
    bindings: Vec<Vec<Binding>>,
}

impl EmittedNode {
    /// The code of all names.
    fn emit_definitions(
        nodes: &[Self],
        placement: Placement<'_>,
        flags: TreeFlags,
    ) -> TokenStream {
        let traits = flags.iter().filter_map(TreeFlag::path).vec();
        let branches = nodes.iter().filter_map(|node| {
            let declarations = node.branch.as_ref()?;
            return Some(node.emit_branch(placement, &traits, declarations));
        });
        let leaves = nodes
            .iter()
            .filter(|node| node.branch.is_none())
            .map(|node| node.emit_leaf(placement, &traits));

        return quote! {
            #(#branches)*
            #(#leaves)*
        };
    }

    /// The code of a trait.
    fn emit_branch(
        &self,
        placement: Placement<'_>,
        traits: &[TokenStream],
        declarations: &[Declaration],
    ) -> TokenStream {
        let docs = &self.docs;
        let visibility = self.emit_visibility(placement);
        let lints = placement.lints();
        let ident = &self.ident;
        let parent = self
            .ancestors
            .last()
            .expect("marker tree branches have a parent");
        let seal = self
            .ancestors
            .first()
            .expect("marker tree branches have a seal");
        let bounds = if parent == seal {
            quote! { #parent #(+ #traits)* }
        }
        else {
            quote! { #parent + #seal }
        };
        let types = declarations.iter().map(|declaration| {
            let type_docs = &declaration.docs;
            let name = &declaration.name;
            let type_bounds = match &declaration.bounds {
                Some(bounds) => placement.bounds(bounds),
                None => quote! { #ident<#name = Self> },
            };
            let colon = (!type_bounds.is_empty()).then(|| quote! { : });
            return quote! {
                #(#type_docs)*
                type #name #colon #type_bounds;
            };
        });

        return quote! {
            #(#docs)*
            #lints
            #[allow(private_bounds)]
            #visibility trait #ident: #bounds {
                #(#types)*
            }
        };
    }

    /// The code of a struct, and its impls.
    fn emit_leaf(
        &self,
        placement: Placement<'_>,
        traits: &[TokenStream],
    ) -> TokenStream {
        let docs = &self.docs;
        let visibility = self.emit_visibility(placement);
        let lints = placement.lints();
        let ident = &self.ident;
        let derive = (!traits.is_empty())
            .then(|| zz::derive_attr(quote! { #(#traits),* }));
        let impls = self.ancestors.iter().zip(&self.bindings).map(
            |(ancestor, bindings)| {
                let types = bindings.iter().map(|Binding { name, value }| {
                    let value = placement.ty(value);
                    return quote! { type #name = #value; };
                });
                return quote! {
                    impl #ancestor for #ident {
                        #(#types)*
                    }
                };
            },
        );

        return quote! {
            #(#docs)*
            #lints
            #derive
            #visibility struct #ident;
            #(#impls)*
        };
    }

    /// The visibility as it has to be written there.
    fn emit_visibility(
        &self,
        placement: Placement<'_>,
    ) -> Visibility {
        return match placement {
            Placement::Hidden(_) => inner_visibility(&self.visibility),
            Placement::Standalone | Placement::InPlace => {
                self.visibility.clone()
            }
        };
    }
}

/// Stops the build if the trait of `#[typekin::tree]` is not an empty one.
fn validate_root(root: &ItemTrait) -> syn::Result<()> {
    if root.unsafety.is_some() {
        return root.ident.fail("marker tree root must be a safe trait");
    }
    if root.modifiers.auto_token.is_some() {
        return root
            .ident
            .fail("marker tree root must not be an auto trait");
    }
    if !root.generics.params.is_empty() || root.generics.where_clause.is_some()
    {
        return root.ident.fail("marker tree root must not be generic");
    }
    if !root.supertraits.is_empty() {
        return root
            .ident
            .fail("marker tree root must not have supertraits");
    }
    if !root.items.is_empty() {
        return root
            .ident
            .fail("marker tree root must not define trait items");
    }

    return Ok(());
}

/// The code of `#[typekin::tree]`.
pub(crate) fn expand(
    cfg: Cfg,
    root: ItemTrait,
) -> syn::Result<TokenStream> {
    validate_root(&root)?;
    let _readable = cfg
        .flags
        .has(TreeFlag::HumanReadable)
        .then(|| Readable::enter(BTreeSet::new()));

    let nodes = cfg.resolve(&root.vis, &root.ident)?;
    let definitions =
        EmittedNode::emit_definitions(&nodes, Placement::Standalone, cfg.flags);

    return Ok(quote! {
        #root
        #definitions
    });
}

impl EmbeddedTree for Cfg {
    fn embed(
        &self,
        visibility: &Visibility,
        hidden: bool,
    ) -> syn::Result<Embedded> {
        let seal = format_ident!("MarkerTreeRoot");
        let nodes = self.resolve(visibility, &seal)?;
        let anchor = Anchor::new(nodes.iter().map(|it| it.ident.to_string()));
        let placement = match hidden {
            true => Placement::Hidden(&anchor),
            false => Placement::InPlace,
        };
        let definitions =
            EmittedNode::emit_definitions(&nodes, placement, self.flags);
        let exports = nodes
            .iter()
            .map(|node| (node.visibility.clone(), node.ident.clone()))
            .vec();

        return Ok(Embedded {
            items: quote! {
                #[allow(dead_code)]
                trait #seal {}

                #definitions
            },
            nodes: exports,
        });
    }
}
