use crate::vouch::Vouch;

/// The primitive type of floating-point domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FloatKind {
    /// `f32`, with bit patterns zero-extended to `u64`.
    F32,
    /// `f64`.
    F64,
}

/// `(lo_bits, lo_inclusive, hi_bits, hi_inclusive)` in a [`FloatForm`].
pub type FloatInterval = (u64, bool, u64, bool);

impl FloatKind {
    /// Decode a bit pattern for comparison, widening `f32` exactly.
    ///
    /// # Panics
    ///
    /// An `f32` bit pattern must fit in 32 bits.
    #[must_use]
    pub const fn value(
        self,
        bits: u64,
    ) -> f64 {
        return match self {
            Self::F32 => {
                assert!(bits <= u32::MAX as u64, "typekin invalid f32 bits");
                f32::from_bits(bits as u32) as f64
            }
            Self::F64 => f64::from_bits(bits),
        };
    }

    #[must_use]
    const fn full(self) -> &'static [FloatInterval] {
        const F32: &[FloatInterval] = &[
            (
                f32::NEG_INFINITY.to_bits() as u64,
                true,
                f32::INFINITY.to_bits() as u64,
                true,
            ),
        ];
        const F64: &[FloatInterval] = &[
            (
                f64::NEG_INFINITY.to_bits(),
                true,
                f64::INFINITY.to_bits(),
                true,
            ),
        ];
        return match self {
            Self::F32 => F32,
            Self::F64 => F64,
        };
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Flags {
    nan: bool,
    neg_zero: bool,
    pos_zero: bool,
}

impl Flags {
    const ALL: Self = Self {
        nan: true,
        neg_zero: true,
        pos_zero: true,
    };
}

/// A union of intervals with exact bit-pattern endpoints.
///
/// The intervals decide membership for nonzero numbers, infinities included.
/// The three flags alone decide membership for NaN and the two zeros, even
/// for an empty interval list or an interval spanning zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FloatForm {
    kind: FloatKind,
    intervals: &'static [FloatInterval],
    flags: Flags,
}

impl FloatForm {
    /// Build a form from `(lo_bits, lo_inclusive, hi_bits, hi_inclusive)`
    /// intervals of the given kind. For `f32` use `value.to_bits() as u64`.
    ///
    /// # Panics
    ///
    /// Endpoints must be non-NaN patterns of the given kind. Intervals must
    /// be nonempty, disjoint and sorted in increasing numeric order.
    #[must_use]
    pub const fn new(
        kind: FloatKind,
        intervals: &'static [FloatInterval],
        nan: bool,
        neg_zero: bool,
        pos_zero: bool,
    ) -> Self {
        let mut prev = f64::NEG_INFINITY;
        let mut inclusive = false;
        let mut index = 0;
        while index < intervals.len() {
            let (lo, left, hi, right) = intervals[index];
            let lo = kind.value(lo);
            let hi = kind.value(hi);
            assert!(
                lo < hi || lo == hi && left && right,
                "typekin invalid float interval"
            );
            assert!(
                prev < lo || prev == lo && !(inclusive && left),
                "typekin float interval order violated"
            );
            prev = hi;
            inclusive = right;
            index += 1;
        }
        return Self {
            kind,
            intervals,
            flags: Flags {
                nan,
                neg_zero,
                pos_zero,
            },
        };
    }

    /// The primitive kind of the endpoints.
    #[must_use]
    pub const fn kind(&self) -> FloatKind {
        return self.kind;
    }

    /// Sorted intervals as `(lo_bits, lo_inclusive, hi_bits, hi_inclusive)`.
    #[must_use]
    pub const fn intervals(&self) -> &'static [FloatInterval] {
        return self.intervals;
    }

    /// Whether the form admits NaN.
    #[must_use]
    pub const fn admits_nan(&self) -> bool {
        return self.flags.nan;
    }

    /// Whether the form admits negative zero.
    #[must_use]
    pub const fn admits_neg_zero(&self) -> bool {
        return self.flags.neg_zero;
    }

    /// Whether the form admits positive zero.
    #[must_use]
    pub const fn admits_pos_zero(&self) -> bool {
        return self.flags.pos_zero;
    }
}

