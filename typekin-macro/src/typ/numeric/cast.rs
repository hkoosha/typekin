//! Writes the body of `try_into_u8` and so on: converts `r` to another
//! primitive, and returns an error if that changes the value.
//!
//! All of them work the same way: convert, convert back, and compare. That
//! misses a few cases, so some bodies have one more condition. The facet crate
//! uses the same bodies.

use proc_macro2::{
    Span,
    TokenStream,
};

use crate::zmachinery::quote::quote;
use crate::zmachinery::values::{
    F,
    N,
    Num,
    Width,
    by_width_grouped,
    pointer_width_cfg,
    pow2_literal,
};

/// The bodies that convert `source` to `target`, each with its `cfg`.
///
/// `cfg` says where not every value fits, and `lossless` says where every value
/// does. There is more than one body if the condition depends on the pointer
/// width.
pub(crate) fn lossy_bodies(
    source: Num,
    target: Num,
    cfg: TokenStream,
    lossless: impl Fn(Width) -> bool,
) -> Vec<(TokenStream, TokenStream)> {
    let body = |also: TokenStream| round_trip(source, target, &also);
    return match (source, target) {
        // `200u8 as i8 as u8` is 200 again, although `200u8 as i8` is -56.
        (Num::Int(from), Num::Int(to)) => {
            let also = match (from.is_signed(), to.is_signed()) {
                (false, true) => quote! { && __t >= 0 },
                (true, false) => quote! { && __r >= 0 },
                (true, true) | (false, false) => TokenStream::new(),
            };
            vec![(cfg, body(also))]
        }
        // NaN is not equal to itself, but it can be converted (ADR 0004).
        (Num::Float(_), Num::Float(_)) => {
            vec![(cfg, body(quote! { || __r.is_nan() }))]
        }
        // A float that is too large becomes `MAX`. Converted back, that is a
        // different number, unless `MAX` is rounded up: `u64::MAX as f64` is
        // 2^64. So 2^64 would seem to fit.
        (Num::Float(float), Num::Int(int)) => {
            assert!(
                cfg.is_empty(),
                "float to integer conversions are lossy at every width",
            );
            let max_is_exact = |width: Width| {
                return int.magnitude_bits_for_pointer_width(width)
                    <= float.mantissa_digits();
            };
            let bounded = upper_bounds(int, float, |it| !max_is_exact(it))
                .into_iter()
                .map(|(cfg, end)| (cfg, body(quote! { && __r < #end })));
            pointer_width_cfg(max_is_exact)
                .map(|cfg| (cfg, body(TokenStream::new())))
                .into_iter()
                .chain(bounded)
                .collect()
        }
        // The same the other way round: `u64::MAX` becomes 2^64, which becomes
        // `u64::MAX` again.
        (Num::Int(int), Num::Float(float)) => {
            upper_bounds(int, float, |width| !lossless(width))
                .into_iter()
                .map(|(cfg, end)| (cfg, body(quote! { && __t < #end })))
                .collect()
        }
    };
}

/// Converts, converts back, and compares. `also` is one more condition.
fn round_trip(
    source: Num,
    target: Num,
    also: &TokenStream,
) -> TokenStream {
    return quote! {
        let __t = __r as #target;

        return if __t as #source == __r #also {
            ::core::result::Result::Ok(__t)
        }
        else {
            ::core::result::Result::Err(())
        };
    };
}

/// The first power of two that is too large for `int`, as a float: 2^64 for a
/// `u64`, 2^63 for an `i64`. One for each different pointer width where
/// `applies` is true. 2^128 is too large for an `f32`, so there it is infinity.
fn upper_bounds(
    int: N,
    float: F,
    applies: impl Fn(Width) -> bool,
) -> Vec<(TokenStream, TokenStream)> {
    let exponents = Width::ALL.map(|width| {
        return applies(width)
            .then(|| int.magnitude_bits_for_pointer_width(width));
    });
    return by_width_grouped(exponents)
        .into_iter()
        .filter_map(|(cfg, exponent)| {
            let end = match (float, exponent?) {
                (F::F032, 128..) => quote! { ::core::primitive::f32::INFINITY },
                (_, exponent) => {
                    let end = pow2_literal(exponent);
                    let end = syn::LitFloat::new(&end, Span::call_site());
                    quote! { #end }
                }
            };
            return Some((cfg, end));
        })
        .collect();
}
