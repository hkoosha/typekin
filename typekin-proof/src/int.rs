//! What an integer-backed type publishes: [`IntDomain`], and [`IntForm`], the
//! way it writes a set of integers, piece by piece ([`IntPiece`]).
//!
//! A type may hold 2^128 values, so the set cannot be a list. An [`IntForm`]
//! writes it as a few ranges, each with a step, which the proofs in `within`
//! compare without visiting each value. An 8-bit type has only 256 values,
//! so it can also publish a table with one `bool` per value. The table is
//! exact even where a function decides, which a form cannot
//! describe, so checks prefer it.

use crate::vouch::Vouch;

/// An integer in sign and magnitude, so that one type covers every primitive
/// integer, from `i128::MIN` to `u128::MAX`. Zero is never negative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntValue {
    /// Whether the integer is below zero.
    pub negative: bool,
    /// Its distance from zero.
    pub magnitude: u128,
}

impl IntValue {
    #[must_use]
    pub const fn new(value: i128) -> Self {
        return Self {
            negative: value < 0,
            magnitude: value.unsigned_abs(),
        };
    }

    /// An integer of at least zero, which may exceed `i128::MAX`.
    #[must_use]
    pub const fn gte0(magnitude: u128) -> Self {
        return Self {
            negative: false,
            magnitude,
        };
    }

    #[must_use]
    pub(crate) const fn lt0(magnitude: u128) -> Self {
        assert!(magnitude != 0, "negative integer zero is not valid");
        return Self {
            negative: true,
            magnitude,
        };
    }

    /// What the integer leaves when divided by `step`.
    #[must_use]
    pub(crate) const fn residue(
        self,
        step: u128,
    ) -> u128 {
        let rest = self.magnitude % step;
        if self.negative && rest != 0 {
            return step - rest;
        }
        return rest;
    }

    // FIXME for following methods use std::ops when const traits are stable.

    /// `self < other`.
    #[must_use]
    pub(crate) const fn is_below(
        self,
        other: Self,
    ) -> bool {
        return match (self.negative, other.negative) {
            (true, false) => true,
            (false, true) => false,
            (false, false) => self.magnitude < other.magnitude,
            (true, true) => self.magnitude > other.magnitude,
        };
    }

    /// `self + distance`; `None` above `u128::MAX`.
    #[must_use]
    pub(crate) const fn checked_add(
        self,
        distance: u128,
    ) -> Option<Self> {
        if !self.negative {
            return match self.magnitude.checked_add(distance) {
                Some(it) => Some(Self::gte0(it)),
                None => None,
            };
        }
        if distance >= self.magnitude {
            return Some(Self::gte0(distance - self.magnitude));
        }
        return Some(Self::lt0(self.magnitude - distance));
    }

    /// `other - self`; `None` if `other` is below `self`, or if the distance
    /// is above `u128::MAX`.
    #[must_use]
    pub(crate) const fn distance_to(
        self,
        other: Self,
    ) -> Option<u128> {
        return match (self.negative, other.negative) {
            (false, false) => other.magnitude.checked_sub(self.magnitude),
            (true, true) => self.magnitude.checked_sub(other.magnitude),
            (true, false) => self.magnitude.checked_add(other.magnitude),
            (false, true) => None,
        };
    }

    /// The least of `self, self + step, …` above `bound`; `None` beyond
    /// `u128::MAX`.
    #[must_use]
    pub(crate) const fn first_above(
        self,
        bound: Self,
        step: u128,
    ) -> Option<Self> {
        if bound.is_below(self) {
            return Some(self);
        }
        return match self.distance_to(bound) {
            Some(distance) => self.step_past(distance, step),
            None => None,
        };
    }

    /// The least of `self + step, self + 2 * step, …` above
    /// `self + distance`; `None` beyond `u128::MAX`.
    #[must_use]
    pub(crate) const fn step_past(
        self,
        distance: u128,
        step: u128,
    ) -> Option<Self> {
        let steps = match (distance / step).checked_add(1) {
            Some(it) => it,
            None => return None,
        };
        return match steps.checked_mul(step) {
            Some(it) => self.checked_add(it),
            None => None,
        };
    }

    /// The lesser of `least`, if any, and `value`.
    #[must_use]
    pub(crate) const fn lesser(
        least: Option<Self>,
        value: Self,
    ) -> Option<Self> {
        return match least {
            Some(it) if !value.is_below(it) => Some(it),
            _ => Some(value),
        };
    }
}