/// The floats a [`FloatKin`](crate::FloatKin) type can hold.
///
/// Every `with_*` builder returns an unvouched domain, even when called on
/// a vouched one.
pub struct FloatDomain<T> {
    kind: FloatKind,
    intervals: Result<&'static [FloatInterval], &'static str>,
    flags: Flags,
    /// The least and greatest accepted value, `None` if unknown.
    extremes: Option<(T, T)>,
    domain_dsl: Option<&'static str>,
    declaration: u64,
    vouch: Vouch<T>,
}

impl<T: Copy> Copy for FloatDomain<T> {}

impl<T: Copy> Clone for FloatDomain<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> FloatDomain<T> {
    /// Every raw value of the given kind, including NaN and both zeros.
    #[must_use]
    pub const fn new(kind: FloatKind) -> Self {
        return Self {
            kind,
            intervals: Ok(kind.full()),
            flags: Flags::ALL,
            extremes: None,
            domain_dsl: None,
            declaration: 0,
            vouch: None,
        };
    }

    /// The primitive type of the raw value.
    #[must_use]
    pub const fn kind(&self) -> FloatKind {
        return self.kind;
    }

    /// Publish the intervals and the NaN and zero flags together.
    ///
    /// # Panics
    ///
    /// The form must be of the domain's primitive kind.
    #[must_use]
    pub const fn with_form(
        mut self,
        form: FloatForm,
    ) -> Self {
        assert!(
            self.kind as u8 == form.kind as u8,
            "typekin float kind mismatch"
        );
        self.intervals = Ok(form.intervals);
        self.flags = form.flags;
        self.vouch = None;
        return self;
    }

    /// Publish why the set has no form. This admits NaN and both zeros
    /// unless narrowed afterwards with [`Self::with_flags`].
    #[must_use]
    pub const fn with_no_form(
        mut self,
        reason: &'static str,
    ) -> Self {
        self.intervals = Err(reason);
        self.flags = Flags::ALL;
        self.vouch = None;
        return self;
    }

    /// The published intervals and flags, if a form is available.
    #[must_use]
    pub const fn form(&self) -> Option<FloatForm> {
        return match self.intervals {
            Ok(intervals) => Some(FloatForm {
                kind: self.kind,
                intervals,
                flags: self.flags,
            }),
            Err(_) => None,
        };
    }

    /// Why the domain has no form, or the empty string if it has one.
    #[must_use]
    pub const fn no_form(&self) -> &'static str {
        return match self.intervals {
            Ok(_) => "",
            Err(reason) => reason,
        };
    }

    /// Set the NaN and zero flags, even where no form is available.
    #[must_use]
    pub const fn with_flags(
        mut self,
        nan: bool,
        neg_zero: bool,
        pos_zero: bool,
    ) -> Self {
        self.flags = Flags {
            nan,
            neg_zero,
            pos_zero,
        };
        self.vouch = None;
        return self;
    }

    /// Whether a value may be NaN.
    #[must_use]
    pub const fn admits_nan(&self) -> bool {
        return self.flags.nan;
    }

    /// Whether a value may be negative zero.
    #[must_use]
    pub const fn admits_neg_zero(&self) -> bool {
        return self.flags.neg_zero;
    }

    /// Whether a value may be positive zero.
    #[must_use]
    pub const fn admits_pos_zero(&self) -> bool {
        return self.flags.pos_zero;
    }

    /// The domain in typekin's syntax, such as
    /// `(1..=9 | 20..=30) & self::is_even(_)`, for people to read; `None`
    /// where the type accepts every value. Proofs never use it.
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
    /// For every `T` safe code can obtain, `raw()` must return a float of
    /// the published kind. Each nonzero number must lie in the intervals
    /// if present. NaN and each signed zero must be admitted by their
    /// respective flags, even without a form. This includes any published
    /// extremes. Other types may skip validation on this promise and rely
    /// on the result in unsafe code.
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
}

impl<T: Copy> FloatDomain<T> {
    /// Publish the least and greatest accepted non-NaN values.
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

    /// The least accepted non-NaN value, if known.
    #[must_use]
    pub const fn min(&self) -> Option<T> {
        return match self.extremes {
            Some((min, _)) => Some(min),
            None => None,
        };
    }

    /// The greatest accepted non-NaN value, if known.
    #[must_use]
    pub const fn max(&self) -> Option<T> {
        return match self.extremes {
            Some((_, max)) => Some(max),
            None => None,
        };
    }
}
