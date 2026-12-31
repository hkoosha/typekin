//! The names of everything that typekin generates.
//!
//! Each kind of type has a list of names, for example `NumericName`. All code
//! asks this list for a name (`names.get(NumericName::Items)`) instead of
//! writing it itself. So a name is only decided in one place, and a setting
//! such as `error = MyError` can change it.
//!
//! Many names start with `__` here. In the private module, the `__` is only
//! needed if the name without it is taken, for example `T` in `struct W<T>`.
//! [`generated`] decides that. Variables are not in these lists: they start
//! with a lowercase letter, and no name of yours in the module does.

use std::cell::RefCell;
use std::collections::{
    BTreeMap,
    BTreeSet,
};

use proc_macro2::{
    Ident,
    Span,
};
use quote::format_ident;
use syn::Lifetime;
use syn::ext::IdentExt as _;

use crate::machinery::runner::MkErr as _;

thread_local! {
    /// The names that exist in the private module of the type that is generated
    /// right now. `None` if the code is next to yours, where any name can
    /// exist.
    static TAKEN: RefCell<Option<BTreeSet<String>>> =
        const { RefCell::new(None) };
}

/// Keeps [`TAKEN`] set. When it is dropped, the previous names are back.
#[must_use]
pub(crate) struct Taken {
    previous: Option<BTreeSet<String>>,
}

impl Taken {
    /// Sets the names. `None` if they are not known.
    pub(crate) fn enter(names: Option<BTreeSet<String>>) -> Self {
        return Self {
            previous: TAKEN.replace(names),
        };
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        TAKEN.set(self.previous.take());
    }
}

/// A generated item or parameter: `__T` becomes `T` if this name is free.
pub(crate) fn generated(text: &str) -> Ident {
    return generated_spanned(text, Span::call_site());
}

/// A generated lifetime: `__de` becomes `'de` if this name is free.
pub(crate) fn lifetime(text: &str) -> Lifetime {
    return Lifetime {
        apostrophe: Span::call_site(),
        ident: generated(text),
    };
}

fn generated_spanned(
    text: &str,
    span: Span,
) -> Ident {
    let Some(short) = text.strip_prefix("__")
    else {
        return format_ident!("{text}", span = span);
    };
    return TAKEN.with_borrow(|taken| {
        let Some(taken) = taken
        else {
            return Ident::new(text, span);
        };
        if !taken.contains(short) {
            return Ident::new(short, span);
        }
        let mut name = text.to_owned();
        while taken.contains(&name) {
            name.insert(0, '_');
        }
        return Ident::new(&name, span);
    });
}

/// A list of names, such as `NumericName`, `BitflagName`, `TextName` or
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
            true => Ident::new(&name, span),
            false => generated_spanned(&name, span),
        };
    }
}

/// The name of an item next to your type, and whether you chose it
/// (`error = MyError`).
#[derive(Clone, Debug)]
pub(crate) struct ItemName {
    pub(crate) name: Ident,
    chosen: bool,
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

/// Stops the build if a name of yours starts with a lowercase letter. In the
/// private module it could then be the same as a generated variable. Rust
/// doesn't make a variable with the name of a tuple struct or a constant.
pub(crate) fn check_case(name: &Ident) -> syn::Result<()> {
    let text = name.unraw().to_string();
    if text.starts_with(|it: char| it.is_ascii_lowercase()) {
        return name.fail(format!(
            "`{text}` starts with a lowercase letter, as the variables in the \
            generated code do; choose another name"
        ));
    }
    return Ok(());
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