/// The integers `lo, lo + step, …, hi`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntPiece {
    /// The least member.
    pub lo: IntValue,
    /// The greatest member.
    pub hi: IntValue,
    /// The distance between neighbouring members, at least 1.
    pub step: u128,
}

impl IntPiece {
    const ALL_U8: &'static [Self] = &[Self::gte0(0, u8::MAX as u128)];
    const ALL_U16: &'static [Self] = &[Self::gte0(0, u16::MAX as u128)];
    const ALL_U32: &'static [Self] = &[Self::gte0(0, u32::MAX as u128)];
    const ALL_U64: &'static [Self] = &[Self::gte0(0, u64::MAX as u128)];
    const ALL_U128: &'static [Self] = &[Self::gte0(0, u128::MAX)];
    const ALL_I8: &'static [Self] =
        &[Self::new(i8::MIN as i128, i8::MAX as i128)];
    const ALL_I16: &'static [Self] =
        &[Self::new(i16::MIN as i128, i16::MAX as i128)];
    const ALL_I32: &'static [Self] =
        &[Self::new(i32::MIN as i128, i32::MAX as i128)];
    const ALL_I64: &'static [Self] =
        &[Self::new(i64::MIN as i128, i64::MAX as i128)];
    const ALL_I128: &'static [Self] = &[Self::new(i128::MIN, i128::MAX)];

    /// Every value of a primitive integer type, as one piece.
    ///
    /// # Panics
    ///
    /// `bits` must be a primitive integer width (8, 16, 32, 64 or 128).
    #[must_use]
    pub(crate) const fn full(
        signed: bool,
        bits: u32,
    ) -> &'static [Self] {
        return match (signed, bits) {
            (false, 8) => Self::ALL_U8,
            (true, 8) => Self::ALL_I8,
            (false, 16) => Self::ALL_U16,
            (true, 16) => Self::ALL_I16,
            (false, 32) => Self::ALL_U32,
            (true, 32) => Self::ALL_I32,
            (false, 64) => Self::ALL_U64,
            (true, 64) => Self::ALL_I64,
            (false, 128) => Self::ALL_U128,
            (true, 128) => Self::ALL_I128,
            _ => panic!("typekin invalid integer width"),
        };
    }

    /// Every integer in `lo..=hi`. Only a `u128` type holds values above
    /// `i128::MAX`, for which there is [`gte0`](Self::gte0).
    #[must_use]
    pub const fn new(
        lo: i128,
        hi: i128,
    ) -> Self {
        return Self {
            lo: IntValue::new(lo),
            hi: IntValue::new(hi),
            step: 1,
        };
    }

    /// Every integer in `lo..=hi`, both at least zero, which may exceed
    /// `i128::MAX`.
    #[must_use]
    pub const fn gte0(
        lo: u128,
        hi: u128,
    ) -> Self {
        return Self {
            lo: IntValue::gte0(lo),
            hi: IntValue::gte0(hi),
            step: 1,
        };
    }

    /// Only every `step`-th integer from `lo`. The step must lead to `hi`.
    #[must_use]
    pub const fn with_step(
        mut self,
        step: u128,
    ) -> Self {
        self.step = step;
        return self;
    }

    /// What every member leaves when divided by the step.
    #[must_use]
    pub const fn residue(self) -> u128 {
        return self.lo.residue(self.step);
    }

    #[must_use]
    pub(crate) const fn contains(
        self,
        value: IntValue,
    ) -> bool {
        if self.hi.is_below(value) {
            return false;
        }

        return match self.lo.distance_to(value) {
            Some(gap) => gap % self.step == 0,
            None => false,
        };
    }
}

/// A union of integer intervals.
///
/// ```
/// use typekin_proof::{IntForm, IntPiece};
///
/// // 1..=9 or 20..=29
/// const TWO: IntForm = IntForm::new(&[
///     IntPiece::new(1, 9),
///     IntPiece::new(20, 29),
/// ]);
/// // -9..=-3 or -1..=5
/// const SIGNED: IntForm = IntForm::new(&[
///     IntPiece::new(-9, -3),
///     IntPiece::new(-1, 5),
/// ]);
/// // The odd numbers in 1..=9
/// const ODD: IntForm = IntForm::new(&[
///     IntPiece::new(1, 9).with_step(2),
/// ]);
/// // The multiples of 2 or 3 in 0..=12
/// const EITHER: IntForm = IntForm::new(&[
///     IntPiece::new(0, 12).with_step(2),
///     IntPiece::new(0, 12).with_step(3),
/// ]);
/// # let _ = (TWO, SIGNED, ODD, EITHER);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntForm {
    pieces: &'static [IntPiece],
}

