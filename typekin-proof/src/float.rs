//! Which floats a type can hold.
//!
//! A [`FloatForm`] describes them as ranges ([`FloatInterval`]). A range can't
//! contain NaN, and it can't tell `-0.0` from `+0.0`. So [`FloatFlags`] says
//! which of these three are included.
//!
//! There is no table as for 8-bit integers: even `f32` has over four billion
//! values.

use crate::vouch::Vouch;

/// Whether the raw type is `f32` or `f64`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum FloatKind {
    F32 = 0,
    F64 = 1,
}

impl FloatKind {
    /// The float that `bits` stand for. Every `f32` fits an `f64` exactly.
    ///
    /// # Panics
    ///
    /// If this is `F32` and `bits` needs more than 32 bits.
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

/// The floats from `lo` to `hi` (inclusive).
///
/// The ends are stored as the bits of the float. For an `f32` these are the
/// lower 32 bits; it is not converted to `f64` first.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FloatInterval {
    /// The bits of the smallest float.
    pub lo: u64,

    /// The bits of the largest float.
    pub hi: u64,
}

impl FloatInterval {
    const ALL_F32: &'static [Self] =
        &[Self::f32(f32::NEG_INFINITY, f32::INFINITY)];
    const ALL_F64: &'static [Self] =
        &[Self::f64(f64::NEG_INFINITY, f64::INFINITY)];

    /// Every number of a float type, as one range.
    #[must_use]
    pub(crate) const fn full(kind: FloatKind) -> &'static [Self] {
        return match kind {
            FloatKind::F32 => Self::ALL_F32,
            FloatKind::F64 => Self::ALL_F64,
        };
    }

    /// Every `f32` from `lo` to `hi`.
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

    /// Every `f64` from `lo` to `hi`.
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

/// Which of the special values are included: NaN and the two zeros.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FloatFlags {
    /// Every kind of NaN.
    pub nan: bool,

    /// `-0.0`.
    pub neg_zero: bool,

    /// `+0.0`.
    pub pos_zero: bool,
}

impl FloatFlags {
    /// None of them.
    pub const NONE: Self = Self {
        nan: false,
        neg_zero: false,
        pos_zero: false,
    };

    /// Both zeros, but not NaN.
    pub const ZEROS: Self = Self {
        nan: false,
        neg_zero: true,
        pos_zero: true,
    };

    /// All of them.
    pub const ALL: Self = Self {
        nan: true,
        neg_zero: true,
        pos_zero: true,
    };
}

/// A set of floats, made of ranges.
///
/// The ranges decide about every number except zero, infinity included. The
/// flags alone decide about NaN and the two zeros, even if a range goes across
/// zero.
///
/// This is because NaN is neither smaller nor larger than any number, and
/// `-0.0` counts as equal to `+0.0`.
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
    flags: FloatFlags,
    intervals: &'static [FloatInterval],
}

impl FloatForm {
    /// A set of `f32`s. Make its ranges with [`FloatInterval::f32`].
    ///
    /// # Panics
    ///
    /// If a range is empty or ends in NaN, or if the ranges overlap or are not
    /// sorted.
    #[must_use]
    pub const fn f32(
        intervals: &'static [FloatInterval],
        flags: FloatFlags,
    ) -> Self {
        return Self::new(FloatKind::F32, intervals, flags);
    }

    /// A set of `f64`s. Make its ranges with [`FloatInterval::f64`].
    ///
    /// # Panics
    ///
    /// If a range is empty or ends in NaN, or if the ranges overlap or are not
    /// sorted.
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

    /// Whether these are `f32`s or `f64`s.
    #[must_use]
    pub const fn kind(&self) -> FloatKind {
        return self.kind;
    }

    /// The ranges, sorted.
    #[must_use]
    pub const fn intervals(&self) -> &'static [FloatInterval] {
        return self.intervals;
    }

    /// Whether NaN and the two zeros are included.
    #[must_use]
    pub const fn flags(&self) -> FloatFlags {
        return self.flags;
    }
}

/// What a float type says about its values ([`FloatKin`](crate::FloatKin)).
///
/// It starts with every value of the raw type, and each `with_*` function
/// changes one part. That also takes back the promise, so call
/// [`vouched`](Self::vouched) last.
///
/// The fields are private, so that safe code can't change a domain after the
/// promise.
#[derive(Clone, Copy)]
pub struct FloatDomain<T> {
    /// Whether the raw type is `f32` or `f64`.
    kind: FloatKind,

    /// The numbers the type can hold, except zero, or why they can't be
    /// described as ranges.
    intervals: Result<&'static [FloatInterval], &'static str>,

    /// Whether the type can hold NaN and the two zeros. This is known even
    /// without ranges.
    flags: FloatFlags,

    /// The smallest and the largest accepted value, if known.
    extremes: Option<(T, T)>,

    /// The accepted domain in typekin's syntax, such as
    /// `0.0..=1.0 & self::is_step(_)`.
    domain_dsl: Option<&'static str>,

    /// A hash of the type's name and source location. A literal macro (`unit!`)
    /// uses it to recognize the type it was made for. 0 if unset.
    declaration: u64,

    /// The promise that the ranges and the flags are right. Without it, other
    /// types still check the values they get from this one.
    vouch: Vouch<T>,
}

impl<T> FloatDomain<T> {
    /// Starts with every value of the raw type, including NaN and both zeros.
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

    /// Whether the raw type is `f32` or `f64`.
    #[must_use]
    pub const fn kind(&self) -> FloatKind {
        return self.kind;
    }

    /// Sets the values the type can hold: the ranges and the flags.
    ///
    /// # Panics
    ///
    /// If the form is for the other float type.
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

    /// Says why the values can't be described as ranges. Error messages show
    /// it. NaN and both zeros then count as possible, unless you call
    /// [`with_flags`](Self::with_flags) afterwards.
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

    /// The values the type can hold, or why they can't be described as ranges.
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

    /// Sets whether the type can hold NaN and the two zeros, even if there are
    /// no ranges.
    #[must_use]
    pub const fn with_flags(
        mut self,
        flags: FloatFlags,
    ) -> Self {
        self.flags = flags;
        self.vouch = None;
        return self;
    }

    /// Whether the type can hold NaN and the two zeros. This is known even if
    /// there are no ranges.
    #[must_use]
    pub const fn flags(&self) -> FloatFlags {
        return self.flags;
    }

    /// The domain as you would write it, such as `0.0..=1.0 &
    /// self::is_step(_)`, or `_` if every value is accepted. `None` only if a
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
    /// as `unit!` compares it with its own, to be sure that it found the type
    /// it was made for.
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
    /// [`min`](Self::min) and [`max`](Self::max), `raw()` must return a float
    /// of the published type. It must be
    ///
    /// - in the ranges, if there are any and it is a number other than zero,
    /// - and allowed by the flags, if it is NaN or a zero. This also applies
    ///   without ranges.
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

impl<T: Copy> FloatDomain<T> {
    /// Sets the smallest and the largest accepted value, not counting NaN.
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

    /// The smallest accepted value, not counting NaN, if known.
    #[must_use]
    pub const fn min(&self) -> Option<T> {
        return match self.extremes {
            Some((min, _)) => Some(min),
            None => None,
        };
    }

    /// The largest accepted value, not counting NaN, if known.
    #[must_use]
    pub const fn max(&self) -> Option<T> {
        return match self.extremes {
            Some((_, max)) => Some(max),
            None => None,
        };
    }
}
