//! The float kinds' configuration: their entry parsers, and the defaults and
//! checks `Cfg::resolve` applies to `ieee_float`, `total_float`, and
//! `normalized_float` alone.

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
    /// Float kind defaults, applied after the struct defaults and before
    /// overlays. Totality flags start on and are settled after the user's
    /// flags (`apply_float_totality`).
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

    /// With primitive equality, `Eq`, `Ord`, and `Hash` need a domain
    /// that rejects NaN, and one zero (`settle_float_zeros`).
    /// `total_float` orders every bit pattern instead, and
    /// `normalized_float` rejects NaN itself.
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

    /// `-0.0` and `+0.0` compare equal, yet their reciprocals differ. A
    /// `ieee_float` admitting both has no `Eq`, `Ord`, or `Hash`, which would
    /// call them the same value. A `normalized_float` stores `-0.0` as
    /// `+0.0`, so its domain must admit both zeros or neither: validation
    /// and proofs then decide alike before and after normalization.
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

    pub(crate) fn parse_ieee_float(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::IeeeFloat);
    }

    pub(crate) fn parse_total_float(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::TotalFloat);
    }

    pub(crate) fn parse_normalized_float(
        input: ParseStream
    ) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::NormalizedFloat);
    }
}