impl IntForm {
    /// Build a form from pieces sorted by `lo`. They may overlap.
    ///
    /// # Panics
    ///
    /// The pieces must be sorted. Each step must be positive, and lead from
    /// `lo` to `hi`. Zero must never be negative. Pieces must span at most
    /// `u128::MAX`, as all primitive integers do.
    #[must_use]
    pub const fn new(pieces: &'static [IntPiece]) -> Self {
        let mut index = 0;
        while index < pieces.len() {
            let IntPiece { lo, hi, step } = pieces[index];
            assert!(step != 0, "typekin zero step");
            assert!(
                !(lo.negative && lo.magnitude == 0
                    || hi.negative && hi.magnitude == 0),
                "typekin negative integer zero"
            );
            assert!(!hi.is_below(lo), "typekin empty piece");
            assert!(
                !lo.negative
                    || hi.negative
                    || lo.magnitude.checked_add(hi.magnitude).is_some(),
                "typekin piece span exceeds u128"
            );
            assert!(pieces[index].contains(hi), "typekin piece step violated");
            assert!(
                index == 0 || !lo.is_below(pieces[index - 1].lo),
                "typekin piece order violated"
            );
            index += 1;
        }
        return Self { pieces };
    }

    /// The pieces, sorted by `lo`.
    #[must_use]
    pub const fn pieces(&self) -> &'static [IntPiece] {
        return self.pieces;
    }
}

/// The integers an [`IntKin`](crate::IntKin) type can hold.
///
/// It answers two questions, which differ where callers can write the value
/// field directly:
///
/// - What may other types assume? The form and the table: every value the
///   type can hold, which proofs use.
/// - What does validation accept? `min`, `max`, and `domain_dsl`, for callers
///   to read.
///
/// [`IntDomain::new`] starts from every value of the raw type, and each
/// `with_*` builder replaces one part. Each returns an unvouched domain, even
/// when called on a vouched one, so [`vouched`](Self::vouched) comes last.
///
/// The fields are private so that no safe code can change a domain after its
/// author vouched for it.
#[derive(Clone, Copy)]
pub struct IntDomain<T> {
    /// Whether the raw type is signed (e.g. `true` for `i16`).
    signed: bool,

    /// The width of the raw type (e.g. 16 for `u16` and `i16`).
    bits: u32,

    /// Every value the type can hold, otherwise the reason why typekin cannot
    /// create that set.
    form: Result<IntForm, &'static str>,

    /// Every value the type can hold, by specifying every individual value.
    /// Only 8-bit types can afford this or when domain doesn't have too many
    /// values. Preferred over `self.form`.
    table: Option<&'static [bool; 256]>,

    /// The least and greatest accepted value.
    extremes: Option<(T, T)>,

    /// The accepted domain in typekin's syntax, such as
    /// `1..=9 & self::is_odd(_)`, for people to read.
    domain_dsl: Option<&'static str>,

    /// A hash of the type's name and source location, by which a literal
    /// macro (e.g. `network_port!`) recognizes the type it was generated
    /// for; 0 if unset.
    declaration: u64,

    /// The author's promise that the form and the table are right. Without
    /// it, other types still validate the values they get from this one.
    vouch: Vouch<T>,
}

impl<T> IntDomain<T> {
    /// Every value of the raw integer type.
    ///
    /// # Panics
    ///
    /// `bits` must be a primitive integer width (8, 16, 32, 64 or 128).
    #[must_use]
    pub const fn new(
        signed: bool,
        bits: u32,
    ) -> Self {
        return Self {
            signed,
            bits,
            form: Ok(IntForm {
                pieces: IntPiece::full(signed, bits),
            }),
            table: None,
            extremes: None,
            domain_dsl: None,
            declaration: 0,
            vouch: None,
        };
    }

    /// Whether the raw type is signed.
    #[must_use]
    pub const fn signed(&self) -> bool {
        return self.signed;
    }

    /// The raw type's bit width.
    #[must_use]
    pub const fn bits(&self) -> u32 {
        return self.bits;
    }

    /// Publish the set as a union of progressions.
    #[must_use]
    pub const fn with_form(
        mut self,
        form: IntForm,
    ) -> Self {
        self.form = Ok(form);
        self.vouch = None;
        return self;
    }

