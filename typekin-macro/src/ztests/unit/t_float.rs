#[cfg(test)]
mod tests {
    use quote::{
        format_ident,
        quote,
    };
    use syn::parse::{
        Parse,
        ParseStream,
    };

    use crate::domain::float::{
        FloatForm,
        MathProvider,
    };
    use crate::typ::integral::cfg::Cfg;
    use crate::typ::integral::flags::IntegralFlag;
    use crate::typ::integral::maker::{
        ekran,
        ekran_with,
    };
    use crate::typ::integral::overlay::OverlayKind;
    use crate::typ::integral::storage::StoragePlan;
    use crate::zmachinery::zz_values::{
        F,
        FnName,
        Num,
    };

    struct FloatCfg(Cfg);

    impl Parse for FloatCfg {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            return Cfg::parse_float(input).map(Self);
        }
    }

    fn config(input: &str) -> Cfg {
        let this = syn::parse_str::<FloatCfg>(input);
        assert!(this.is_ok(), "{input}: {:?}", this.as_ref().err());
        return this.unwrap().0;
    }

    fn config_error(input: &str) -> String {
        let this = syn::parse_str::<FloatCfg>(input);
        assert!(this.is_err(), "{input}");
        return this.err().unwrap().to_string();
    }

    fn resolved(
        input: &str,
        subject: F,
    ) -> Cfg {
        let mut config = config(input);
        let math = config.math;
        let this = config.validation.resolve(Num::Float(subject), math);
        assert!(this.is_ok(), "{input}: {:?}", this.err());
        return config;
    }

    fn resolve_error(
        input: &str,
        subject: F,
    ) -> String {
        let mut config = config(input);
        let math = config.math;
        let this = config.validation.resolve(Num::Float(subject), math);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err().to_string();
    }

    fn emitted(
        input: &str,
        subject: F,
    ) -> String {
        let validation =
            resolved(input, subject).validation.emit(&quote! { it });
        return quote! { #validation }.to_string();
    }

    fn expansion_of(
        input: &str,
        subject: F,
    ) -> String {
        let mut config = config(input);
        let expansion = config
            .resolve_domain(Num::Float(subject))
            .and_then(|()| {
                return ekran_with(
                    format_ident!("Value"),
                    Box::new(config),
                    StoragePlan::primitive(subject),
                );
            })
            .and_then(|it| it.ekran(&syn::Visibility::Inherited));
        assert!(expansion.is_ok(), "{input}: {:?}", expansion.as_ref().err());
        return expansion.unwrap().to_string();
    }

    fn expansion_error(
        input: &str,
        subject: F,
    ) -> String {
        let mut config = config(input);
        let expansion = config
            .resolve_domain(Num::Float(subject))
            .and_then(|()| {
                return ekran_with(
                    format_ident!("Value"),
                    Box::new(config),
                    StoragePlan::primitive(subject),
                );
            })
            .and_then(|it| it.ekran(&syn::Visibility::Inherited));
        assert!(expansion.is_err(), "{input}");
        return expansion.unwrap_err().to_string();
    }

    fn item_error(
        input: &str,
        source: &str,
    ) -> String {
        let config = config(input);
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(config), item.unwrap());
        assert!(expansion.is_err(), "{input}: {source}");
        return expansion.unwrap_err().to_string();
    }

    fn query(
        input: &str,
        subject: F,
        function: FnName,
    ) -> Option<bool> {
        let config = resolved(input, subject);
        let domain = config.validation.float_domain();
        assert!(domain.is_some(), "{input}");
        return domain.unwrap().query(function);
    }

    // -------------------------------------------------------------------------
    // Domain forms

    #[test]
    fn closed_range_emits_both_bounds() {
        let input = "domain = 0.0..=1.0";
        let emitted = emitted(input, F::F064);

        assert_eq!(emitted, "((it >= (0.0)) && (it <= (1.0)))", "{input}");
    }

    #[test]
    fn type_bound_constant_emits_through_core() {
        let input = "domain = ..f64::MAX";
        let emitted = emitted(input, F::F064);

        assert_eq!(
            emitted, "(it < (:: core :: primitive :: f64 :: MAX))",
            "{input}"
        );
    }

    #[test]
    fn infinity_bound_is_folded_away() {
        let input = "domain = 0.0..=f64::INFINITY";
        let emitted = emitted(input, F::F064);

        assert_eq!(emitted, "(it >= (0.0))", "{input}");
    }

    #[test]
    fn std_consts_path_emits_through_core() {
        let input = "domain = 0.0..std::f64::consts::TAU";
        let emitted = emitted(input, F::F064);

        assert_eq!(
            emitted,
            "((it >= (0.0)) && (it < (:: core :: f64 :: consts :: TAU)))",
            "{input}"
        );
    }

    #[test]
    fn not_nan_predicate_is_emitted() {
        let input = "domain = !is_nan";
        let emitted = emitted(input, F::F064);

        assert_eq!(emitted, "(! ((it) . is_nan ()))", "{input}");
    }

    #[test]
    fn finite_range_drops_redundant_is_finite() {
        let input = "domain = 0.0..=1.0 & is_finite";
        let emitted = emitted(input, F::F064);

        assert_eq!(emitted, "((it >= (0.0)) && (it <= (1.0)))", "{input}");
    }

    // -------------------------------------------------------------------------
    // Domain rejections

    #[test]
    fn integer_literal_is_rejected() {
        let input = "domain = 1..2";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("float literals; write 1.0"), "{error}");
    }

    #[test]
    fn mismatched_suffix_is_rejected() {
        let input = "domain = 1.0f32..";
        let error = resolve_error(input, F::F064);

        assert!(
            error.contains("f32 suffix does not match the f64"),
            "{error}"
        );
    }

    #[test]
    fn mismatched_type_constant_is_rejected() {
        let input = "domain = ..f32::MAX";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("does not match the f64 operand"), "{error}");
    }

    #[test]
    fn nan_constant_is_rejected() {
        let input = "domain = ..f64::NAN";
        let error = config_error(input);

        assert!(error.contains("NaN never compares equal"), "{error}");
    }

    #[test]
    fn overflowing_constant_is_rejected() {
        let input = "domain = ..1e40";
        let error = resolve_error(input, F::F032);

        assert!(error.contains("1e40 overflows f32 to infinity"), "{error}");
    }

    #[test]
    fn inexact_divisor_is_rejected() {
        let input = "domain = mul(0.1)";
        let error = resolve_error(input, F::F064);

        assert!(
            error.contains("0.1 is not exactly representable as f64"),
            "{error}"
        );
    }

    #[test]
    fn zero_divisor_is_rejected() {
        let input = "domain = mul(0.0)";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("division by zero"), "{error}");
    }

    #[test]
    fn empty_range_is_rejected() {
        let input = "domain = 1.0..1.0";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("this range is empty"), "{error}");
    }

    #[test]
    fn unsatisfiable_domain_is_rejected() {
        let input = "domain = ..0.0 & 1.0.. & !{1.0}";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("domain admits no f64 value"), "{error}");
    }

    #[test]
    fn range_below_negative_infinity_admits_no_value() {
        let input = "domain = ..f64::NEG_INFINITY";
        let error = resolve_error(input, F::F064);

        assert_eq!(error, "domain admits no f64 value");
    }

    #[test]
    fn value_and_its_complement_admit_every_value() {
        let input = "domain = {0.5} | !{0.5}";
        let error = resolve_error(input, F::F064);

        assert_eq!(error, "domain admits every f64 value; remove the domain");
    }

    #[test]
    fn underflowing_constant_is_rejected() {
        let input = "domain = 1e-400..";
        let error = resolve_error(input, F::F064);

        assert_eq!(
            error,
            "1e-400 underflows f64 to zero; write 0.0 or a larger magnitude"
        );
    }

    #[test]
    fn constant_underflowing_f32_is_rejected() {
        let input = "domain = ..-1e-50";
        let error = resolve_error(input, F::F032);

        assert_eq!(
            error,
            "-1e-50 underflows f32 to zero; write 0.0 or a larger magnitude"
        );
    }

    #[test]
    fn subnormal_constant_is_accepted() {
        let input = "domain = 1e-310..";
        let config = resolved(input, F::F064);

        assert!(config.validation.float_domain().is_some(), "{input}");
    }

    #[test]
    fn unknown_function_lists_available_ones() {
        let input = "domain = foo in ..=1.0";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("unknown domain function foo"), "{error}");
        assert!(error.contains("abs"), "{error}");
    }

    #[test]
    fn provider_function_needs_a_math_provider() {
        let input = "domain = sqrt in ..=2.0";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("sqrt needs math = std"), "{error}");
    }

    #[test]
    fn std_provider_function_calls_the_inherent_method() {
        let input = "math = std, domain = sqrt in ..=2.0";
        let emitted = emitted(input, F::F064);

        assert_eq!(emitted, "((it) . sqrt () <= (2.0))", "{input}");
    }

    #[test]
    fn provider_function_resolves_with_nightly_core_math() {
        let input = "with = nightly, domain = sqrt in ..=2.0";
        let emitted = emitted(input, F::F032);

        assert_eq!(
            emitted, "(:: core :: f32 :: math :: sqrt (it) <= (2.0))",
            "{input}"
        );
    }

    #[test]
    fn powi_is_rejected() {
        let input = "math = std, domain = powi in ..=2.0";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("powi is not supported"), "{error}");
    }

    #[test]
    fn predicate_used_as_a_lens_is_rejected() {
        let input = "domain = is_nan in {1.0}";
        let error = resolve_error(input, F::F064);

        assert!(error.contains("is_nan is a predicate"), "{error}");
    }

    // -------------------------------------------------------------------------
    // NaN-freeness

    #[test]
    fn nan_freeness_matches_the_resolved_probe() {
        let input = "domain = (0.0..1.0 | 10.0..) & !{0.5}";
        let config = resolved(input, F::F064);
        let domain = config.validation.float_domain().unwrap();

        assert!(!config.validation.admits_nan(), "{input}");
        assert!(!domain.admits_nan(), "{input}");
    }

    // -------------------------------------------------------------------------
    // Query answers

    #[test]
    fn bounded_range_decides_nan_and_finiteness() {
        let input = "domain = 0.0..=1.0";

        assert_eq!(
            query(input, F::F064, FnName::IsNan),
            Some(false),
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsInfinite),
            Some(false),
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsFinite),
            Some(true),
            "{input}"
        );
    }

    #[test]
    fn range_from_zero_leaves_sign_open() {
        let input = "domain = 0.0..=1.0";

        assert_eq!(
            query(input, F::F064, FnName::IsSignPositive),
            None,
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsSignNegative),
            None,
            "{input}"
        );
    }

    #[test]
    fn range_from_zero_leaves_normality_open() {
        let input = "domain = 0.0..=1.0";

        assert_eq!(query(input, F::F064, FnName::IsNormal), None, "{input}");
        assert_eq!(query(input, F::F064, FnName::IsSubnormal), None, "{input}");
    }

    #[test]
    fn positive_range_decides_sign() {
        let input = "domain = 1.0..=2.0";

        assert_eq!(
            query(input, F::F064, FnName::IsSignPositive),
            Some(true),
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsSignNegative),
            Some(false),
            "{input}"
        );
    }

    #[test]
    fn normal_range_decides_normality() {
        let input = "domain = 1.0..=2.0";

        assert_eq!(
            query(input, F::F064, FnName::IsNormal),
            Some(true),
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsSubnormal),
            Some(false),
            "{input}"
        );
    }

    #[test]
    fn excluded_zero_decides_sign_but_not_normality() {
        let input = "domain = 0.0.. & !{0.0}";

        assert_eq!(
            query(input, F::F064, FnName::IsSignPositive),
            Some(true),
            "{input}"
        );
        assert_eq!(query(input, F::F064, FnName::IsNormal), None, "{input}");
    }

    #[test]
    fn subnormal_range_decides_subnormality() {
        let input = "domain = 0.0.. & !{0.0} & ..f64::MIN_POSITIVE";

        assert_eq!(
            query(input, F::F064, FnName::IsSubnormal),
            Some(true),
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsNormal),
            Some(false),
            "{input}"
        );
    }

    #[test]
    fn min_positive_bound_excludes_f32_subnormals() {
        let input = "domain = f32::MIN_POSITIVE..=1.0";

        assert_eq!(
            query(input, F::F032, FnName::IsSubnormal),
            Some(false),
            "{input}"
        );
    }

    #[test]
    fn f32_subnormal_bound_leaves_subnormality_open() {
        let input = "domain = 1.0e-39..=1.0";

        assert_eq!(query(input, F::F032, FnName::IsSubnormal), None, "{input}");
    }

    #[test]
    fn f64_normal_bound_decides_subnormality() {
        let input = "domain = 1.0e-39..=1.0";

        assert_eq!(
            query(input, F::F064, FnName::IsSubnormal),
            Some(false),
            "{input}"
        );
    }

    #[test]
    fn open_range_leaves_finiteness_open() {
        let input = "domain = 1.0..";

        assert_eq!(
            query(input, F::F064, FnName::IsNan),
            Some(false),
            "{input}"
        );
        assert_eq!(query(input, F::F064, FnName::IsFinite), None, "{input}");
        assert_eq!(query(input, F::F064, FnName::IsInfinite), None, "{input}");
    }

    #[test]
    fn not_equal_leaves_nan_open() {
        let input = "domain = !{0.5}";

        assert_eq!(query(input, F::F064, FnName::IsNan), None, "{input}");
    }

    #[test]
    fn negated_predicates_decide_finiteness() {
        let input = "domain = !is_nan & !is_infinite";

        assert_eq!(
            query(input, F::F064, FnName::IsFinite),
            Some(true),
            "{input}"
        );
    }

    #[test]
    fn predicate_decides_its_own_query() {
        let input = "domain = is_normal";

        assert_eq!(
            query(input, F::F064, FnName::IsNormal),
            Some(true),
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsSubnormal),
            Some(false),
            "{input}"
        );
    }

    #[test]
    fn divisibility_leaves_normality_open() {
        let input = "domain = mul(0.25)";

        assert_eq!(
            query(input, F::F064, FnName::IsFinite),
            Some(true),
            "{input}"
        );
        assert_eq!(query(input, F::F064, FnName::IsNormal), None, "{input}");
    }

    #[test]
    fn function_lens_leaves_sign_open() {
        let input = "domain = abs in ..=1.0";

        assert_eq!(
            query(input, F::F064, FnName::IsFinite),
            Some(true),
            "{input}"
        );
        assert_eq!(
            query(input, F::F064, FnName::IsSignNegative),
            None,
            "{input}"
        );
    }

    // -------------------------------------------------------------------------
    // Query soundness

    /// Strictly increasing range endpoints around every class boundary.
    fn query_endpoints(subject: F) -> [&'static str; 9] {
        return match subject {
            F::F032 => [
                "-f32::MAX",
                "-1.0",
                "-f32::MIN_POSITIVE",
                "-1.0e-40",
                "0.0",
                "1.0e-40",
                "f32::MIN_POSITIVE",
                "1.0",
                "f32::MAX",
            ],
            F::F064 => [
                "-f64::MAX",
                "-1.0",
                "-f64::MIN_POSITIVE",
                "-1.0e-310",
                "0.0",
                "1.0e-310",
                "f64::MIN_POSITIVE",
                "1.0",
                "f64::MAX",
            ],
        };
    }

    /// Range combinations and category masks with exact proof forms.
    fn form_sources(subject: F) -> Vec<String> {
        let endpoints = query_endpoints(subject);
        let mut ranges = Vec::new();
        for (index, lo) in endpoints.iter().enumerate() {
            ranges.extend([
                format!("{lo}.."),
                format!("..{lo}"),
                format!("..={lo}"),
                format!("{lo}.. & !{{{lo}}}"),
            ]);
            for hi in &endpoints[index + 1..] {
                ranges.extend([
                    format!("{lo}..={hi}"),
                    format!("{lo}..{hi}"),
                    format!("{lo}.. & !{{{lo}}} & ..{hi}"),
                ]);
            }
        }
        let mut sources = Vec::new();
        for range in ranges {
            sources.extend([
                format!("!({range})"),
                format!("({range}) | is_nan"),
                format!("({range}) | is_infinite"),
                format!("({range}) & !{{1.0}}"),
                range,
            ]);
        }
        sources.extend(
            [
                "is_finite",
                "!is_finite",
                "is_infinite",
                "!is_sign_negative & !is_nan",
                "is_sign_negative & !is_nan",
                "is_nan",
                "is_nan | is_infinite",
                "is_normal",
                "is_subnormal",
                "!is_subnormal",
                "is_normal | is_nan",
                "is_subnormal & is_sign_negative",
                "is_sign_positive & {0.0}",
                "is_sign_negative & {0.0}",
                "!{0.0}",
                "!(is_normal | {0.0}) & !is_nan",
                "(is_finite & !{0.0}) | (is_sign_negative & !is_nan)",
            ]
            .map(String::from),
        );
        return sources;
    }

    fn query_sources(subject: F) -> Vec<String> {
        let mut sources = form_sources(subject);
        sources.extend(
            [
                "is_sign_negative",
                "abs in ..=1.0",
                "abs in (1.0.. & !{1.0})",
                "mul(0.25)",
                "!mul(0.25)",
            ]
            .map(String::from),
        );
        return sources;
    }

    /// Class boundaries and their neighbors in `subject`, of both signs.
    fn query_samples(subject: F) -> Vec<f64> {
        let mut samples = vec![
            f64::NAN,
            -f64::NAN,
        ];
        let mut push = |value: f64| {
            samples.extend([
                value,
                -value,
            ])
        };
        match subject {
            F::F032 => {
                for it in [
                    0.0,
                    1.0e-40,
                    f32::MIN_POSITIVE,
                    0.25,
                    1.0,
                    f32::MAX,
                    f32::INFINITY,
                ] {
                    for value in [
                        it,
                        it.next_up(),
                        it.next_down(),
                    ] {
                        push(f64::from(value));
                    }
                }
            }
            F::F064 => {
                for it in [
                    0.0,
                    1.0e-310,
                    f64::MIN_POSITIVE,
                    0.25,
                    1.0,
                    f64::MAX,
                    f64::INFINITY,
                ] {
                    for value in [
                        it,
                        it.next_up(),
                        it.next_down(),
                    ] {
                        push(value);
                    }
                }
            }
        }
        return samples;
    }

    /// Interpret the public encoding independently of the domain probes.
    fn form_contains(
        form: &FloatForm,
        subject: F,
        value: f64,
    ) -> bool {
        if value.is_nan() {
            return form.nan;
        }
        if value == 0.0 {
            return if value.is_sign_negative() {
                form.neg_zero
            }
            else {
                form.pos_zero
            };
        }
        let decode = |bits| match subject {
            F::F032 => f64::from(f32::from_bits(u32::try_from(bits).unwrap())),
            F::F064 => f64::from_bits(bits),
        };
        return form.intervals.iter().any(|&(lo, left, hi, right)| {
            let (lo, hi) = (decode(lo), decode(hi));
            return (lo < value || (left && lo == value))
                && (value < hi || (right && value == hi));
        });
    }

    /// Every endpoint of the generated domains, its neighbours and both
    /// signs of every category boundary, including NaNs and zeros.
    fn assert_forms_exact(subject: F) {
        let samples = query_samples(subject);
        for source in form_sources(subject) {
            let input = format!("domain = {source}");
            let config = resolved(&input, subject);
            let domain = config.validation.float_domain().unwrap();
            let form = domain.form();
            assert!(form.is_ok(), "{input}: {form:?}");
            let form = form.unwrap();
            for &value in &samples {
                assert_eq!(
                    form_contains(&form, subject, value),
                    domain.contains(value),
                    "{input}: {value:e} ({:x}), {form:?}",
                    value.to_bits()
                );
            }
        }
    }

    #[test]
    fn f32_forms_match_domain_membership() {
        assert_forms_exact(F::F032);
    }

    #[test]
    fn f64_forms_match_domain_membership() {
        assert_forms_exact(F::F064);
    }

    #[test]
    fn form_omits_empty_gaps_and_orders_open_intervals() {
        let input = "domain = 1.0.. & !{1.0} | ..1.0 | ..f32::NEG_INFINITY";
        let config = resolved(input, F::F032);
        let domain = config.validation.float_domain().unwrap();
        let form = domain.form();
        assert!(form.is_ok(), "{input}: {form:?}");
        let form = form.unwrap();
        let one = u64::from(1.0_f32.to_bits());
        assert_eq!(
            form.intervals,
            [
                (u64::from(f32::NEG_INFINITY.to_bits()), true, one, false),
                (one, false, u64::from(f32::INFINITY.to_bits()), true),
            ],
            "{input}"
        );
    }

    #[test]
    fn a_single_nan_sign_has_no_exact_form() {
        let input = "domain = is_nan & is_sign_negative";
        let config = resolved(input, F::F064);
        let domain = config.validation.float_domain().unwrap();
        let form = domain.form();
        assert!(form.is_err(), "{input}");
        assert!(form.unwrap_err().contains("NaNs by sign"), "{input}");
        assert!(domain.admits_nan(), "{input}");
    }

    #[test]
    fn multiples_do_not_hide_independent_conjuncts() {
        let input = "domain = !mul(0.25) & (..0.0 | 1.0..)";
        let config = resolved(input, F::F032);
        let domain = config.validation.float_domain().unwrap();
        let form = domain.form();
        assert!(form.is_err(), "{input}");
        assert!(form.unwrap_err().contains("`mul`"), "{input}");
        let mut forms = domain.conjunct_forms();
        let opaque = forms.next().unwrap();
        assert!(opaque.is_err(), "{input}");
        let range = forms.next().unwrap();
        assert!(range.is_ok(), "{input}: {range:?}");
        let range = range.unwrap();
        assert!(form_contains(&range, F::F032, 1.0), "{input}");
        assert!(!form_contains(&range, F::F032, 0.5), "{input}");
        assert!(!domain.admits_zero(true), "{input}");
        assert!(!domain.admits_zero(false), "{input}");
    }

    #[test]
    fn adjacent_f32_bounds_leave_no_open_interval() {
        let input = "domain = (1.0..1.0000001 & !{1.0}) | {2.0}";
        let config = resolved(input, F::F032);
        let domain = config.validation.float_domain().unwrap();
        let form = domain.form();
        assert!(form.is_ok(), "{input}: {form:?}");
        let two = u64::from(2.0_f32.to_bits());
        assert_eq!(
            form.unwrap().intervals,
            [(two, true, two, true)],
            "{input}"
        );
    }

    #[test]
    fn category_mask_matches_native_f32_at_every_exponent() {
        let input = "domain = is_nan | (is_sign_negative & !is_normal)
            | (is_sign_positive & is_finite & !{0.0, 1.0})";
        let config = resolved(input, F::F032);
        let domain = config.validation.float_domain().unwrap();
        let form = domain.form();
        assert!(form.is_ok(), "{input}: {form:?}");
        let form = form.unwrap();
        // Every sign and exponent, sampling both ends of the mantissa
        // and the quiet bit (including signalling NaN payloads).
        for prefix in 0..512_u32 {
            for mantissa in [
                0,
                1,
                0x40_0000,
                0x7f_ffff,
            ] {
                let bits = (prefix << 23) | mantissa;
                let value = f32::from_bits(bits);
                let accepted = value.is_nan()
                    || (value.is_sign_negative() && !value.is_normal())
                    || (value.is_sign_positive()
                        && value.is_finite()
                        && value != 0.0
                        && value != 1.0);
                assert_eq!(
                    form_contains(&form, F::F032, f64::from(value)),
                    accepted,
                    "{input}: {bits:08x}, {form:?}"
                );
            }
        }
    }

    #[test]
    fn opaque_math_preserves_known_zero_exclusions() {
        let input = "math = std, domain = (sqrt in 1.0..) & is_sign_positive";
        let config = resolved(input, F::F064);
        let domain = config.validation.float_domain().unwrap();
        let form = domain.form();
        assert!(form.is_err(), "{input}");
        assert!(form.unwrap_err().contains("`sqrt`"), "{input}");
        assert!(!domain.admits_zero(true), "{input}");
        assert!(domain.admits_zero(false), "{input}");
    }

    /// Every sampled value a domain admits gives a decided query's answer.
    fn assert_query_sound(
        subject: F,
        function: FnName,
        answer: impl Fn(f64) -> bool,
    ) {
        for source in query_sources(subject) {
            let input = format!("domain = {source}");
            let config = resolved(&input, subject);
            let domain = config.validation.float_domain().unwrap();
            let Some(decided) = domain.query(function)
            else {
                continue;
            };
            for value in query_samples(subject) {
                if domain.contains(value) {
                    assert_eq!(answer(value), decided, "{input}: {value:e}");
                }
            }
        }
    }

    #[test]
    fn f64_is_nan_answer_is_sound() {
        assert_query_sound(F::F064, FnName::IsNan, f64::is_nan);
    }

    #[test]
    fn f64_is_infinite_answer_is_sound() {
        assert_query_sound(F::F064, FnName::IsInfinite, f64::is_infinite);
    }

    #[test]
    fn f64_is_finite_answer_is_sound() {
        assert_query_sound(F::F064, FnName::IsFinite, f64::is_finite);
    }

    #[test]
    fn f64_is_subnormal_answer_is_sound() {
        assert_query_sound(F::F064, FnName::IsSubnormal, f64::is_subnormal);
    }

    #[test]
    fn f64_is_normal_answer_is_sound() {
        assert_query_sound(F::F064, FnName::IsNormal, f64::is_normal);
    }

    #[test]
    fn f64_is_sign_positive_answer_is_sound() {
        assert_query_sound(
            F::F064,
            FnName::IsSignPositive,
            f64::is_sign_positive,
        );
    }

    #[test]
    fn f64_is_sign_negative_answer_is_sound() {
        assert_query_sound(
            F::F064,
            FnName::IsSignNegative,
            f64::is_sign_negative,
        );
    }

    // Samples are exact `f32` values; widening keeps NaN, infinity, finiteness,
    // and sign, so only normality needs the `f32` method.

    #[test]
    fn f32_is_nan_answer_is_sound() {
        assert_query_sound(F::F032, FnName::IsNan, f64::is_nan);
    }

    #[test]
    fn f32_is_infinite_answer_is_sound() {
        assert_query_sound(F::F032, FnName::IsInfinite, f64::is_infinite);
    }

    #[test]
    fn f32_is_finite_answer_is_sound() {
        assert_query_sound(F::F032, FnName::IsFinite, f64::is_finite);
    }

    #[test]
    fn f32_is_subnormal_answer_is_sound() {
        assert_query_sound(F::F032, FnName::IsSubnormal, |it| {
            (it as f32).is_subnormal()
        });
    }

    #[test]
    fn f32_is_normal_answer_is_sound() {
        assert_query_sound(F::F032, FnName::IsNormal, |it| {
            (it as f32).is_normal()
        });
    }

    #[test]
    fn f32_is_sign_positive_answer_is_sound() {
        assert_query_sound(
            F::F032,
            FnName::IsSignPositive,
            f64::is_sign_positive,
        );
    }

    #[test]
    fn f32_is_sign_negative_answer_is_sound() {
        assert_query_sound(
            F::F032,
            FnName::IsSignNegative,
            f64::is_sign_negative,
        );
    }

    // -------------------------------------------------------------------------
    // Totality flags on NaN-able types

    #[test]
    fn eq_on_nan_able_type_is_rejected() {
        let input = "domain = !{0.5}, with = eq";
        let error = config_error(input);

        assert!(
            error.contains("eq requires a NaN-free float type"),
            "{error}"
        );
        assert!(error.contains("use normalized_float"), "{error}");
    }

    #[test]
    fn ord_on_nan_able_type_is_rejected() {
        let input = "with = ord";
        let error = config_error(input);

        assert!(
            error.contains("ord requires a NaN-free float type"),
            "{error}"
        );
        assert!(error.contains("use normalized_float"), "{error}");
    }

    #[test]
    fn hash_on_nan_able_type_is_rejected() {
        let input = "with = hash";
        let error = config_error(input);

        assert!(error.contains("hash requires a NaN-free"), "{error}");
    }

    #[test]
    fn eq_on_float_admitting_both_zeros_is_rejected() {
        let input = "domain = 0.0..=1.0, with = eq";
        let source = "struct Unit(f64);";
        let error = item_error(input, source);

        assert!(error.contains("admits at most one zero"), "{error}");
    }

    #[test]
    fn normalized_float_rejects_a_domain_admitting_one_zero() {
        use syn::parse::Parser as _;

        let input = "domain = is_sign_positive";
        let config = Cfg::parse_normalized_float.parse_str(input);
        assert!(config.is_ok());
        let item = syn::parse_quote! { struct Positive(f64); };
        let result = ekran(Box::new(config.unwrap()), item);

        let error = result.unwrap_err().to_string();
        assert!(error.contains("admits +0.0 and not -0.0"), "{error}");
    }

    // -------------------------------------------------------------------------
    // Integer-only configuration

    #[test]
    fn non_zero_is_rejected_with_a_domain_hint() {
        let input = "with = non_zero";
        let error = config_error(input);

        assert_eq!(
            error,
            "`with = non_zero` is not supported; exclude zero in the \
            `domain` instead",
        );
    }

    #[test]
    fn bit_access_is_rejected() {
        let input = "with = bit_access";
        let error = config_error(input);

        assert!(error.contains("bit_access requires an integer"), "{error}");
    }

    #[test]
    fn core_bits_is_rejected() {
        let input = "with = core_bits";
        let error = config_error(input);

        assert!(error.contains("core_bits requires an integer"), "{error}");
    }

    #[test]
    fn proven_is_rejected() {
        let input = "with = proven";
        let error = config_error(input);

        assert!(error.contains("proven requires an integer"), "{error}");
    }

    #[test]
    fn max_proof_budget_is_rejected() {
        let input = "with = max_proof_budget";
        let error = config_error(input);

        assert!(
            error.contains("max_proof_budget requires an integer"),
            "{error}"
        );
    }

    #[test]
    fn fmt_binary_is_rejected() {
        let input = "with = fmt_binary";
        let error = config_error(input);

        assert!(error.contains("fmt_binary requires an integer"), "{error}");
    }

    #[test]
    fn fmt_hex_upper_is_rejected() {
        let input = "with = fmt_hex_upper";
        let error = config_error(input);

        assert!(
            error.contains("fmt_hex_upper requires an integer"),
            "{error}"
        );
    }

    #[test]
    fn self_bit_is_rejected() {
        let input = "with = self_bit";
        let error = config_error(input);

        assert!(error.contains("self_bit requires an integer"), "{error}");
    }

    #[test]
    fn bit_capability_is_rejected() {
        let input = "friend = convert(Other) -> Bit";
        let error = config_error(input);

        assert!(
            error.contains("the Bit capability requires an integer type"),
            "{error}"
        );
    }

    #[test]
    fn friend_without_capabilities_is_rejected() {
        let input = "friend = convert(Other) -> []";
        let error = config_error(input);

        assert_eq!(
            error,
            "a friend without capabilities generates nothing; declare `-> \
            Make` or another capability, or remove the friend",
        );
    }

    #[test]
    fn lossy_rel_friend_is_rejected() {
        let input = "friend = _(u64) -> Rel";
        let error = expansion_error(input, F::F064);

        assert_eq!(
            error,
            "u64 -> f64 is lossy; primitive `Rel` friends must convert \
            exactly",
        );
    }

    #[test]
    fn within_rejects_a_rounding_float_narrowing() {
        let input = "friend = _(Reading) via f64 -> Within";
        let error = expansion_error(input, F::F032);

        assert_eq!(
            error,
            "Reading via f64 not within Value: an `f64` to `f32` conversion \
             rounds",
            "{input}",
        );
    }

    #[test]
    fn within_names_the_first_inexact_primitive_integer() {
        let input = "friend = _(u32) -> Within";
        let error = expansion_error(input, F::F032);

        assert_eq!(
            error,
            "u32 not within Value: value not exactly representable: 16777217",
            "{input}",
        );
    }

    #[test]
    fn within_checks_every_pointer_width() {
        let input = "friend = _(usize) -> Within";
        let error = expansion_error(input, F::F064);

        assert_eq!(
            error,
            "usize not within Value: value not exactly representable: \
             9007199254740993 at 64-bit pointer width",
            "{input}",
        );
    }

    #[test]
    fn within_checks_nan_after_an_exact_widening() {
        let input = "domain = !is_nan, friend = _(f32) -> Within";
        let error = expansion_error(input, F::F064);

        assert_eq!(
            error, "f32 not within Value: value outside the target domain: NaN",
            "{input}",
        );
    }

    #[test]
    fn within_requires_positive_zero_for_an_integer_source() {
        let input = "domain = (is_sign_negative & {0.0}) | 1.0..,
                     friend = _(u16) -> Within";
        let error = expansion_error(input, F::F032);

        assert_eq!(
            error, "u16 not within Value: value outside the target domain: 0",
            "{input}",
        );
    }

    #[test]
    fn within_reports_opaque_targets_without_a_table() {
        let input = "domain = mul(0.25), friend = _(i16) -> Within";
        let error = expansion_error(input, F::F032);

        assert_eq!(
            error, "cannot prove i16 within Value: the domain uses `mul`",
            "{input}",
        );
    }

    #[test]
    fn within_cannot_call_a_non_const_callback_on_a_table() {
        let input = "konst = none, valid = positive, friend = _(u8) -> Within";
        let error = expansion_error(input, F::F032);

        assert_eq!(
            error,
            "cannot prove u8 within Value: Value has valid = positive, which \
             is opaque to subdomain proofs",
            "{input}",
        );
    }

    #[test]
    fn within_does_not_force_facet_math_into_const_evaluation() {
        let input = "konst = none, math = std, domain = sqrt in ..=20.0,
                     friend = _(u8) -> Within";
        let error = expansion_error(input, F::F032);

        assert_eq!(
            error, "cannot prove u8 within Value: the domain uses `sqrt`",
            "{input}",
        );
    }

    // -------------------------------------------------------------------------
    // Overlays

    #[test]
    fn circular_entry_point_rejects_a_float_field() {
        let item = quote! { struct Angle(f64); };
        let kind = crate::overlay_kind(OverlayKind::Circular, &item);
        let error = kind.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the circular overlay requires an integer value field",
        );
    }

    #[test]
    fn circular_overlay_is_rejected() {
        let input = "overlay = circular";
        let error = config_error(input);

        assert!(
            error.contains(
                "float types support only the int, point, and checked"
            ),
            "{error}"
        );
    }

    #[test]
    fn delta_overlay_is_rejected() {
        let input = "overlay = delta";
        let error = config_error(input);

        assert!(
            error.contains("only the int, point, and checked"),
            "{error}"
        );
    }

    #[test]
    fn sequential_overlay_is_rejected() {
        let input = "overlay = sequential";
        let error = config_error(input);

        assert!(
            error.contains("only the int, point, and checked"),
            "{error}"
        );
    }

    #[test]
    fn wrapping_overlay_is_rejected() {
        let input = "overlay = wrapping";
        let error = config_error(input);

        assert!(
            error.contains("only the int, point, and checked"),
            "{error}"
        );
    }

    // -------------------------------------------------------------------------
    // Math provider

    #[test]
    fn nightly_selects_core_math_with_float_math() {
        let input = "with = nightly";
        let config = config(input);

        assert_eq!(config.math, MathProvider::Nightly, "{input}");
        assert!(config.flags.has(IntegralFlag::FloatMath), "{input}");
    }

    #[test]
    fn math_beside_nightly_is_rejected_at_math() {
        let input = "with = nightly, math = std";
        let this = syn::parse_str::<FloatCfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.err().unwrap();

        assert_eq!(
            error.to_string(),
            "`with = nightly` reads float math from `::core::fNN::math`; \
            remove `math`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("std").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn unknown_math_provider_is_rejected() {
        let input = "math = libm";
        let error = config_error(input);

        assert!(error.contains("expected `core` or `std`"), "{error}");
    }

    #[test]
    fn duplicate_math_is_rejected() {
        let input = "math = std, math = core";
        let this = syn::parse_str::<FloatCfg>(input);

        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn float_math_without_provider_is_rejected_at_flag() {
        let input = "with = float_math";
        let this = syn::parse_str::<FloatCfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.err().unwrap();

        assert_eq!(
            error.to_string(),
            "float_math needs a math provider; add `math = std` or \
            `with = nightly`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("float_math").unwrap(),
            "{input}",
        );
    }

    // -------------------------------------------------------------------------
    // Integer-side rejections

    fn integral_error(input: &str) -> String {
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.err().unwrap().to_string();
    }

    #[test]
    fn integral_math_key_is_rejected() {
        let input = "math = std";
        let error = integral_error(input);

        assert!(
            error.contains("math selects the float math provider"),
            "{error}"
        );
    }

    #[test]
    fn integral_core_float_is_rejected() {
        let input = "with = core_float";
        let error = integral_error(input);

        assert!(
            error.contains("core_float requires a float type"),
            "{error}"
        );
    }

    #[test]
    fn integral_float_math_is_rejected() {
        let input = "with = float_math";
        let error = integral_error(input);

        assert!(
            error.contains("float_math requires a float type"),
            "{error}"
        );
    }

    #[test]
    fn rejects_float_math_when_operations_report_failure() {
        let input = "math = std, with = float_math, overlay = checked";
        let error = config_error(input);

        assert_eq!(
            error,
            "float_math returns `Self` from results it would have to panic on; the `checked` overlay leaves it out",
        );
    }

    #[test]
    fn rejects_clone_as_a_float_flag() {
        let input = "without = clone";
        let error = config_error(input);
        assert_eq!(error, "unknown flag", "{input}");
    }

    #[test]
    fn rejects_eq_without_partial_eq() {
        let input = "domain = !is_nan, with = eq, without = partial_eq";
        let error = config_error(input);

        assert_eq!(error, "`eq` needs `partial_eq`; remove both");
    }

    #[test]
    fn integral_sum_is_rejected() {
        let input = "with = sum";
        let error = integral_error(input);

        assert!(error.contains("sum requires a float type"), "{error}");
    }

    // -------------------------------------------------------------------------
    // Emission

    #[test]
    fn decided_query_returns_its_answer() {
        let input = "domain = 0.0..=1.0";
        let expansion = expansion_of(input, F::F064);

        assert!(
            expansion.contains(
                "\" Always `false`: no value in the type's domain is NaN.\""
            ),
            "{expansion}"
        );
        assert!(
            expansion.contains(
                "pub const fn is_nan (self) -> :: core :: primitive :: bool { return \
                false ; }"
            ),
            "{expansion}"
        );
    }

    #[test]
    fn type_summary_merges_touching_float_intervals() {
        let input = "domain = 1.0..2.0 | 2.0..4.0";
        let summary = resolved(input, F::F032).validation.summary();
        assert_eq!(summary.as_deref(), Some("`1.0..4.0`"), "{input}");
    }

    #[test]
    fn decided_queries_refer_to_the_type_instead_of_repeating_the_range() {
        let input = "domain = 1.0..2.0 | 2.0..4.0";
        let expansion = expansion_of(input, F::F032);

        assert!(
            expansion.contains(
                "Always `true`: every value in the type's domain is finite."
            ),
            "{input}"
        );
        assert!(
            expansion.contains(
                "Always `false`: no value in the type's domain has a negative sign."
            ),
            "{input}"
        );
    }

    #[test]
    fn undecided_query_reads_the_value() {
        let input = "domain = 0.0..=1.0";
        let expansion = expansion_of(input, F::F064);

        assert!(
            expansion.contains(
                "pub const fn is_sign_negative (self) -> :: core :: primitive :: \
                bool { return Self :: raw (self) . is_sign_negative () ; }"
            ),
            "{expansion}"
        );
    }

    #[test]
    fn integer_value_field_is_rejected() {
        let input = "";
        let source = "struct Count(u32);";
        let error = item_error(input, source);

        assert_eq!(error, "float value field must be f32 or f64");
    }

    #[test]
    fn half_precision_value_field_is_rejected() {
        let input = "";
        let source = "struct Half(f16);";
        let error = item_error(input, source);

        assert_eq!(error, "f16 and f128 are not supported");
    }

    #[test]
    fn ord_requires_a_private_value_field() {
        let input = "domain = 1.0..=10.0, with = ord";
        let source = "pub struct Ordered(pub f64);";
        let error = item_error(input, source);

        assert_eq!(error, "ord on a float type requires a private value field",);
    }

    #[test]
    fn total_float_rejects_primitive_left() {
        use syn::parse::Parser as _;

        let input = "with = primitive_left";
        let result = Cfg::parse_total_float.parse_str(input);

        assert!(result.unwrap_err().to_string().contains("primitive_left"));
    }

    #[test]
    fn total_float_rejects_raw_float_relations() {
        use syn::parse::Parser as _;

        let input = "friend = _(f32) -> Rel";
        let config = Cfg::parse_total_float.parse_str(input);
        assert!(config.is_ok());
        let item = syn::parse_quote! { struct Key(f64); };
        let result = ekran(Box::new(config.unwrap()), item);

        let error = result.unwrap_err().to_string();
        assert!(error.contains("primitive equality"), "{error}");
    }

    #[test]
    fn ord_compares_without_unwrapping() {
        let input = "domain = 1.0..";
        let expansion = expansion_of(input, F::F064);

        assert!(
            expansion.contains("impl :: core :: cmp :: Ord"),
            "{expansion}"
        );
        assert!(!expansion.contains("unwrap"), "{expansion}");
    }

    #[test]
    fn exact_integer_conversion_uses_the_round_trip_only() {
        let input = "";
        let expansion = expansion_of(input, F::F064);
        let start = expansion.find("fn try_into_i32").unwrap();
        let body = &expansion[start..start + 400];

        assert!(
            body.contains("__t as :: core :: primitive :: f64 == __r"),
            "{body}"
        );
        assert!(!body.contains("__r <"), "{body}");
    }

    #[test]
    fn f32_usize_conversion_bounds_narrow_pointer_widths() {
        let input = "";
        let expansion = expansion_of(input, F::F032);

        assert_eq!(expansion.matches("fn try_into_usize").count(), 3);
        assert!(expansion.contains("r < 4294967296.0"), "{expansion}");
    }

    #[test]
    fn pointer_sized_conversion_varies_by_width() {
        let input = "";
        let expansion = expansion_of(input, F::F064);

        assert_eq!(expansion.matches("fn try_into_usize").count(), 2);
        assert!(
            expansion.contains(
                "# [cfg (any (target_pointer_width = \"16\" , target_pointer_width = \"32\"))]"
            ),
            "{expansion}"
        );
    }

    #[test]
    fn default_rejects_a_domain_without_positive_zero() {
        let input = "domain = 1.0..";
        let source = "#[derive(Default)] struct Scale(f64);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`Default` builds 0.0, which the domain does not admit; admit \
            0.0 or remove `Default`",
        );
    }
}
