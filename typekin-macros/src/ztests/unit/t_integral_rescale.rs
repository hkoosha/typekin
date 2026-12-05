//! `Rescale` friends and the clamping constructors: typekin's own
//! diagnostics, the map's arithmetic beyond what a consumer can sweep, and
//! token details a consumer cannot observe.

#[cfg(test)]
mod expand {
    use syn::ItemStruct;
    use syn::parse::{
        Parse,
        ParseStream,
    };

    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;

    /// An integral or float configuration (`float`) expanded for `source`.
    fn expansion(
        config: &str,
        source: &str,
        float: bool,
    ) -> syn::Result<String> {
        let config = match float {
            true => syn::parse_str::<FloatCfg>(config)?.0,
            false => syn::parse_str::<Cfg>(config)?,
        };
        let item = syn::parse_str::<ItemStruct>(source)?;
        return ekran(Box::new(config), item).map(|it| it.to_string());
    }

    pub(crate) fn expanded(
        config: &str,
        source: &str,
    ) -> String {
        let expansion = expansion(config, source, false);
        assert!(expansion.is_ok(), "{config}: {:?}", expansion.err());
        return expansion.unwrap();
    }

    pub(crate) fn error(
        config: &str,
        source: &str,
    ) -> String {
        let expansion = expansion(config, source, false);
        assert!(expansion.is_err(), "{config}: {source}");
        return expansion.unwrap_err().to_string();
    }

    pub(crate) fn float_error(
        config: &str,
        source: &str,
    ) -> String {
        let expansion = expansion(config, source, true);
        assert!(expansion.is_err(), "{config}: {source}");
        return expansion.unwrap_err().to_string();
    }

    /// A float configuration.
    struct FloatCfg(Cfg);

    impl Parse for FloatCfg {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            return Cfg::parse_float(input).map(Self);
        }
    }
}

/// One test per `Rescale` diagnostic typekin reports during expansion.
#[cfg(test)]
mod rescale_diagnostics {
    use super::expand::{
        error,
        float_error,
    };

    const SOURCE: &str = "pub struct Percent(u8);";

