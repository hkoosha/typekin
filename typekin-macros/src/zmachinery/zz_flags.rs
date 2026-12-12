//! Typed `with`/`without` flags: a family's flag enum, the set of its
//! resolved flags, and the explicit settings of one configuration level.

use std::collections::BTreeMap;
use std::fmt::{
    Debug,
    Formatter,
};
use std::marker::PhantomData;

use proc_macro2::{
    Ident,
    Span,
};
use syn::parse::ParseStream;

use crate::zmachinery::zz_lib::one_or_list;
use crate::zmachinery::zz_runner::MkErr;

/// One flag of a family: its `with`/`without` name and whether a
/// configuration starts with it.
pub(crate) struct FlagRow<F> {
    pub(crate) flag: F,
    pub(crate) name: &'static str,
    pub(crate) on: bool,
    /// Whether `with`/`without` may name it; a preset flag is the profiles'
    /// alone, and its name only shows in `Debug` output.
    pub(crate) user: bool,
}

impl<F> FlagRow<F> {
    /// A flag that is on by default.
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

    /// A flag that is off by default.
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

    /// A preset flag, on by default: only the profiles turn it off.
    pub(crate) const fn preset_on(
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

    /// A preset flag, off by default: only the profiles turn it on.
    pub(crate) const fn preset_off(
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

/// A family's flag enum, hand-written with its row table; `of` is the parse
/// boundary.
pub(crate) trait Flag: Copy + Ord + 'static {
    /// Every variant's row, in declaration order:
    /// `ROWS[i].flag as usize == i`, which each enum asserts at compile time.
    const ROWS: &'static [FlagRow<Self>];

    /// `self as u32`: the position in `ROWS`, below 128.
    fn index(self) -> u32;

    fn name(self) -> &'static str {
        return Self::ROWS[self.index() as usize].name;
    }

    /// The flag `with`/`without` names `name`; a preset flag is none.
    fn of(name: &str) -> Option<Self> {
        return Self::ROWS
            .iter()
            .find(|row| row.user && row.name == name)
            .map(|row| row.flag);
    }
}

/// A set of one family's flags: fixed order, `Copy`, no allocation. The
/// default is the flags whose row is `on`.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct Flags<F> {
    bits: u128,
    flag: PhantomData<F>,
}

impl<F: Flag> Flags<F> {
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

    pub(crate) fn has(
        self,
        flag: F,
    ) -> bool {
        return self.bits & (1 << flag.index()) != 0;
    }

    pub(crate) fn set(
        &mut self,
        flag: F,
        on: bool,
    ) {
        // Every family's flags fit the `u128`; `set` is the one writer.
        const { assert!(F::ROWS.len() <= 128) };
        match on {
            true => self.bits |= 1 << flag.index(),
            false => self.bits &= !(1 << flag.index()),
        }
    }

    /// Turns every flag of `flags` off.
    pub(crate) fn clear(
        &mut self,
        flags: &[F],
    ) {
        for flag in flags {
            self.set(*flag, false);
        }
    }

    /// The flags that are on, in `ROWS` order.
    pub(crate) fn iter(self) -> impl Iterator<Item = F> {
        return F::ROWS
            .iter()
            .map(|row| row.flag)
            .filter(move |it| self.has(*it));
    }

    /// The first `(flag, needed)` of `requires` whose `flag` is on without
    /// its `needed`: the trait of `flag` requires the trait of `needed`.
    pub(crate) fn unmet(
        self,
        requires: &[(F, F)],
    ) -> Option<(F, F)> {
        return requires
            .iter()
            .copied()
            .find(|&(flag, needed)| self.has(flag) && !self.has(needed));
    }

    /// `requires` holds `(flag, needed)`: the trait of `flag` requires the
    /// trait of `needed`. The first `flag` on without its `needed` is
    /// `needs(flag, needed)` at `setting(flag, needed)`, the explicit
    /// setting that caused it.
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

/// Why `flag` cannot stay on: its trait requires the trait of `needed`.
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

impl<F: Flag> Debug for Flags<F> {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f.debug_set().entries(self.iter().map(F::name)).finish();
    }
}

/// The explicit `with`/`without` settings of one configuration level.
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

impl<F: Flag> Debug for FlagSettings<F> {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f
            .debug_map()
            .entries(
                self.flags
                    .iter()
                    .map(|(flag, (value, _))| (flag.name(), value)),
            )
            .finish();
    }
}

impl<F: Flag> FlagSettings<F> {
    /// One `with` (`value = true`) or `without` list of flags of `F`; a
    /// flag this level already holds is a duplicate, or a conflict when its
    /// value differs.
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

    pub(crate) fn flag(
        &self,
        flag: F,
    ) -> Option<(bool, Span)> {
        return self.flags.get(&flag).copied();
    }

    /// Sets every explicit flag of this level in `flags`.
    pub(crate) fn apply(
        &self,
        flags: &mut Flags<F>,
    ) {
        for (flag, (value, _)) in &self.flags {
            flags.set(*flag, *value);
        }
    }
}
