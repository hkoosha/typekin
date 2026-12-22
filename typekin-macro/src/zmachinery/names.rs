//! Generated names: each family's name keys, the names a user chose, and
//! the defaults with their spans. A default is written `__Name` where it
//! is released inside the hidden module (`Seal`, `Token`, `{Type}Storage`)
//! and keeps that spelling where taken; one code outside the module names
//! (the handle, the hidden module, the text literal proof) keeps it
//! everywhere (`NameKey::kept`); private helpers live on the carrier,
//! unprefixed (ADR 0013). The spelling is decided as the name is read
//! (`zmachinery::quote::released`). Emitters read every generated name they
//! spell through a family table (`names.get(IntegralName::SealTrait)`); no
//! logic compares one, except the check that a chosen name is free beside its
//! type (`check_beside`).

use std::collections::BTreeMap;

use proc_macro2::{
    Ident,
    Span,
};
use syn::ext::IdentExt as _;

use crate::zmachinery::quote::{
    generated_spanned,
    kept_spanned,
};
use crate::zmachinery::runner::MkErr as _;

/// One family's name keys: `IntegralName`, `BitflagName`, `TextName`,
/// `FriendsName`.
pub(crate) trait NameKey: Copy + Ord {
    /// What the defaults derive from: the target's identifier, or for
    /// `friends` its relation and, under `scope = self`, its item.
    type Owner;

    /// The default name for `owner`: `__Seal`, `make`, `conv_my_u32`,
    /// `MyFlagValue`.
    fn default_name(
        self,
        owner: &Self::Owner,
    ) -> String;

    /// The default name's span: the call site unless a key says otherwise.
    fn default_span(
        self,
        _owner: &Self::Owner,
    ) -> Span {
        return Span::call_site();
    }

    /// Whether the default keeps its `__` wherever it stands, since code
    /// outside the hidden module names it.
    fn kept(self) -> bool {
        return false;
    }
}

/// The names a user chose, each with its own span.
#[derive(Clone)]
pub(crate) struct Names<K> {
    chosen: BTreeMap<K, Ident>,
}

impl<K> Default for Names<K> {
    fn default() -> Self {
        return Self {
            chosen: BTreeMap::new(),
        };
    }
}

impl<K: NameKey> Names<K> {
    pub(crate) fn choose(
        &mut self,
        key: K,
        name: Ident,
    ) {
        self.chosen.insert(key, name);
    }

    /// Once the owner is known.
    pub(crate) fn resolve(
        self,
        owner: K::Owner,
    ) -> ResolvedNames<K> {
        return ResolvedNames {
            chosen: self.chosen,
            owner,
        };
    }
}

/// The chosen names, else the defaults with their spans.
pub(crate) struct ResolvedNames<K: NameKey> {
    chosen: BTreeMap<K, Ident>,
    owner: K::Owner,
}

impl<K: NameKey> ResolvedNames<K> {
    /// The name of `key` as an item beside the type: chosen, or the
    /// default.
    pub(crate) fn item(
        &self,
        key: K,
    ) -> ItemName {
        return ItemName {
            name: self.get(key),
            chosen: self.chosen.contains_key(&key),
        };
    }

    pub(crate) fn get(
        &self,
        key: K,
    ) -> Ident {
        if let Some(name) = self.chosen.get(&key) {
            return name.clone();
        }
        let (name, span) =
            (key.default_name(&self.owner), key.default_span(&self.owner));
        return match key.kept() {
            true => kept_spanned(&name, span),
            false => generated_spanned(&name, span),
        };
    }
}

/// The name of an item a declaration puts in the type namespace beside its
/// type, and whether a key (`error = Name`, `value_name`, `seal`) chose it.
#[derive(Clone, Debug)]
pub(crate) struct ItemName {
    pub(crate) name: Ident,
    pub(crate) chosen: bool,
}

impl ItemName {
    /// A name typekin derives: the type's own, or a default.
    pub(crate) fn derived(name: Ident) -> Self {
        return Self {
            name,
            chosen: false,
        };
    }
}

/// Fails at the key where `new`, joining `earlier` beside `owner`, takes a
/// name it may not: a chosen name with the `__` prefix typekin reserves
/// for its own, or a name one of `earlier` already has where either of the
/// two is chosen. rustc would report the clash as `E0428` at the
/// attribute.
pub(crate) fn check_beside(
    owner: &Ident,
    earlier: &[ItemName],
    new: &ItemName,
) -> syn::Result<()> {
    let text = new.name.unraw().to_string();
    if new.chosen && text.starts_with("__") {
        return new.name.fail(format!(
            "`{text}` starts with `__`, which typekin reserves for the names \
            it generates; choose another name"
        ));
    }
    let Some(other) = earlier.iter().find(|it| it.name.unraw() == text)
    else {
        return Ok(());
    };
    let blamed = match (new.chosen, other.chosen) {
        (true, _) => &new.name,
        (false, true) => &other.name,
        (false, false) => return Ok(()),
    };
    let owner = owner.unraw();
    if new.chosen && other.chosen {
        return blamed.fail(format!(
            "`{text}` is chosen for two items beside `{owner}`; choose \
            another name"
        ));
    }
    if owner == text {
        return blamed.fail(format!(
            "`{text}` is the name of the type itself; choose another name"
        ));
    }
    return blamed.fail(format!(
        "`{text}` is also the name of an item typekin generates beside \
        `{owner}`; choose another name"
    ));
}
