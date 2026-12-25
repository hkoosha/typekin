use crate::vouch::Vouch;

/// The primitive type of floating-point domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FloatKind {
    F32,
    F64,
}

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
}

/// The floats `lo..=hi`. Both ends are members: where a domain leaves an end
/// out, the interval ends at the next float, so `0.0..1.0` ends at the greatest
/// `f32` or `f64` below 1.
///
/// The ends are kept as `to_bits()` of the form's own kind. An `f32` has its
/// 32 bits in the lower half; it is not converted to `f64`, whose bits differ.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FloatInterval {
    /// The bits of the least member.
    pub lo: u64,
    /// The bits of the greatest member.
    pub hi: u64,
}

impl FloatInterval {
    const ALL_F32: &'static [Self] =
        &[Self::f32(f32::NEG_INFINITY, f32::INFINITY)];
    const ALL_F64: &'static [Self] =
        &[Self::f64(f64::NEG_INFINITY, f64::INFINITY)];

    /// Every number of a primitive float type, as one interval.
    #[must_use]
    pub(crate) const fn full(kind: FloatKind) -> &'static [Self] {
        return match kind {
            FloatKind::F32 => Self::ALL_F32,
            FloatKind::F64 => Self::ALL_F64,
        };
    }

    /// Every `f32` in `lo..=hi`.
    #[must_use]
    pub const fn f32(
        lo: f32,
        hi: f32,
    ) -> Self {
        return Self {
            lo: lo.to_bits() as u64,
            hi: hi.to_bits() as u64,
        };
    }

    /// Every `f64` in `lo..=hi`.
    #[must_use]
    pub const fn f64(
        lo: f64,
        hi: f64,
    ) -> Self {
        return Self {
            lo: lo.to_bits(),
            hi: hi.to_bits(),
        };
    }
}

/// Whether a set of floats holds NaN and each of the two zeros.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FloatFlags {
    /// Any NaN, whatever its sign and payload.
    pub nan: bool,
    /// `-0.0`.
    pub neg_zero: bool,
    /// `+0.0`.
    pub pos_zero: bool,
}

impl FloatFlags {
    /// Neither NaN nor a zero.
    pub const NONE: Self = Self {
        nan: false,
        neg_zero: false,
        pos_zero: false,
    };

    /// Both zeros, but no NaN.
    pub const ZEROS: Self = Self {
        nan: false,
        neg_zero: true,
        pos_zero: true,
    };

    /// NaN and both zeros.
    pub const ALL: Self = Self {
        nan: true,
        neg_zero: true,
        pos_zero: true,
    };
}

/// A union of float intervals.
///
/// The intervals decide membership for nonzero numbers, infinities included.
/// The three flags alone decide membership for NaN and the two zeros, even
/// for an empty interval list or an interval spanning zero.
///
/// ```
/// use typekin_proof::{FloatFlags, FloatForm, FloatInterval};
///
/// // 0.0..=1.0 or 2.0..=3.0, with both zeros and without NaN
/// const TWO: FloatForm = FloatForm::f32(
///     &[
///         FloatInterval::f32(0.0, 1.0),
///         FloatInterval::f32(2.0, 3.0),
///     ],
///     FloatFlags::ZEROS,
/// );
/// // 0.0..1.0
/// const OPEN: FloatForm = FloatForm::f64(
///     &[FloatInterval::f64(0.0, 1.0_f64.next_down())],
///     FloatFlags::ZEROS,
/// );
/// # let _ = (TWO, OPEN);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FloatForm {
    kind: FloatKind,
    intervals: &'static [FloatInterval],
    flags: FloatFlags,
}

impl FloatForm {
    /// A set of `f32`s, its intervals built by [`FloatInterval::f32`].
    ///
    /// # Panics
    ///
    /// No end may be NaN. The intervals must be nonempty, disjoint and sorted.
    #[must_use]
    pub const fn f32(
        intervals: &'static [FloatInterval],
        flags: FloatFlags,
    ) -> Self {
        return Self::new(FloatKind::F32, intervals, flags);
    }

