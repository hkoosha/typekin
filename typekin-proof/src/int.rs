//! Which integers a type can hold.
//!
//! There can be 2^128 of them, too many to list. So an [`IntForm`] describes
//! them as a few ranges with steps ([`IntPiece`]), such as 0, 3, 6, …, 99. The
//! proofs compare these ranges, not every single value.
//!
//! An 8-bit type has only 256 values, so it can also publish a table that says
//! for each one whether it is valid. Typekin can't turn your own functions into
//! ranges, but it can run them to fill the table. So if there is a table, the
//! proofs use it.

use crate::vouch::Vouch;

/// Any integer from `i128::MIN` to `u128::MAX`. No primitive type covers both
/// ends, so the sign and the distance from zero are stored separately. Zero is
/// never negative.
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

    /// An integer that is zero or more. Unlike [`new`](Self::new), it can be
    /// above `i128::MAX`.
    #[must_use]
    pub const fn gte0(magnitude: u128) -> Self {
        return Self {
            negative: false,
            magnitude,
        };
    }

    /// An integer that is zero or less, by its distance from zero: 5 stands for
    /// -5.
    #[must_use]
    pub(crate) const fn lte0(magnitude: u128) -> Self {
        return Self {
            negative: magnitude != 0,
            magnitude,
        };
    }

    /// The same bits as `value as u128`.
    #[must_use]
    pub(crate) const fn bits(self) -> u128 {
        return match self.negative {
            true => self.magnitude.wrapping_neg(),
            false => self.magnitude,
        };
    }

    /// The rest after dividing by `step`. It is never negative: -7 divided by 3
    /// leaves 2, because -7 = -9 + 2.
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

    /// `self < other`.
    // FIXME: implement `Ord` instead once constants can call it.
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

    /// `self + distance`, or `None` above `u128::MAX`.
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
        return Some(Self::lte0(self.magnitude - distance));
    }

    /// How far it is up to `other`. `None` if `other` is smaller, or if the
    /// distance doesn't fit a `u128`.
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

    /// The first of `self`, `self + step`, `self + 2 * step`, … that is above
    /// `bound`. Starting at 10 with a step of 6, the first above 20 is 22.
    /// `None` if it would be above `u128::MAX`.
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

    /// The first of `self + step`, `self + 2 * step`, … that is above `self +
    /// distance`. `None` if it would be above `u128::MAX`.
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

    /// The smaller of the two, or `value` if there is no `least` yet.
    // FIXME: use `Ord::min` once constants can call it.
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

/// The integers `lo`, `lo + step`, …, `hi`. From 0 to 9 with a step of 3, these
/// are 0, 3, 6 and 9.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntPiece {
    /// The smallest number.
    pub lo: IntValue,

    /// The largest number.
    pub hi: IntValue,

    /// How far apart the numbers are, at least 1.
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

    /// Every value of a primitive type, such as 0 to 255 for `u8`.
    ///
    /// # Panics
    ///
    /// If `bits` is not 8, 16, 32, 64 or 128.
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

    /// Every integer from `lo` to `hi`. For numbers above `i128::MAX`, use
    /// [`gte0`](Self::gte0).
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

    /// Every integer from `lo` to `hi`, which can be above `i128::MAX`.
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

    /// Keeps only every `step`-th number, starting at `lo`. The last one must
    /// be `hi`.
    #[must_use]
    pub const fn with_step(
        mut self,
        step: u128,
    ) -> Self {
        self.step = step;
        return self;
    }

    /// The rest that every number of the piece leaves when divided by the step.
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

/// A set of integers, made of pieces.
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
    /// Makes a set from pieces that are sorted by their smallest number. They
    /// may overlap.
    ///
    /// # Panics
    ///
    /// If the pieces are not sorted, or if one of them is wrong:
    ///
    /// - `hi` is below `lo`;
    /// - the step is 0, or it doesn't lead from `lo` to `hi`;
    /// - an end is a negative zero;
    /// - `hi` is more than `u128::MAX` above `lo`.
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

    /// The pieces, sorted by their smallest number.
    #[must_use]
    pub const fn pieces(&self) -> &'static [IntPiece] {
        return self.pieces;
    }
}

/// What an integer type says about its values ([`IntKin`](crate::IntKin)).
///
/// If the value field is public, these two can differ:
///
/// - The values the type can *hold*: the form and the table. Proofs use them.
/// - The values it *accepts*: `min`, `max` and `domain_dsl`. They are for you
///   to read.
///
/// It starts with every value of the raw type, and each `with_*` function
/// changes one part. That also takes back the promise, so call
/// [`vouched`](Self::vouched) last.
///
/// The fields are private, so that safe code can't change a domain after the
/// promise.
#[derive(Clone, Copy)]
pub struct IntDomain<T> {
    /// Whether the raw type is signed (e.g. `true` for `i16`).
    signed: bool,

    /// The width of the raw type (e.g. 16 for `u16` and `i16`).
    bits: u32,

    /// Every value the type can hold, otherwise the reason that set cannot be
    /// defined at compile time
    form: Result<IntForm, &'static str>,

    /// Every value the type can hold, by specifying every individual value.
    /// Only 8-bit types can have one. Preferred over `self.form`.
    table: Option<&'static [bool; 256]>,

