//! The flags in `with = …` and `without = …`.
//!
//! Each kind of type has its own flags, such as `NumericFlag` or `TextFlag`. A
//! table lists their names, and which of them are on by default. This file has
//! the code that all of them share: reading them, and storing which are on.

use std::collections::BTreeMap;
use std::marker::PhantomData;

use proc_macro2::{
    Ident,
    Span,
};
use syn::parse::ParseStream;

use crate::machinery::lib::one_or_list;
use crate::machinery::runner::MkErr;

/// A flag, its name, and whether it is on by default.
pub(crate) struct FlagRow<F> {
    pub(crate) flag: F,
    name: &'static str,
    on: bool,
    /// Whether you can write it in `with` or `without`. Some flags only exist
    /// for the overlays.
    user: bool,
}

impl<F> FlagRow<F> {
    /// On by default.
    pub(crate) const fn on(
        flag: F,
        name: &'static str,
    ) -> Self {
        return Self {
            flag,
            name,
            on: true,
            user: true,
        };
    }

    /// Off by default.
    pub(crate) const fn off(
        flag: F,
        name: &'static str,
    ) -> Self {
        return Self {
            flag,
            name,
            on: false,
            user: true,
        };
    }

    /// On by default, but you can't write it.
    pub(crate) const fn overlay_on(
        flag: F,
        name: &'static str,
    ) -> Self {
        return Self {
            flag,
            name,
            on: true,
            user: false,
        };
    }

    /// Off by default, and you can't write it.
    pub(crate) const fn overlay_off(
        flag: F,
        name: &'static str,
    ) -> Self {
        return Self {
            flag,
            name,
            on: false,
            user: false,
        };
    }
}

/// An enum with flags.
pub(crate) trait Flag: Copy + Ord + 'static {
    /// The table, in the same order as the enum.
    const ROWS: &'static [FlagRow<Self>];

    /// The position in the table. It must be less than 128.
    fn index(self) -> u32;

    /// The name, as you write it.
    fn name(self) -> &'static str {
        return Self::ROWS[self.index() as usize].name;
    }

    /// The flag with this name. `None` if there is none that you can write.
    fn of(name: &str) -> Option<Self> {
        return Self::ROWS
            .iter()
            .find(|row| row.user && row.name == name)
            .map(|row| row.flag);
    }
}

/// Which flags are on. Each one is a bit in a `u128`. The default comes from
/// the table.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct Flags<F> {
    bits: u128,
    flag: PhantomData<F>,
}

impl<F: Flag> Flags<F> {
    /// Only these flags.
    pub(crate) fn of(on: &[F]) -> Self {
        let mut this = Self {
            bits: 0,
            flag: PhantomData,
        };
        for flag in on {
            this.set(*flag, true);
        }
        return this;
    }

    /// Whether the flag is on.
    pub(crate) fn has(
        self,
        flag: F,
    ) -> bool {
        return self.bits & (1 << flag.index()) != 0;
    }

    /// Turns a flag on or off.
    pub(crate) fn set(
        &mut self,
        flag: F,
        on: bool,
    ) {
        // There must be enough bits for all flags.
        const { assert!(F::ROWS.len() <= 128) };
        match on {
            true => self.bits |= 1 << flag.index(),
            false => self.bits &= !(1 << flag.index()),
        }
    }

    /// Turns all of these off.
    pub(crate) fn clear(
        &mut self,
        flags: &[F],
    ) {
        for flag in flags {
            self.set(*flag, false);
        }
    }

    /// All flags that are on, in the order of the table.
    pub(crate) fn iter(self) -> impl Iterator<Item = F> {
        return F::ROWS
            .iter()
            .map(|row| row.flag)
            .filter(move |it| self.has(*it));
    }

    /// The first flag that is on, but needs another one that is off: `Copy`
    /// needs `Clone`.
    pub(crate) fn unmet(
        self,
        requires: &[(F, F)],
    ) -> Option<(F, F)> {
        return requires
            .iter()
            .copied()
            .find(|&(flag, needed)| self.has(flag) && !self.has(needed));
    }

    /// Stops the build in that case. `setting` says where the error points.
    pub(crate) fn check_requires(
        self,
        requires: &[(F, F)],
        setting: impl Fn(F, F) -> Span,
    ) -> syn::Result<()> {
        return match self.unmet(requires) {
            Some((flag, needed)) => {
                setting(flag, needed).fail(needs(flag, needed))
            }
            None => Ok(()),
        };
    }
}

/// The error message for that.
pub(crate) fn needs<F: Flag>(
    flag: F,
    needed: F,
) -> String {
    return format!("`{}` needs `{}`; remove both", flag.name(), needed.name());
}

impl<F: Flag> Default for Flags<F> {
    fn default() -> Self {
        let mut this = Self::of(&[]);
        for row in F::ROWS.iter().filter(|row| row.on) {
            this.set(row.flag, true);
        }
        return this;
    }
}

/// What you wrote in `with` and `without`, and where.
#[derive(Clone)]
pub(crate) struct FlagSettings<F> {
    flags: BTreeMap<F, (bool, Span)>,
}

impl<F> Default for FlagSettings<F> {
    fn default() -> Self {
        return Self {
            flags: BTreeMap::new(),
        };
    }
}

impl<F: Flag> FlagSettings<F> {
    /// Reads the flags after `with =` (`value` is `true`) or `without =`. It is
    /// an error if a flag is there twice.
    pub(crate) fn parse(
        &mut self,
        input: ParseStream,
        value: bool,
    ) -> syn::Result<()> {
        for ident in one_or_list::<Ident>(input)? {
            let span = ident.span();
            let Some(flag) = F::of(&ident.to_string())
            else {
                return span.fail("unknown flag");
            };
            match self.flags.get(&flag) {
                Some((previous, _)) if *previous != value => {
                    return span
                        .fail("flag specified in both `with` and `without`");
                }
                Some(_) => return span.fail("duplicated flags"),
                None => {}
            }
            self.flags.insert(flag, (value, span));
        }

        return Ok(());
    }

    /// What you wrote for this flag. `None` if nothing.
    pub(crate) fn flag(
        &self,
        flag: F,
    ) -> Option<(bool, Span)> {
        return self.flags.get(&flag).copied();
    }

    /// Where you wrote one of the flags. `None` if there are none.
    pub(crate) fn first_span(&self) -> Option<Span> {
        return self.flags.values().next().map(|(_, span)| *span);
    }

    /// Changes `flags` to what you wrote.
    pub(crate) fn apply(
        &self,
        flags: &mut Flags<F>,
    ) {
        for (flag, (value, _)) in &self.flags {
            flags.set(*flag, *value);
        }
    }
}