    #[test]
    fn target_with_holes_is_rejected() {
        let config = "domain = ..=10 | 20..=30, friend = _(u8) -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`Rescale` maps onto one interval, but the domain is not one \
            interval"
        );
    }

    #[test]
    fn target_with_holes_at_one_width_names_it() {
        let config = "domain = ..=10 | 100_000..=100_001, friend = _(u8) -> \
            Rescale";
        let error = error(config, "pub struct Wide(usize);");

        assert_eq!(
            error,
            "`Rescale` maps onto one interval, but the domain is not one \
            interval at 32-bit pointer width"
        );
    }

    #[test]
    fn target_with_callbacks_is_rejected() {
        let config = "valid = is_small, friend = _(u8) -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`Rescale` maps onto one interval, but `valid = is_small` is \
            opaque"
        );
    }

    #[test]
    fn refined_target_is_rejected() {
        let config = "domain = ..=100, refine = ..=50, friend = _(u8) -> \
            Rescale";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`Rescale` maps onto the hull of `domain`, but `refine` accepts \
            only part of it, and rescaled values would change when `refine` \
            widens; remove `refine` or this friend"
        );
    }

    #[test]
    fn float_source_is_rejected() {
        let config = "friend = _(f32) -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(error, "`Rescale` supports integer sources only");
    }

    #[test]
    fn self_friend_is_rejected() {
        let config = "friend = _(Self) -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a type rescales onto itself unchanged; remove this friend"
        );
    }

    #[test]
    fn own_name_friend_is_rejected() {
        let config = "friend = _(Percent) -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a type rescales onto itself unchanged; remove this friend"
        );
    }

    #[test]
    fn via_the_target_is_rejected() {
        let config = "friend = _(Reading) via Percent -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a type rescales onto itself unchanged; `via` must name another \
            type"
        );
    }

    #[test]
    fn explicit_conversion_is_rejected() {
        let config = "friend = level(Level) -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`Rescale` converts through the source's raw value; write \
            `_(Level)`"
        );
    }

    #[test]
    fn facet_friend_is_rejected() {
        let config = "facet = int { friend = _(u8) -> Rescale }";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "facet friends only support `Math` and `Bit` capabilities"
        );
    }

    #[test]
    fn float_target_is_rejected() {
        let config = "friend = _(u8) -> Rescale";
        let error = float_error(config, "pub struct Unit(f64);");

        assert_eq!(error, "`Rescale` supports integer wrappers only");
    }

    #[test]
    fn bitflag_root_friend_is_rejected() {
        let config = "friend = _(u8) -> Rescale";
        let this = syn::parse_str::<crate::bitflag::Cfg>(config);
        assert!(this.is_err(), "{config}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`Rescale` belongs in the nested `integral = [...]` friend list"
        );
    }

    #[test]
    fn text_friend_is_rejected() {
        let config = "friend = _(String) -> Rescale";
        let this = syn::parse_str::<crate::text::maker::Cfg>(config);
        assert!(this.is_err(), "{config}");

        assert_eq!(this.unwrap_err().to_string(), "unknown text capability");
    }

    #[test]
    fn round_without_a_rescale_friend_is_rejected() {
        let config = "domain = ..=100, round = floor";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`round` selects how `Rescale` friends round, and there is none; \
            declare one or remove `round`"
        );
    }

    #[test]
    fn unknown_rounding_mode_is_rejected() {
        let config = "round = nearest, friend = _(u8) -> Rescale";
        let error = error(config, SOURCE);

        assert_eq!(error, "expected `half_away`, `floor`, or `ceil`");
    }

    #[test]
    fn round_in_a_facet_is_rejected() {
        let config = "facet = int { round = floor }";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`round` is wrapper-wide and cannot be configured inside a facet"
        );
    }
}

/// One test per clamping diagnostic typekin reports during expansion.
#[cfg(test)]
mod clamping_diagnostics {
    use super::expand::{
        error,
        float_error,
    };

    const SOURCE: &str = "pub struct Percent(u8);";
    const FLOAT: &str = "pub struct Unit(f64);";

    #[test]
    fn explicit_make_clamped_on_holes_is_rejected() {
        let config = "domain = ..=10 | 20..=30, with = fn_make_clamped";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`make_clamped` clamps into a domain that is one interval at every \
            pointer width, but the domain is not one interval; remove `with = \
            fn_make_clamped`"
        );
    }

    #[test]
    fn explicit_from_f64_clamped_on_holes_is_rejected() {
        let config = "domain = ..=10 | 20..=30, with = fn_from_f64_clamped";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`from_f64_clamped` clamps into a domain that is one interval at \
            every pointer width, but the domain is not one interval; remove \
            `with = fn_from_f64_clamped`"
        );
    }

    #[test]
    fn explicit_make_clamped_on_holes_at_one_width_names_it() {
        let config = "domain = ..=10 | 100_000..=100_001, with = \
            fn_make_clamped";
        let error = error(config, "pub struct Wide(usize);");

        assert_eq!(
            error,
            "`make_clamped` clamps into a domain that is one interval at every \
            pointer width, but the domain is not one interval at 32-bit \
            pointer width; remove `with = fn_make_clamped`"
        );
    }

    #[test]
    fn explicit_make_clamped_without_a_domain_is_rejected() {
        let config = "with = fn_make_clamped";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`make_clamped` clamps into the domain, but there is none; remove \
            `with = fn_make_clamped`"
        );
    }

    #[test]
    fn explicit_make_clamped_beside_callbacks_is_rejected() {
        let config = "domain = ..=100, valid = is_small, \
            without = domain_consts, with = fn_make_clamped";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`make_clamped` clamps into a domain that is one interval at every \
            pointer width, but `valid = is_small` is opaque; remove `with = \
            fn_make_clamped`"
        );
    }

    #[test]
    fn explicit_make_clamped_on_a_circular_profile_is_rejected() {
        let config = "profile = circular, domain = ..360, with = \
            fn_make_clamped";
        let error = error(config, "pub struct Degrees(u16);");

        assert_eq!(
            error,
            "fn_make_clamped clamps into a linear order, which circular \
            profiles lack"
        );
    }

    #[test]
    fn explicit_from_f64_clamped_on_a_float_is_rejected() {
        let config = "domain = 0.0..=1.0, with = fn_from_f64_clamped";
        let error = float_error(config, FLOAT);

        assert_eq!(error, "fn_from_f64_clamped requires an integer type");
    }

    #[test]
    fn explicit_float_make_clamped_on_holes_is_rejected() {
        let config = "domain = !{0.5}, with = fn_make_clamped";
        let error = float_error(config, FLOAT);

        assert_eq!(
            error,
            "`make_clamped` clamps into a domain that is one interval of \
            numbers, but the domain is not one; remove `with = \
            fn_make_clamped`"
        );
    }

    #[test]
    fn explicit_float_make_clamped_below_panic_at_anything_is_rejected() {
        let config = "domain = 0.0..=1.0, panic_at = arithmetic, \
            with = fn_make_clamped";
        let error = float_error(config, FLOAT);

        assert_eq!(
            error,
            "`make_clamped` panics on NaN, which panic_at = arithmetic leaves \
            out; remove `with = fn_make_clamped`"
        );
    }
}

