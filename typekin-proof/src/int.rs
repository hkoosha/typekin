//! What an integer-backed type publishes: [`IntDomain`], and [`IntForm`], the
//! way it writes a set of integers.
//!
//! A type may hold 2^128 values, so the set cannot be a list. An [`IntForm`]
//! writes it as a few ranges, each with a step, which the proofs in `within`
//! compare without visiting each value. An 8-bit type has only 256 values,
//! so it can also publish a table with one `bool` per value. The table is
//! exact even where a function decides, which a form cannot
//! describe, so checks prefer it.

use crate::domain::{
    Extremes,
    Vouch,
};
use crate::within::{
    self,
    IntPiece,
    IntValue,
    less,
};

/// A set of integers, written as the union of its pieces.
///
/// Each [`IntPiece`] holds `lo, lo + step, …, hi`. Any set can be written
/// this way, if need be with one piece per value: a step above 1 only
/// shortens a periodic set, such as the odd numbers. Build a form in a
/// constant, where the borrowed pieces are `'static`:
///
/// ```
/// use typekin_proof::{IntForm, IntPiece};
///
/// // 1..=9 or 20..=29
/// const TWO: IntForm =
///     IntForm::new(&[IntPiece::new(1, 9), IntPiece::new(20, 29)]);
/// // -9..=-3 or -1..=5
/// const SIGNED: IntForm =
///     IntForm::new(&[IntPiece::new(-9, -3), IntPiece::new(-1, 5)]);
/// // The odd numbers in 1..=9
/// const ODD: IntForm = IntForm::new(&[IntPiece::new(1, 9).with_step(2)]);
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
            assert!(!less(hi, lo), "typekin empty piece");
            assert!(
                !lo.negative
                    || hi.negative
                    || lo.magnitude.checked_add(hi.magnitude).is_some(),
                "typekin piece span exceeds u128"
            );
            assert!(pieces[index].contains(hi), "typekin piece step violated");
            assert!(
                index == 0 || !less(lo, pieces[index - 1].lo),
                "typekin piece order violated"
            );
            index += 1;
        }
        return Self { pieces };
    }

    // The const parameter gives each raw type a static piece, including
    // the full u128 range without ever computing 2^128.
    const fn full<const BITS: u32>(signed: bool) -> Self {
        let pieces: &'static [IntPiece] = if signed {
            const {
                let shift = 128 - BITS;
                &[IntPiece::new(i128::MIN >> shift, i128::MAX >> shift)]
            }
        }
        else {
            const { &[IntPiece::gte0(0, u128::MAX >> (128 - BITS))] }
        };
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
pub struct IntDomain<T> {
    signed: bool,
    bits: u32,
    form: Result<IntForm, &'static str>,
    table: Option<&'static [bool; 256]>,
    extremes: Extremes<T>,
    domain_dsl: Option<&'static str>,
    declaration: u64,
    vouch: Vouch<T>,
}

impl<T: Copy> Copy for IntDomain<T> {}

impl<T: Copy> Clone for IntDomain<T> {
    fn clone(&self) -> Self {
        *self
    }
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
        let form = match bits {
            8 => IntForm::full::<8>(signed),
            16 => IntForm::full::<16>(signed),
            32 => IntForm::full::<32>(signed),
            64 => IntForm::full::<64>(signed),
            128 => IntForm::full::<128>(signed),
            _ => panic!("typekin invalid integer width"),
        };
        return Self {
            signed,
            bits,
            form: Ok(form),
            table: None,
            extremes: Extremes::NONE,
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
    pub const fn with_no_form(
        mut self,
        reason: &'static str,
    ) -> Self {
        self.form = Err(reason);
        self.vouch = None;
        return self;
    }

    /// The published progressions, if available.
    pub const fn form(&self) -> Option<IntForm> {
        return match self.form {
            Ok(form) => Some(form),
            Err(_) => None,
        };
    }

    /// Why the domain has no form, or the empty string if it has one.
    #[must_use]
    pub const fn no_form(&self) -> &'static str {
        return match self.form {
            Ok(_) => "",
            Err(reason) => reason,
        };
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
    pub const fn table(&self) -> Option<&'static [bool; 256]> {
        return self.table;
    }

    /// The domain in typekin's syntax, such as
    /// `(1..=9 | 20..=30) & self::is_even(_)`, for people to read; `None`
    /// where the type accepts every value. Proofs never use it.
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
    /// (`port!`) compares it with its own, to be sure that the `Port` it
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

    /// Prove that the published values fit a packed field's window, the bits
    /// the record gives it: a 4-bit field must never hold 16. The check
    /// applies even to unvouched data; only a vouched field may skip masking
    /// and validation when the record is built.
    #[doc(hidden)]
    pub const fn assert_window(
        &self,
        width: u32,
        (head, wide, cannot): (&str, &str, &str),
    ) {
        if self.bits < width {
            within::fail_with_value(wide, IntValue::gte0(self.bits as u128));
        }
        if self.bits == width {
            return;
        }

        // The window is narrower than the raw type, so even the unsigned
        // upper bound fits without shifting by 128.
        let (min, max) = if self.signed {
            let half = 1i128 << (width - 1);
            (IntValue::new(-half), IntValue::new(half - 1))
        }
        else {
            (IntValue::new(0), IntValue::gte0((1u128 << width) - 1))
        };
        // The exact table takes precedence over a conservative hull.
        if let Some(table) = self.table {
            let bias = if self.signed { 128 } else { 0 };
            let mut index = 0;
            while index < table.len() {
                if table[index] {
                    let value = IntValue::new(index as i128 - bias);
                    if less(value, min) || less(max, value) {
                        within::fail_with_value(head, value);
                    }
                }
                index += 1;
            }
            return;
        }
        let form = match self.form {
            Ok(form) => form,
            Err(why) => within::fail_with_reason(cannot, why),
        };
        if let Some(value) = within::outside(form.pieces, min, max) {
            within::fail_with_value(head, value);
        }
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
        self.extremes = Extremes::new(min, max);
        self.vouch = None;
        return self;
    }

    /// The least accepted value, if known.
    pub const fn min(&self) -> Option<T> {
        return self.extremes.min;
    }

    /// The greatest accepted value, if known.
    pub const fn max(&self) -> Option<T> {
        return self.extremes.max;
    }
}
