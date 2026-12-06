//! The bodies of the fallible conversions `try_into_{target}`: a value `r`
//! of one primitive as another, `Ok` only where it survives exactly. The
//! integral wrappers and the runtime's primitive layer (`rt::render`) emit
//! the same bodies.

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};

use crate::zmachinery::zz_values::{
    F,
    N,
    Num,
    Width,
    by_width_grouped,
    pointer_width_cfg,
};

/// The bodies converting `r` of `source` to `target` where the conversion
/// is lossy, each with its `cfg`: `cfg` is the lossy widths' own, which the
/// float cases replace; `lossless` says at which widths every value the
/// source can hold converts exactly.
pub(crate) fn lossy_bodies(
    source: Num,
    target: Num,
    cfg: TokenStream,
    lossless: impl Fn(Width) -> bool,
) -> Vec<(TokenStream, TokenStream)> {
    let source_ident = format_ident!("{}", source.name());
    let target_ident = format_ident!("{}", target.name());
    let (source_ident, target_ident) = (&source_ident, &target_ident);
    return match (source, target) {
        (Num::Int(repr), Num::Int(it)) => {
            vec![
                (
                    cfg,
                    lossy_int_to_int_body(repr, it, source_ident, target_ident),
                ),
            ]
        }
        (Num::Float(_), Num::Float(_)) => {
            vec![(cfg, lossy_float_to_float_body(source_ident, target_ident))]
        }
        (Num::Float(float), Num::Int(it)) => {
            assert!(
                cfg.is_empty(),
                "float to integer conversions are lossy at every width",
            );
            float_to_int_bodies(float, it, source_ident, target_ident)
        }
        (Num::Int(repr), Num::Float(float)) => int_to_float_bodies(
            repr,
            float,
            source_ident,
            target_ident,
            |width| !lossless(width),
        ),
    };
}

/// `#prelude return if #condition { Ok(t) } else { Err(()) };`
fn cast_result(
    prelude: TokenStream,
    condition: TokenStream,
) -> TokenStream {
    return quote! {
        #prelude

        return if #condition {
            ::core::result::Result::Ok(t)
        }
        else {
            ::core::result::Result::Err(())
        };
    };
}

/// The round trip, plus the sign where only one side is signed.
fn lossy_int_to_int_body(
    repr: N,
    it: N,
    source: &Ident,
    target: &Ident,
) -> TokenStream {
    let sign_check = match (repr.is_signed(), it.is_signed()) {
        (false, true) => quote! { t >= 0 },
        (true, false) => quote! { r >= 0 },
        _ => quote! { true },
    };
    return cast_result(
        quote! {
            let t = r as #target;
            let s = t as #source;
        },
        quote! { s == r && #sign_check },
    );
}

/// Narrowing keeps NaN (ADR 0004) and infinities; a finite value must
/// survive the round trip.
fn lossy_float_to_float_body(
    source: &Ident,
    target: &Ident,
) -> TokenStream {
    return cast_result(
        quote! { let t = r as #target; },
        quote! { t as #source == r || r.is_nan() },
    );
}

/// `as` saturates to `MIN`/`MAX` and maps NaN to zero. When `MAX` is
/// exactly representable in the float, the round trip alone rejects every
/// out-of-range value, NaN, and fractions (a saturated result only equals
/// `r` when `r` is `MIN` or `MAX` itself). Otherwise, `MAX` rounds up to
/// `2^bits` (`2^(bits-1)` signed), which also needs the exclusive upper
/// bound; `MIN` is a power of two and always exact. `usize` and `isize` get
/// one variant per pointer width.
fn float_to_int_bodies(
    float: F,
    it: N,
    source: &Ident,
    target: &Ident,
) -> Vec<(TokenStream, TokenStream)> {
    let exact = |width: Width| {
        return it.magnitude_bits_for_pointer_width(width)
            <= float.mantissa_digits();
    };
    let round_trip = cast_result(
        quote! { let t = r as #target; },
        quote! { t as #source == r },
    );
    let bounded = upper_bounds(it, float, |width| !exact(width))
        .into_iter()
        .map(|(cfg, hi)| {
            return (
                cfg,
                cast_result(
                    quote! { let t = r as #target; },
                    quote! { t as #source == r && r < #hi },
                ),
            );
        });
    return pointer_width_cfg(exact)
        .map(|cfg| (cfg, round_trip))
        .into_iter()
        .chain(bounded)
        .collect();
}

/// A round trip catches rounding, except where `MAX` rounds up to `2^bits`
/// (`2^(bits-1)` signed) and saturates back to `MAX`; one body per width
/// where the conversion is `lossy`.
fn int_to_float_bodies(
    repr: N,
    float: F,
    source: &Ident,
    target: &Ident,
    lossy: impl Fn(Width) -> bool,
) -> Vec<(TokenStream, TokenStream)> {
    return upper_bounds(repr, float, lossy)
        .into_iter()
        .map(|(cfg, hi)| {
            return (
                cfg,
                cast_result(
                    quote! { let t = r as #target; },
                    quote! { t as #source == r && t < #hi },
                ),
            );
        })
        .collect();
}

/// The exclusive upper bound `2^bits` (`2^(bits-1)` signed) of `it` as a
/// `float` literal, one entry per distinct value over the widths where
/// `applies`. `2^128` overflows `f32` to infinity, which bounds every finite
/// `f32`.
fn upper_bounds(
    it: N,
    float: F,
    applies: impl Fn(Width) -> bool,
) -> Vec<(TokenStream, TokenStream)> {
    let literal = |width: Width| {
        let exponent = it.magnitude_bits_for_pointer_width(width);
        return match (float, exponent) {
            (F::F032, 128..) => None,
            _ => Some(crate::zmachinery::zz_values::pow2_literal(exponent)),
        };
    };
    let values = Width::ALL.map(|width| applies(width).then(|| literal(width)));
    return by_width_grouped(values)
        .into_iter()
        .filter_map(|(cfg, value)| {
            let hi = match value? {
                Some(value) => {
                    let value = syn::LitFloat::new(&value, Span::call_site());
                    quote! { #value }
                }
                None => quote! { ::core::primitive::f32::INFINITY },
            };
            return Some((cfg, hi));
        })
        .collect();
}