/// Expansion details a consumer cannot observe.
#[cfg(test)]
mod tokens {
    use super::expand::expanded;

    #[test]
    fn primitive_sources_are_decided_at_expansion() {
        let config = "domain = ..=100, friend = _(u8) -> Rescale";
        let expansion = expanded(config, "pub struct Percent(u8);");

        assert!(
            !expansion.contains("__typekin_within_explain"),
            "{config}: {expansion}"
        );
        assert!(
            !expansion.contains("const _ : (u128 , u128 , u128 , u128)"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn wrapper_sources_are_forced_during_check() {
        let config = "domain = ..=100, friend = _(Level) -> Rescale";
        let expansion = expanded(config, "pub struct Percent(u8);");

        assert!(
            expansion.contains(
                "const _ : (u128 , u128 , u128 , u128) = < Percent > :: \
                __TYPEKIN_RESCALE_0 ;"
            ),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn rescale_says_it_cannot_fail_validation() {
        let config = "domain = ..=100, friend = _(u8) -> Rescale";
        let expansion = expanded(config, "pub struct Percent(u8);");

        assert!(
            expansion.contains("Cannot fail validation: both hulls are one"),
            "{config}: {expansion}"
        );
        assert!(
            expansion.contains(
                "Cannot fail validation: the hull of `u8` maps linearly onto \
                the domain of `Percent` (`..=100`)"
            ),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn per_width_hulls_differ_by_pointer_width() {
        let config = "friend = _(usize) -> Rescale";
        let expansion = expanded(config, "pub struct Shade(u8);");

        assert!(
            expansion.contains("# [cfg (target_pointer_width = \"16\")]"),
            "{config}: {expansion}"
        );
        assert!(expansion.contains("65535u128"), "{config}: {expansion}");
        assert!(
            expansion.contains("4294967295u128"),
            "{config}: {expansion}"
        );
    }
}

/// The map's arithmetic, typekin's own code, on operands no 8-bit sweep
/// reaches.
#[cfg(test)]
mod arithmetic {
    use crate::integral::rescale_const::{
        __TypekinRescaleHull,
        __typekin_rescale_hull,
        __typekin_rescale_muldiv,
    };

    /// `left * right` as four 64-bit limbs, low first, by schoolbook
    /// multiplication: a reference independent of the map's own.
    fn product(
        left: u128,
        right: u128,
    ) -> [u64; 4] {
        let left = [
            left as u64,
            (left >> 64) as u64,
        ];
        let right = [
            right as u64,
            (right >> 64) as u64,
        ];
        let mut limbs = [0u64; 4];
        for (i, l) in left.into_iter().enumerate() {
            let mut carry = 0u128;
            for (j, r) in right.into_iter().enumerate() {
                let sum = u128::from(l) * u128::from(r)
                    + u128::from(limbs[i + j])
                    + carry;
                limbs[i + j] = sum as u64;
                carry = sum >> 64;
            }
            limbs[i + 2] = carry as u64;
        }
        return limbs;
    }

    /// `quotient * divisor + remainder` as four limbs.
    fn recombined(
        quotient: u128,
        divisor: u128,
        remainder: u128,
    ) -> [u64; 4] {
        let mut limbs = product(quotient, divisor);
        let mut carry = remainder;
        for limb in &mut limbs {
            let sum = u128::from(*limb) + (carry & u128::from(u64::MAX));
            *limb = sum as u64;
            carry = (carry >> 64) + (sum >> 64);
        }
        return limbs;
    }

    #[test]
    fn wide_division_is_exact() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u128;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            return state;
        };
        for _ in 0..10_000 {
            // Divisors of every width; a wide product either way.
            let divisor = (next() >> (next() % 128)) | 1;
            let left = next() % divisor;
            let right = next();
            let (quotient, remainder) =
                __typekin_rescale_muldiv(left, right, divisor);

            assert!(remainder < divisor, "{left} {right} {divisor}");
            assert_eq!(
                recombined(quotient, divisor, remainder),
                product(left, right),
                "{left} {right} {divisor}"
            );
        }
    }

    #[test]
    fn wide_division_at_the_extremes() {
        let max = u128::MAX;
        let (quotient, remainder) = __typekin_rescale_muldiv(max, max, max);

        assert_eq!((quotient, remainder), (max, 0));
        assert_eq!(__typekin_rescale_muldiv(max - 1, max, max), (max - 1, 0));
        assert_eq!(__typekin_rescale_muldiv(0, max, max), (0, 0));
        assert_eq!(__typekin_rescale_muldiv(1, max, max), (1, 0));
    }

    #[test]
    fn interval_form_has_a_hull() {
        let form = (1u128, &[(0u128, true, 5u128, false, 7u128)][..]);
        let hull = __typekin_rescale_hull(Some(form));

        assert!(matches!(
            hull,
            __TypekinRescaleHull::Interval(lo, 12) if lo == (-5i128) as u128
        ));
    }

    #[test]
    fn interleaved_residues_form_one_interval() {
        let pieces = [
            (0u128, false, 0u128, false, 10u128),
            (1u128, false, 1u128, false, 9u128),
        ];
        let hull = __typekin_rescale_hull(Some((2, &pieces[..])));

        assert!(matches!(hull, __TypekinRescaleHull::Interval(0, 10)));
    }

    #[test]
    fn missing_residue_leaves_holes() {
        let pieces = [(0u128, false, 0u128, false, 10u128)];
        let hull = __typekin_rescale_hull(Some((2, &pieces[..])));

        assert!(matches!(hull, __TypekinRescaleHull::Holes));
    }

    #[test]
    fn single_member_is_a_point() {
        let pieces = [(0u128, false, 7u128, false, 7u128)];
        let hull = __typekin_rescale_hull(Some((1, &pieces[..])));

        assert!(matches!(hull, __TypekinRescaleHull::Point));
    }

    #[test]
    fn missing_form_is_opaque() {
        let hull = __typekin_rescale_hull(None);

        assert!(matches!(hull, __TypekinRescaleHull::Opaque));
    }

    #[test]
    fn full_u128_is_one_interval() {
        let pieces = [(0u128, false, 0u128, false, u128::MAX)];
        let hull = __typekin_rescale_hull(Some((1, &pieces[..])));

        assert!(matches!(hull, __TypekinRescaleHull::Interval(0, u128::MAX)));
    }
}
