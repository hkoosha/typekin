//! The names of everything that typekin generates.
//!
//! Each kind of type has a list of names, for example `IntegralName`. All code
//! asks this list for a name (`names.get(IntegralName::Items)`) instead of
//! writing it itself. So a name is only decided in one place, and a setting
//! such as `error = MyError` can change it.
//!
//! Many names start with `__`, so that they can't be the same as one of yours.
//! In the private module this is often not needed, and then the `__` is left
//! out. `zmachinery::quote` decides that.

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

/// A list of names, such as `IntegralName`, `BitflagName`, `TextName` or
/// `FriendsName`.
pub(crate) trait NameKey: Copy + Ord {
    /// What the names are made of. Mostly that is the name of your type.
    type Owner;

    /// The name if you didn't choose one, such as `__Seal`, `make` or
    /// `PermValue`.
    fn default_name(
        self,
        owner: &Self::Owner,
    ) -> String;

    /// Where this name comes from, for errors. Normally that is the attribute.
    fn default_span(
        self,
        _owner: &Self::Owner,
    ) -> Span {
        return Span::call_site();
    }

    /// Whether the `__` must stay, because code outside of the private module
    /// uses the name.
    fn kept(self) -> bool {
        return false;
    }
}

/// The names that you chose.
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
    /// Sets the name that you chose.
    pub(crate) fn choose(
        &mut self,
        key: K,
        name: Ident,
    ) {
        self.chosen.insert(key, name);
    }

    /// Adds the name of your type. After that, all names are known.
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

/// All names of one type.
pub(crate) struct ResolvedNames<K: NameKey> {
    chosen: BTreeMap<K, Ident>,
    owner: K::Owner,
}

impl<K: NameKey> ResolvedNames<K> {
    /// The name of an item, and whether you chose it.
    pub(crate) fn item(
        &self,
        key: K,
    ) -> ItemName {
        return ItemName {
            name: self.get(key),
            chosen: self.chosen.contains_key(&key),
        };
    }

    /// The name: yours, or the default.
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

/// The name of an item next to your type, and whether you chose it
/// (`error = MyError`).
#[derive(Clone, Debug)]
pub(crate) struct ItemName {
    pub(crate) name: Ident,
    pub(crate) chosen: bool,
}

impl ItemName {
    /// A name that you didn't choose.
    pub(crate) fn derived(name: Ident) -> Self {
        return Self {
            name,
            chosen: false,
        };
    }
}

/// Stops the build if you chose a name that is already used, or one that starts
/// with `__`. Without this, the compiler would report it, but only point to the
/// whole attribute.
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