    /// A set of `f64`s, its intervals built by [`FloatInterval::f64`].
    ///
    /// # Panics
    ///
    /// No end may be NaN. The intervals must be nonempty, disjoint and sorted.
    #[must_use]
    pub const fn f64(
        intervals: &'static [FloatInterval],
        flags: FloatFlags,
    ) -> Self {
        return Self::new(FloatKind::F64, intervals, flags);
    }

    #[must_use]
    const fn new(
        kind: FloatKind,
        intervals: &'static [FloatInterval],
        flags: FloatFlags,
    ) -> Self {
        let mut index = 0;
        while index < intervals.len() {
            let FloatInterval { lo, hi } = intervals[index];
            let lo = kind.value(lo);
            assert!(lo <= kind.value(hi), "typekin invalid float interval");
            assert!(
                index == 0 || kind.value(intervals[index - 1].hi) < lo,
                "typekin float interval order violated"
            );
            index += 1;
        }
        return Self {
            kind,
            intervals,
            flags,
        };
    }

    /// The primitive kind of the endpoints.
    #[must_use]
    pub const fn kind(&self) -> FloatKind {
        return self.kind;
    }

    /// The intervals, sorted.
    #[must_use]
    pub const fn intervals(&self) -> &'static [FloatInterval] {
        return self.intervals;
    }

    #[must_use]
    pub(crate) const fn flags(&self) -> FloatFlags {
        return self.flags;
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
///
/// The fields are private so that no safe code can change a domain after its
/// author vouched for it.
#[derive(Clone, Copy)]
pub struct FloatDomain<T> {
    /// The primitive type of the raw value.
    kind: FloatKind,
    /// The nonzero numbers the type can hold, infinities included, or why
    /// typekin cannot write that set, for error messages.
    intervals: Result<&'static [FloatInterval], &'static str>,
    /// Whether the type can hold NaN and each of the two zeros, which is
    /// often known even without intervals.
    flags: FloatFlags,
    /// The least and greatest accepted value, `None` if unknown. They are
    /// values of the type itself, so callers can use them without a check.
    extremes: Option<(T, T)>,
    /// The accepted domain in typekin's syntax, such as
    /// `0.0..=1.0 & self::is_step(_)`, for people to read. `None` where no
    /// domain is written.
    domain_dsl: Option<&'static str>,
    /// A hash of the type's name and source location, by which a literal
    /// macro (`unit!`) recognizes the type it was generated for; 0 if unset.
    declaration: u64,
    /// The author's promise that the intervals and flags are right. Without
    /// it, other types still validate the values they get from this one.
    vouch: Vouch<T>,
}

impl<T> FloatDomain<T> {
    /// Every raw value of the given kind, including NaN and both zeros.
    #[must_use]
    pub const fn new(kind: FloatKind) -> Self {
        return Self {
            kind,
            intervals: Ok(FloatInterval::full(kind)),
            flags: FloatFlags::ALL,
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
    pub const fn without_form(
        mut self,
        reason: &'static str,
    ) -> Self {
        self.intervals = Err(reason);
        self.flags = FloatFlags::ALL;
        self.vouch = None;
        return self;
    }

    /// Every value the type can hold, or why typekin cannot write that set.
    pub const fn form(&self) -> Result<FloatForm, &'static str> {
        return match self.intervals {
            Ok(intervals) => Ok(FloatForm {
                kind: self.kind,
                intervals,
                flags: self.flags,
            }),
            Err(reason) => Err(reason),
        };
    }

    /// Set the NaN and zero flags, even where no form is available.
    #[must_use]
    pub const fn with_flags(
        mut self,
        flags: FloatFlags,
    ) -> Self {
        self.flags = flags;
        self.vouch = None;
        return self;
    }

    #[must_use]
    pub(crate) const fn flags(&self) -> FloatFlags {
        return self.flags;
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
    /// `0.0..=1.0 & self::is_step(_)`, for people to read; `None` where the
    /// type accepts every value. Proofs never use it.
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