    /// Publish why the set has no form, for diagnostics.
    #[must_use]
    pub const fn without_form(
        mut self,
        reason: &'static str,
    ) -> Self {
        self.form = Err(reason);
        self.vouch = None;
        return self;
    }

    /// Every value the type can hold, or why typekin cannot write that set.
    pub const fn form(&self) -> Result<IntForm, &'static str> {
        return self.form;
    }

    /// Publish membership for every raw value in ascending order.
    ///
    /// # Panics
    ///
    /// Only an 8-bit type has such a table.
    #[must_use]
    pub const fn with_table(
        mut self,
        table: &'static [bool; 256],
    ) -> Self {
        assert!(self.bits == 8, "typekin table needs an 8-bit type");
        self.table = Some(table);
        self.vouch = None;
        return self;
    }

    /// The membership table, indexed by the value plus 128 when signed,
    /// or by the value itself when unsigned.
    #[must_use]
    pub const fn table(&self) -> Option<&'static [bool; 256]> {
        return self.table;
    }

    /// The domain in typekin's syntax, such as
    /// `(1..=9 | 20..=30) & self::is_even(_)`, for people to read; `None`
    /// where no domain is written: the type accepts every value or, like a
    /// packed record, checks it in its own way. Proofs never use it.
    #[must_use]
    pub const fn domain_dsl(&self) -> Option<&'static str> {
        return self.domain_dsl;
    }

    /// Publish the domain as written.
    #[must_use]
    pub const fn with_domain_dsl(
        mut self,
        domain_dsl: &'static str,
    ) -> Self {
        self.domain_dsl = Some(domain_dsl);
        self.vouch = None;
        return self;
    }

    /// Record a hash of the type's name and source location. A literal macro
    /// (`network_port!`) compares it with its own, to be sure that the `Port` it
    /// finds is the type it was generated for.
    #[must_use]
    pub const fn with_declaration(
        mut self,
        hash: u64,
    ) -> Self {
        self.declaration = hash;
        self.vouch = None;
        return self;
    }

    /// The declaration hash, zero by default.
    #[must_use]
    pub const fn declaration(&self) -> u64 {
        return self.declaration;
    }

    /// Promise that proofs may rely on this domain.
    ///
    /// # Safety
    ///
    /// For every `T` safe code can obtain, `raw()` must return an integer
    /// of the published sign and width. Every such value must belong to the
    /// form if present **and** to the table if present. This includes the
    /// values of any published extremes and values read from packed fields.
    /// Other types may skip validation on this promise and rely on the
    /// result in unsafe code.
    #[allow(unsafe_code)]
    #[must_use]
    pub const unsafe fn vouched(mut self) -> Self {
        self.vouch = Some(core::marker::PhantomData);
        return self;
    }

    /// Whether proofs may trust this domain for `T`.
    #[must_use]
    pub const fn is_vouched(&self) -> bool {
        return self.vouch.is_some();
    }

    /// Whether this field alone proves that the packed record is never zero,
    /// because the field never is. Unlike the fit check, an unvouched field
    /// cannot prove it: a wrong answer would put zero in a `NonZero`.
    #[doc(hidden)]
    #[must_use]
    pub const fn vouches_non_zero(&self) -> bool {
        if !self.is_vouched() {
            return false;
        }
        if let Some(table) = self.table {
            return !table[if self.signed { 128 } else { 0 }];
        }
        let Ok(form) = self.form
        else {
            return false;
        };
        let mut index = 0;
        while index < form.pieces.len() {
            if form.pieces[index].contains(IntValue::new(0)) {
                return false;
            }
            index += 1;
        }
        return true;
    }
}

impl<T: Copy> IntDomain<T> {
    /// Publish the least and greatest accepted values.
    #[must_use]
    pub const fn with_extremes(
        mut self,
        min: T,
        max: T,
    ) -> Self {
        self.extremes = Some((min, max));
        self.vouch = None;
        return self;
    }

    /// The least accepted value, if known.
    #[must_use]
    pub const fn min(&self) -> Option<T> {
        return match self.extremes {
            Some((min, _)) => Some(min),
            None => None,
        };
    }

    /// The greatest accepted value, if known.
    #[must_use]
    pub const fn max(&self) -> Option<T> {
        return match self.extremes {
            Some((_, max)) => Some(max),
            None => None,
        };
    }
}
