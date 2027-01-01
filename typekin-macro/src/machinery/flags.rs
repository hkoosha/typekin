//! The parts that typekin generates, such as `Debug` or `core_math`, and how
//! `overlay = …` and `without = …` turn them on and off.
//!
//! Each kind of type has its own parts, such as `NumericFlag` or `TextFlag`. A
//! table lists their names, their groups, and which of them are on by default.
//! This file has the code that all of them share: reading the names, and
//! storing which parts are on.
//!
//! `overlay` takes *features*: a whole group, such as `serde`, or a part that
//! belongs to no group, such as `display`. `without` takes every group and
//! every part.

use std::collections::BTreeSet;
use std::fmt::Display;
use std::marker::PhantomData;

use proc_macro2::{
    Ident,
    Span,
};
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};

use crate::machinery::lib::{
    Named,
    assert_in_order,
    one_or_list,
};
use crate::machinery::runner::{
    MkErr,
    snake_case_of,
};

/// Parts that have a name together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Group {
    Equality,
    Ordering,
    NumberFormat,
    Conversions,
    CoreMethods,
    SumOps,
    Serde,
    CoreOverflow,
    MathOps,
    BitOps,
    AssignOps,
    Clamped,
}

impl Named for Group {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Equality, "equality"),
        (Self::Ordering, "ordering"),
        (Self::NumberFormat, "number_format"),
        (Self::Conversions, "conversions"),
        (Self::CoreMethods, "core_methods"),
        (Self::SumOps, "sum_ops"),
        (Self::Serde, "serde"),
        (Self::CoreOverflow, "core_overflow"),
        (Self::MathOps, "math_ops"),
        (Self::BitOps, "bit_ops"),
        (Self::AssignOps, "assign_ops"),
        (Self::Clamped, "clamped"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(Group::TABLE, 0);

/// Which numbers can have a part.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Numbers {
    All,
    Int,
    Float,
}

/// A row of a table: one trait or one group of methods that can be turned off.
pub(crate) struct Part<F> {
    pub(crate) flag: F,
    /// `None` if nobody can name it.
    name: Option<&'static str>,
    group: Option<Group>,
    /// Whether it is on by default.
    on: bool,
    /// Whether `overlay` can turn it on. `without` takes every part that has a
    /// name.
    feature: bool,
    numbers: Numbers,
}

impl<F: Copy> Part<F> {
    /// On by default. An overlay can turn it on again after another one turned
    /// it off.
    pub(crate) const fn on(
        flag: F,
        name: &'static str,
    ) -> Self {
        return Self {
            flag,
            name: Some(name),
            group: None,
            on: true,
            feature: true,
            numbers: Numbers::All,
        };
    }

    /// Off by default. An overlay turns it on.
    pub(crate) const fn off(
        flag: F,
        name: &'static str,
    ) -> Self {
        return Self {
            on: false,
            ..Self::on(flag, name)
        };
    }

    /// On by default, and only `without` can name it.
    pub(crate) const fn removable(
        flag: F,
        name: &'static str,
    ) -> Self {
        return Self {
            feature: false,
            ..Self::on(flag, name)
        };
    }

    /// Nobody can name it. Typekin itself decides.
    pub(crate) const fn internal(
        flag: F,
        on: bool,
    ) -> Self {
        return Self {
            name: None,
            on,
            ..Self::removable(flag, "")
        };
    }

    /// Puts it into a group.
    pub(crate) const fn of(
        mut self,
        group: Group,
    ) -> Self {
        self.group = Some(group);
        return self;
    }

    /// Only integers can have it.
    pub(crate) const fn int(mut self) -> Self {
        self.numbers = Numbers::Int;
        return self;
    }

    /// Only floats can have it.
    pub(crate) const fn float(mut self) -> Self {
        self.numbers = Numbers::Float;
        return self;
    }

    /// Whether `name` stands for this part. A feature has the name of its
    /// group, or its own if it has none.
    fn answers(
        &self,
        name: &str,
        feature: bool,
    ) -> bool {
        let group = self.group.is_some_and(|it| it.name() == name);
        let own = self.name == Some(name);
        return match feature {
            true => self.feature && (group || (self.group.is_none() && own)),
            false => group || own,
        };
    }
}