    /// The smallest and the largest accepted value.
    extremes: Option<(T, T)>,

    /// The accepted domain in typekin's syntax, such as
    /// `1..=9 & self::is_odd(_)`.
    domain_dsl: Option<&'static str>,

    /// A hash of the type's name and source location. A literal macro (e.g.
    /// `network_port!`) uses it to recognize the type it was made for. 0 if
    /// unset.
    declaration: u64,

    /// The promise that the form and the table are right. Without it, other
    /// types still check the values they get from this one.
    vouch: Vouch<T>,
}

impl<T> IntDomain<T> {
    /// Starts with every value of the signed raw type with this many bits: `i16`
    /// for 16.
    ///
    /// # Panics
    ///
    /// If `bits` is not 8, 16, 32, 64 or 128.
    #[must_use]
    pub const fn of_signed(bits: u32) -> Self {
        return Self::full(true, bits);
    }

    /// Starts with every value of the unsigned raw type with this many bits:
    /// `u16` for 16.
    ///
    /// # Panics
    ///
    /// If `bits` is not 8, 16, 32, 64 or 128.
    #[must_use]
    pub const fn of_unsigned(bits: u32) -> Self {
        return Self::full(false, bits);
    }

    /// Starts with every value of the raw type.
    #[must_use]
    const fn full(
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

    /// The number of bits of the raw type.
    #[must_use]
    pub const fn bits(&self) -> u32 {
        return self.bits;
    }

    /// Sets the values the type can hold.
    #[must_use]
    pub const fn with_form(
        mut self,
        form: IntForm,
    ) -> Self {
        self.form = Ok(form);
        self.vouch = None;
        return self;
    }

    /// Says why the values can't be described as ranges. Error messages show
    /// it.
    #[must_use]
    pub const fn without_form(
        mut self,
        reason: &'static str,
    ) -> Self {
        self.form = Err(reason);
        self.vouch = None;
        return self;
    }

    /// The values the type can hold, or why they can't be described as ranges.
    pub const fn form(&self) -> Result<IntForm, &'static str> {
        return self.form;
    }

    /// Sets which values the type can hold, with one `bool` per value, from the
    /// smallest value to the largest.
    ///
    /// # Panics
    ///
    /// If the raw type doesn't have 8 bits.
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

    /// Which values the type can hold. The entry for `value` is at `value +
    /// 128` if the raw type is signed, and at `value` if not.
    #[must_use]
    pub const fn table(&self) -> Option<&'static [bool; 256]> {
        return self.table;
    }

    /// The domain as you would write it, such as `(1..=9 | 20..=30) &
    /// self::is_even(_)`, or `_` if every value is accepted. A packed record
    /// lists its fields: `#[bits(0..8)] id: PageId`. `None` only if a
    /// handwritten type leaves it out. Proofs never use it.
    #[must_use]
    pub const fn domain_dsl(&self) -> Option<&'static str> {
        return self.domain_dsl;
    }

    /// Sets [`domain_dsl`](Self::domain_dsl).
    #[must_use]
    pub const fn with_domain_dsl(
        mut self,
        domain_dsl: &'static str,
    ) -> Self {
        self.domain_dsl = Some(domain_dsl);
        self.vouch = None;
        return self;
    }

    /// Sets a hash of the type's name and source location. A literal macro such
    /// as `network_port!` compares it with its own, to be sure that it found
    /// the type it was made for.
    #[must_use]
    pub const fn with_declaration(
        mut self,
        hash: u64,
    ) -> Self {
        self.declaration = hash;
        self.vouch = None;
        return self;
    }

    /// The hash set by [`with_declaration`](Self::with_declaration), 0 if there
    /// is none.
    #[must_use]
    pub const fn declaration(&self) -> u64 {
        return self.declaration;
    }

    /// Promises that this domain is right, so that other types may skip their
    /// checks.
    ///
    /// # Safety
    ///
    /// For every `T` that safe code can get hold of, including
    /// [`min`](Self::min), [`max`](Self::max) and values read from packed
    /// fields, `raw()` must return a value that
    ///
    /// - has the published sign and number of bits,
    /// - is in the form, if there is one,
    /// - and is marked in the table, if there is one.
    ///
    /// Unsafe code may rely on this, so a wrong promise can cause undefined
    /// behavior.
    #[allow(unsafe_code)]
    #[must_use]
    pub const unsafe fn vouched(mut self) -> Self {
        self.vouch = Some(core::marker::PhantomData);
        return self;
    }

    /// Whether the author promised that this domain is right.
    #[must_use]
    pub const fn is_vouched(&self) -> bool {
        return self.vouch.is_some();
    }
}

impl<T: Copy> IntDomain<T> {
    /// Sets the smallest and the largest accepted value.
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

    /// The smallest accepted value, if known.
    #[must_use]
    pub const fn min(&self) -> Option<T> {
        return match self.extremes {
            Some((min, _)) => Some(min),
            None => None,
        };
    }

    /// The largest accepted value, if known.
    #[must_use]
    pub const fn max(&self) -> Option<T> {
        return match self.extremes {
            Some((_, max)) => Some(max),
            None => None,
        };
    }
}
