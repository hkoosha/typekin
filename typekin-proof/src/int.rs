//! What an integer-backed type publishes: [`IntDomain`], and [`IntForm`], the
//! way it writes a set of integers.
//!
//! A type may hold 2^128 values, so the set cannot be a list. A [`IntForm`]
//! writes it as a few ranges with a stride, which the proofs in `within`
//! compare without visiting each value. An 8-bit type has only 256 values,
//! so it can also publish a table with one `bool` per value. The table is
//! exact even where a `valid` callback decides, which a form cannot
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
    residue,
};

/// A set of integers, written as ranges that share one stride.
///
/// Each [`IntPiece`] holds `lo, lo + modulus, …, hi`. Build a form in a
/// constant, where the borrowed pieces are `'static`:
///
/// ```
/// use typekin_proof::{IntForm, IntPiece};
///
/// // 1..=9 or 20..=29
/// const TWO: IntForm =
///     IntForm::ranges(&[IntPiece::new(1, 9), IntPiece::new(20, 29)]);
/// // -9..=-3 or -1..=5
/// const SIGNED: IntForm =
///     IntForm::ranges(&[IntPiece::new(-9, -3), IntPiece::new(-1, 5)]);
/// // The even numbers in -4..=10
/// const EVEN: IntForm = IntForm::new(2, &[IntPiece::new(-4, 10)]);
/// // The odd numbers in 1..=9
/// const ODD: IntForm =
///     IntForm::new(2, &[IntPiece::new(1, 9).with_residue(1)]);
/// # let _ = (TWO, SIGNED, EVEN, ODD);
/// ```
///
/// The residue is what every member leaves when divided by the modulus, so
/// with modulus 1 it is always 0. It repeats what `lo` already says, so that
/// pieces can be sorted and matched by it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntForm {
    modulus: u128,
    pieces: &'static [IntPiece],
}

impl IntForm {
    /// Build a form from disjoint pieces sorted by `(residue, lo)`.
    ///
    /// # Panics
    ///
    /// The modulus must be positive. Each piece must be nonempty, both ends
    /// must have the stated residue, and zero must never be negative. Pieces
    /// must span at most `u128::MAX`, as all primitive integers do. Pieces
    /// with the same residue must not overlap or be out of order.
    #[must_use]
    pub const fn new(
        modulus: u128,
        pieces: &'static [IntPiece],
    ) -> Self {
        assert!(modulus != 0, "typekin zero modulus");
        let mut index = 0;
        while index < pieces.len() {
            let IntPiece { residue: r, lo, hi } = pieces[index];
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
            assert!(
                residue(lo, modulus) == r && residue(hi, modulus) == r,
                "typekin piece residue violated"
            );
            if index > 0 {
                let prev = pieces[index - 1];
                assert!(
                    prev.residue < r || prev.residue == r && less(prev.hi, lo),
                    "typekin piece order violated"
                );
            }
            index += 1;
        }
        return Self { modulus, pieces };
    }

    /// Build a form of plain ranges, sorted and disjoint: modulus 1.
    ///
    /// # Panics
    ///
    /// As [`new`](Self::new) does.
    #[must_use]
    pub const fn ranges(pieces: &'static [IntPiece]) -> Self {
        return Self::new(1, pieces);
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
        return Self { modulus: 1, pieces };
    }

    /// The positive stride of every piece.
    #[must_use]
    pub const fn modulus(&self) -> u128 {
        return self.modulus;
    }

    /// The pieces, in `(residue, lo)` order.
    #[must_use]
    pub const fn pieces(&self) -> &'static [IntPiece] {
        return self.pieces;
    }

    /// The form as the proof engines borrow it.
    #[doc(hidden)]
    #[must_use]
    pub const fn view(&self) -> within::IntSet<'static> {
        return within::IntSet::new(self.modulus, self.pieces);
    }
}

/// The integers an [`IntKin`](crate::IntKin) type can hold.
///
/// It answers two questions, which differ under `refine`:
///
/// - What may other types assume? The form and the table: the published
///   values, which proofs use.
/// - What does the type accept? `min`, `max`, and `text`: possibly fewer
///   values, for callers to read.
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

    /// The accepted domain as written, if published beside the extremes.
    pub const fn text(&self) -> Option<&'static str> {
        return self.extremes.text;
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
        if let Some(value) = within::outside(form.view(), min, max) {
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
        // Only a piece of residue 0 can hold zero, and those come first. One
        // that starts at or below zero and does not end below it does.
        let mut index = 0;
        while index < form.pieces.len() {
            let IntPiece { residue, lo, hi } = form.pieces[index];
            if residue != 0 || (!lo.negative && lo.magnitude != 0) {
                break;
            }
            if !hi.negative {
                return false;
            }
            index += 1;
        }
        return true;
    }
}

impl<T: Copy> IntDomain<T> {
    /// Publish the least and greatest accepted values and the domain as
    /// written. Use `""` when there is no written domain.
    #[must_use]
    pub const fn with_extremes(
        mut self,
        min: T,
        max: T,
        text: &'static str,
    ) -> Self {
        self.extremes = Extremes::new(min, max, text);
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
