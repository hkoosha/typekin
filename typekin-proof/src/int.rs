use crate::within::{
    self,
    Piece,
    less,
    residue,
};
use crate::{
    Extremes,
    Vouch,
};

/// A union of integer progressions with one common modulus.
///
/// Each piece `(residue, lo_negative, lo, hi_negative, hi)` describes
/// `lo, lo + modulus, …, hi` with both ends in sign and magnitude.
/// The residue is Euclidean: for instance, `-1` has residue `2` modulo `3`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Form {
    modulus: u128,
    pieces: &'static [Piece],
}

impl Form {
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
        pieces: &'static [Piece],
    ) -> Self {
        assert!(modulus != 0, "typekin zero modulus");
        let mut index = 0;
        while index < pieces.len() {
            let (r, lo_neg, lo, hi_neg, hi) = pieces[index];
            let lo = (lo_neg, lo);
            let hi = (hi_neg, hi);
            assert!(
                !(lo.0 && lo.1 == 0 || hi.0 && hi.1 == 0),
                "typekin negative integer zero"
            );
            assert!(!less(hi, lo), "typekin empty piece");
            assert!(
                !lo.0 || hi.0 || lo.1.checked_add(hi.1).is_some(),
                "typekin piece span exceeds u128"
            );
            assert!(
                residue(lo, modulus) == r && residue(hi, modulus) == r,
                "typekin piece residue violated"
            );
            if index > 0 {
                let (prev, _, _, neg, end) = pieces[index - 1];
                assert!(
                    prev < r || prev == r && less((neg, end), lo),
                    "typekin piece order violated"
                );
            }
            index += 1;
        }
        return Self { modulus, pieces };
    }

    // The const parameter gives each raw type a static piece, including
    // the full u128 range without ever computing 2^128.
    const fn full<const BITS: u32>(signed: bool) -> Self {
        let pieces: &'static [Piece] = if signed {
            const {
                &[
                    (
                        0,
                        true,
                        1u128 << (BITS - 1),
                        false,
                        (1u128 << (BITS - 1)) - 1,
                    ),
                ]
            }
        }
        else {
            const { &[(0, false, 0, false, u128::MAX >> (128 - BITS))] }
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
    pub const fn pieces(&self) -> &'static [Piece] {
        return self.pieces;
    }

    /// The modulus and pieces together, for the proof engines.
    #[doc(hidden)]
    #[must_use]
    pub const fn as_tuple(&self) -> (u128, &'static [Piece]) {
        return (self.modulus, self.pieces);
    }
}

/// The integers an [`IntKin`](crate::IntKin) type can hold.
///
/// The form and table describe the API domain. The optional extremes and
/// text describe the accepted domain, which may be narrower. Every `with_*`
/// builder returns an unvouched domain, even when called on a vouched one.
pub struct IntDomain<T> {
    signed: bool,
    bits: u32,
    form: Result<Form, &'static str>,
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
            8 => Form::full::<8>(signed),
            16 => Form::full::<16>(signed),
            32 => Form::full::<32>(signed),
            64 => Form::full::<64>(signed),
            128 => Form::full::<128>(signed),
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
        form: Form,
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
    pub const fn form(&self) -> Option<Form> {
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

    /// Record the declaration hash checked by the literal macro.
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

    /// Prove that the published values fit a packed field's window. The
    /// check applies even to unvouched data; only a vouched field may skip
    /// masking and validation when the record is built.
    #[doc(hidden)]
    pub const fn assert_window(
        &self,
        width: u32,
        (head, wide, cannot): (&str, &str, &str),
    ) {
        if self.bits < width {
            within::refute(wide, (false, self.bits as u128));
        }
        if self.bits == width {
            return;
        }

        // The window is narrower than the raw type, so even the unsigned
        // upper bound fits without shifting by 128.
        let (min, max) = if self.signed {
            let half = 1u128 << (width - 1);
            ((true, half), (false, half - 1))
        }
        else {
            ((false, 0), (false, (1u128 << width) - 1))
        };
        // The exact table takes precedence over a conservative hull.
        if let Some(table) = self.table {
            let bias = if self.signed { 128 } else { 0 };
            let mut index = 0;
            while index < table.len() {
                if table[index] {
                    let raw = index as i32 - bias;
                    let value = (raw < 0, raw.unsigned_abs() as u128);
                    if less(value, min) || less(max, value) {
                        within::refute(head, value);
                    }
                }
                index += 1;
            }
            return;
        }
        let form = match self.form {
            Ok(form) => form,
            Err(why) => within::explain(cannot, why),
        };
        if let Some(value) = within::outside(form.as_tuple(), min, max) {
            within::refute(head, value);
        }
    }

    /// Whether this field proves the packed record cannot be zero. Unlike
    /// the fit check, this promise cannot come from an unvouched field.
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
        // Zero belongs only to residue zero. Its pieces come first, so a
        // single membership query needs no subset walk or stride budget.
        let mut index = 0;
        while index < form.pieces.len() {
            let (residue, negative, lo, hi_negative, _) = form.pieces[index];
            if residue != 0 || (!negative && lo != 0) {
                break;
            }
            if !hi_negative {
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