/// An enum with parts.
pub(crate) trait Flag: Copy + Ord + 'static {
    /// The table, in the same order as the enum.
    const PARTS: &'static [Part<Self>];

    /// The position in the table. It must be less than 128.
    fn index(self) -> u32;

    /// The name, as you write it.
    fn name(self) -> &'static str {
        return Self::PARTS[self.index() as usize]
            .name
            .expect("only a part with a name is shown");
    }
}

/// A set of parts. Each one is a bit in a `u128`.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct Flags<F> {
    bits: u128,
    flag: PhantomData<F>,
}

impl<F: Flag> Flags<F> {
    /// Only these parts.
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

    /// The parts whose row passes `test`.
    fn matching(test: impl Fn(&Part<F>) -> bool) -> Self {
        let mut this = Self::of(&[]);
        for part in F::PARTS.iter().filter(|it| test(it)) {
            this.set(part.flag, true);
        }
        return this;
    }

    /// The parts of `group`.
    pub(crate) fn group(group: Group) -> Self {
        return Self::matching(|it| it.group == Some(group));
    }

    /// The parts that an integer can have, or a `float`.
    pub(crate) fn possible(float: bool) -> Self {
        let other = match float {
            true => Numbers::Int,
            false => Numbers::Float,
        };
        return Self::matching(|it| it.numbers != other);
    }

    /// Whether the part is on.
    pub(crate) fn has(
        self,
        flag: F,
    ) -> bool {
        return self.bits & (1 << flag.index()) != 0;
    }

    /// Whether both have a part in common.
    fn meets(
        self,
        that: Self,
    ) -> bool {
        return self.bits & that.bits != 0;
    }

    /// Turns a part on or off.
    pub(crate) fn set(
        &mut self,
        flag: F,
        on: bool,
    ) {
        // There must be enough bits for all parts.
        const { assert!(F::PARTS.len() <= 128) };
        match on {
            true => self.bits |= 1 << flag.index(),
            false => self.bits &= !(1 << flag.index()),
        }
    }

    /// Turns all of these on.
    pub(crate) fn add(
        &mut self,
        that: Self,
    ) {
        self.bits |= that.bits;
    }

    /// Turns all of these off.
    pub(crate) fn remove(
        &mut self,
        that: Self,
    ) {
        self.bits &= !that.bits;
    }

    /// Turns off everything else.
    pub(crate) fn keep(
        &mut self,
        that: Self,
    ) {
        self.bits &= that.bits;
    }

    /// All parts that are on, in the order of the table.
    pub(crate) fn iter(self) -> impl Iterator<Item = F> {
        return F::PARTS
            .iter()
            .map(|it| it.flag)
            .filter(move |it| self.has(*it));
    }
}

/// What is on by default.
impl<F: Flag> Default for Flags<F> {
    fn default() -> Self {
        return Self::matching(|it| it.on);
    }
}

/// A name in `overlay` or `without`. You can also write it like a trait:
/// `LowerHex` is the same as `lower_hex`.
pub(crate) struct PartName {
    pub(crate) name: String,
    pub(crate) span: Span,
}

impl Parse for PartName {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // `unsafe` is a keyword.
        let name = input.call(Ident::parse_any)?;
        return Ok(Self {
            name: snake_case_of(&name.to_string()),
            span: name.span(),
        });
    }
}

/// Reads the value of `without`. It is an error if a name is there twice.
pub(crate) fn parse_without<F: Flag>(
    input: ParseStream
) -> syn::Result<Flags<F>> {
    let mut seen = BTreeSet::new();
    let mut parts = Flags::of(&[]);
    for PartName { name, span } in one_or_list(input)? {
        let named = Flags::matching(|it| it.answers(&name, false));
        if named == Flags::of(&[]) {
            return span.fail("unknown part");
        }
        if !seen.insert(name) {
            return span.fail("duplicated part");
        }
        parts.add(named);
    }
    return Ok(parts);
}

