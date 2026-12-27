//! The settings that only floats have. All others are in `integral::cfg`.
//!
//! The difficult part is comparing. NaN is not equal to itself, and `-0.0 ==
//! 0.0` although they are different numbers. So not every float type can have
//! `Eq`, `Ord` and `Hash`.

use proc_macro2::Span;
use syn::parse::ParseStream;

use crate::domain::float::MathProvider;
use crate::typ::integral::cfg::{
    Cfg,
    Kind,
};
use crate::typ::integral::flags::IntegralFlag;
use crate::zmachinery::flags::Flag as _;
use crate::zmachinery::runner::MkErr as _;

impl Cfg {
    /// Turns on what floats have by default. `float_math` is on if it is known
    /// where functions such as `sin` come from.
    pub(crate) fn apply_float_defaults(&mut self) {
        for &flag in IntegralFlag::FLOAT_DEFAULT_ON {
            self.flags.set(flag, true);
        }
        let nightly = matches!(
            self.explicit_flag(IntegralFlag::Nightly),
            Some((true, _))
        );
        self.flags.set(
            IntegralFlag::FloatMath,
            nightly || self.math != MathProvider::Core,
        );
    }

    /// Turns off `Eq`, `Ord` and `Hash` if an `ieee_float` can be NaN. The
    /// other two float macros don't have that problem: `total_float` compares
    /// NaN like any other value, and for `normalized_float` it is never valid.
    pub(crate) fn apply_float_totality(&mut self) {
        if self.kind != Kind::IeeeFloat || !self.validation.admits_nan() {
            return;
        }
        self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!(
                "{name} requires a NaN-free float type; use normalized_float, \
                which rejects NaN, or total_float, which orders it"
            );
        });
    }

    /// Decides what to do about `-0.0`.
    ///
    /// An `ieee_float` that can be both `-0.0` and `0.0` gets no `Eq`, `Ord`
    /// and `Hash`. They would say that both are the same, but `1.0 / x` is
    /// different for them.
    ///
    /// A `normalized_float` stores `-0.0` as `0.0`. So its domain must include
    /// both or neither. Otherwise a value could be valid before it is stored,
    /// but not after.
    pub(crate) fn settle_float_zeros(&mut self) -> syn::Result<()> {
        let Some(domain) = self.validation.float_domain()
        else {
            return Ok(());
        };
        let (negative, positive) =
            (domain.contains(-0.0), domain.contains(0.0));
        match self.kind {
            Kind::IeeeFloat if negative && positive => {
                self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
                    let name = flag.name();
                    return format!(
                        "{name} requires a float domain that admits at most \
                        one zero: -0.0 and +0.0 compare equal yet differ; use \
                        normalized_float, which stores -0.0 as +0.0, or \
                        total_float, which orders them apart"
                    );
                });
            }
            Kind::NormalizedFloat if negative != positive => {
                let (admitted, rejected) = match positive {
                    true => ("+0.0", "-0.0"),
                    false => ("-0.0", "+0.0"),
                };
                let span = self.validation.domain.as_ref().map(|it| it.span);
                return span.unwrap_or_else(Span::call_site).fail(format!(
                    "normalized_float stores -0.0 as +0.0, so its domain must \
                    admit both zeros or neither, but it admits {admitted} and \
                    not {rejected}; add {{0.0}} or remove it with !{{0.0}}"
                ));
            }
            _ => {}
        }
        return Ok(());
    }

    /// Reads the settings of `#[typekin::ieee_float]`.
    pub(crate) fn parse_ieee_float(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::IeeeFloat);
    }

    /// Reads the settings of `#[typekin::total_float]`.
    pub(crate) fn parse_total_float(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::TotalFloat);
    }

    /// Reads the settings of `#[typekin::normalized_float]`.
    pub(crate) fn parse_normalized_float(
        input: ParseStream
    ) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::NormalizedFloat);
    }
}