/// An overlay that turns on a group of parts, such as `serde`.
#[derive(Clone)]
pub(crate) struct Feature<F> {
    name: String,
    /// All parts of the group.
    pub(crate) parts: Flags<F>,
    /// The parts about which no later overlay said anything.
    live: Flags<F>,
    /// Where you wrote it.
    span: Span,
}

impl<F: Flag> Feature<F> {
    /// The feature with this name. `None` if this type has no such feature.
    pub(crate) fn of(PartName { name, span }: PartName) -> Option<Self> {
        let parts = Flags::matching(|it| it.answers(&name, true));
        return (parts != Flags::of(&[])).then_some(Self {
            name,
            parts,
            live: parts,
            span,
        });
    }

    /// Stops the build if there is no part of it in `possible`. `why` gets its
    /// name and says why not.
    pub(crate) fn check(
        &self,
        possible: Flags<F>,
        why: impl Fn(&str) -> String,
    ) -> syn::Result<()> {
        return match self.parts.meets(possible) {
            true => Ok(()),
            false => self.span.fail(why(&self.name)),
        };
    }

    /// Whether both are the same feature.
    pub(crate) fn is(
        &self,
        that: &Self,
    ) -> bool {
        return self.name == that.name;
    }
}

/// The features that you wrote, and what the type can have of them.
///
/// A feature gives a type the parts that it can have. It is an error if that is
/// none of them. What is only on by default is left out without an error.
#[derive(Clone)]
pub(crate) struct Features<F> {
    written: Vec<Feature<F>>,
    /// The parts that the type can have, as far as it is known.
    possible: Flags<F>,
    /// The first error. It is reported later, by `check`.
    denied: Option<syn::Error>,
}

impl<F: Flag> Features<F> {
    /// No features yet, for a type that can have these parts.
    pub(crate) fn new(possible: Flags<F>) -> Self {
        return Self {
            written: Vec::new(),
            possible,
            denied: None,
        };
    }

    /// Adds a feature and turns on its parts.
    pub(crate) fn add(
        &mut self,
        feature: Feature<F>,
        flags: &mut Flags<F>,
    ) {
        flags.add(feature.parts);
        self.written.push(feature);
    }

    /// Another overlay turned these parts on or off, so nobody asks for them
    /// any more.
    pub(crate) fn override_parts(
        &mut self,
        parts: Flags<F>,
    ) {
        for feature in &mut self.written {
            feature.live.remove(parts);
        }
    }

    /// Where you asked for this part. `None` if you didn't.
    pub(crate) fn span_of(
        &self,
        flag: F,
    ) -> Option<Span> {
        return self
            .written
            .iter()
            .find(|it| it.live.has(flag))
            .map(|it| it.span);
    }

    /// The same, but also `None` if the part is off after all.
    pub(crate) fn span_if_on(
        &self,
        flag: F,
        flags: Flags<F>,
    ) -> Option<Span> {
        return self.span_of(flag).filter(|_| flags.has(flag));
    }

    /// An error at the overlay that turned on `flag`.
    pub(crate) fn fail_at<T>(
        &self,
        flag: F,
        message: impl Display,
    ) -> syn::Result<T> {
        return self
            .span_of(flag)
            .unwrap_or_else(Span::call_site)
            .fail(message);
    }

    /// Turns off `parts` because the type can't have them. If you asked for a
    /// feature and nothing of it is left, that is an error. `why` gets the name
    /// of the feature and says why the type can't have it.
    pub(crate) fn deny(
        &mut self,
        flags: &mut Flags<F>,
        parts: Flags<F>,
        why: impl Fn(&str) -> String,
    ) {
        flags.remove(parts);
        self.possible.remove(parts);
        if self.denied.is_some() {
            return;
        }
        self.denied = self
            .written
            .iter()
            .filter(|it| it.live.meets(parts))
            .find_map(|it| it.check(self.possible, &why).err());
    }

    /// Stops the build if you asked for something that the type can't have.
    pub(crate) fn check(&self) -> syn::Result<()> {
        return match &self.denied {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        };
    }
}
