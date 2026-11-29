/// `refine`, the accepted domain (ADR 0041): its subset check, where it is
/// rejected, and which domain proofs, doc lines, and `prove` read.
#[cfg(test)]
mod subset {
    use crate::integral_cfg::Cfg;
    use crate::zz_domain_float::MathProvider;
    use crate::zz_values::N;

    fn resolution(
        input: &str,
        subject: N,
    ) -> syn::Result<Cfg> {
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let mut config = config.unwrap();
        config
            .validation
            .resolve(subject.into(), MathProvider::Core)?;
        return Ok(config);
    }

    fn resolve_error(
        input: &str,
        subject: N,
    ) -> syn::Error {
        let resolved = resolution(input, subject);
        assert!(resolved.is_err(), "{input}");
        return resolved.err().unwrap();
    }

    #[test]
    fn rejects_refine_outside_domain_with_a_counterexample() {
        let input = "domain = ..=100, refine = 50..=150";
        let error = resolve_error(input, N::U008);

        assert_eq!(
            error.to_string(),
            "`refine` is not within `domain`: 101 is outside `..=100`"
        );
        assert_eq!(
            error.span().start().column,
            input.find("50..").unwrap(),
            "{input}"
        );
    }

    #[test]
    fn reports_a_width_specific_counterexample() {
        let input = "domain = ..=70_000, refine = ..=80_000";
        let error = resolve_error(input, N::USIZ);

        assert_eq!(
            error.to_string(),
            "`refine` is not within `domain`: 70001 is outside `..=70_000` \
            at 32-bit pointer width"
        );
    }

    #[test]
    fn reports_a_counterexample_in_a_hole() {
        let input = "domain = ..=100 & !{50}, refine = 40..=60";
        let error = resolve_error(input, N::U008);

        assert_eq!(
            error.to_string(),
            "`refine` is not within `domain`: 50 is outside `..=100 & !{50}`"
        );
    }

    #[test]
    fn rejects_a_refine_without_a_form() {
        let input = "domain = ..=200, refine = count_ones in ..=3";
        let error = resolve_error(input, N::U008);

        assert_eq!(
            error.to_string(),
            "cannot prove `refine` within `domain`: the domain uses \
            `count_ones`"
        );
    }

    #[test]
    fn accepts_equal_domains() {
        let input = "domain = ..=100, refine = ..=100";
        let resolved = resolution(input, N::U008);

        assert!(resolved.is_ok(), "{input}: {:?}", resolved.err());
    }

    #[test]
    fn accepts_the_same_set_written_differently() {
        let input = "domain = ..=100, refine = ..50 | 50..=100";
        let resolved = resolution(input, N::U008);

        assert!(resolved.is_ok(), "{input}: {:?}", resolved.err());
    }

    #[test]
    fn accepts_a_periodic_refine() {
        let input = "domain = ..=100, refine = mul(3) & ..=99";
        let resolved = resolution(input, N::U016);

        assert!(resolved.is_ok(), "{input}: {:?}", resolved.err());
    }

    #[test]
    fn verdict_names_refine_and_callbacks() {
        let input = "valid = crate::is_even, domain = ..=100, refine = ..=50";
        let resolved = resolution(input, N::U008);
        assert!(resolved.is_ok(), "{input}: {:?}", resolved.err());
        let config = resolved.unwrap();

        assert_eq!(
            config.verdict().as_deref(),
            Some("not in ..=50 or rejected by is_even")
        );
        assert_eq!(config.validation.api_domain_text(), "..=100");
    }

    #[test]
    fn non_zero_folds_into_both_domains() {
        let input = "with = non_zero, domain = ..=100, refine = ..=50";
        let resolved = resolution(input, N::U008);
        assert!(resolved.is_ok(), "{input}: {:?}", resolved.err());
        let config = resolved.unwrap();

        assert_eq!(config.validation.domain_text(), "(..=50) & !{0}");
        assert_eq!(config.validation.api_domain_text(), "(..=100) & !{0}");
    }

    #[test]
    fn rejects_refine_without_domain() {
        let input = "refine = ..=50";
        let error = resolve_error(input, N::U008);

        assert_eq!(
            error.to_string(),
            "`refine` narrows a `domain`; declare the `domain` it narrows \
            beside it"
        );
    }

    #[test]
    fn rejects_a_refine_that_admits_nothing() {
        let input = "domain = ..=100, refine = 300..";
        let error = resolve_error(input, N::U008);

        assert_eq!(error.to_string(), "domain admits no u8 value");
        assert_eq!(
            error.span().start().column,
            input.find("300..").unwrap(),
            "{input}"
        );
    }
}

/// Every site that takes no `refine` rejects it at the key or the
/// expression.
#[cfg(test)]
mod sites {
    use syn::parse::{
        Parse,
        ParseStream,
    };

    use crate::integral_cfg::Cfg;

    struct FloatCfg(Cfg);

    impl Parse for FloatCfg {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            return Cfg::parse_float(input).map(Self);
        }
    }

    #[test]
    fn rejects_a_duplicated_refine() {
        let input = "domain = ..=100, refine = ..=50, refine = ..=60";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(this.err().unwrap().to_string(), "duplicated arg");
    }

    #[test]
    fn rejects_refine_on_a_float() {
        let input = "domain = 0.0..=1.0, refine = 0.0..=0.5";
        let this = syn::parse_str::<FloatCfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.err().unwrap().to_string(),
            "`refine` requires an integer type; narrow the float `domain` \
            itself"
        );
    }

    #[test]
    fn rejects_refine_in_a_facet() {
        let input = "facet = int { refine = ..=50 }";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.err().unwrap().to_string(),
            "`refine` is wrapper-wide and cannot be configured inside a facet"
        );
    }

    #[test]
    fn rejects_refine_on_text() {
        let input = r#"domain = {"a", "b"}, refine = {"a"}"#;
        let this = syn::parse_str::<crate::text::Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.err().unwrap().to_string(),
            "`text` does not support `refine`; its `domain` is a set of \
            literals"
        );
    }

    #[test]
    fn rejects_refine_on_packed() {
        let input = "repr = u16, refine = ..=50";
        let this = syn::parse_str::<crate::packed::Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.err().unwrap().to_string(),
            "`packed` does not support `refine`"
        );
    }
}

/// Proofs that remove checks read the accepted domain; doc lines and
/// `prove` read the API domain.
#[cfg(test)]
mod proofs {
    use quote::format_ident;

    use crate::integral::{
        StoragePlan,
        ekran_with,
    };
    use crate::integral_cfg::Cfg;
    use crate::zz_lib::Named as _;
    use crate::zz_values::N;

    fn expansion_of(input: &str) -> syn::Result<String> {
        let config = syn::parse_str::<Cfg>(input)?;
        let storage = StoragePlan::new(
            N::U008,
            config.requires_non_zero_storage(),
            false,
        );
        return ekran_with(
            format_ident!("Pct"),
            format_ident!("{}", N::U008.name()),
            Box::new(config),
            storage,
            &syn::Visibility::Inherited,
        )
        .map(|it| it.scoped.to_string());
    }

    fn expanded(input: &str) -> String {
        let expansion = expansion_of(input);
        assert!(expansion.is_ok(), "{input}: {:?}", expansion.err());
        return expansion.unwrap();
    }

    /// The impl whose header contains `header`, up to the next impl.
    fn impl_body<'a>(
        expansion: &'a str,
        header: &str,
    ) -> &'a str {
        let start = expansion
            .find(header)
            .unwrap_or_else(|| panic!("no {header}: {expansion}"));
        let rest = &expansion[start + header.len()..];
        let end = rest.find(" impl ").unwrap_or(rest.len());
        return &rest[..end];
    }

    const PROVEN: &str = "Pct :: _proven (value)";
    const DOC: &str = "Cannot fail validation";

    #[test]
    fn bit_or_closed_over_refine_skips_validation() {
        let input = "domain = ..=100, refine = ..=63";
        let expansion = expanded(input);
        let body = impl_body(&expansion, "BitOrRhs for Pct");

        assert!(body.contains(PROVEN), "{input}: {body}");
    }

    #[test]
    fn bit_or_proven_over_refine_alone_is_undocumented() {
        let input = "domain = ..=100, refine = ..=63";
        let expansion = expanded(input);
        let body = impl_body(&expansion, "BitOrRhs for Pct");

        assert!(!body.contains(DOC), "{input}: {body}");
    }

    #[test]
    fn bit_and_proven_over_both_names_the_api_domain() {
        let input = "domain = ..=100, refine = ..=63";
        let expansion = expanded(input);
        let body = impl_body(&expansion, "BitAndRhs for Pct");

        assert!(body.contains(PROVEN), "{input}: {body}");
        assert!(
            body.contains(
                "\" Cannot fail validation: every result lies in the domain \
                `..=100` at every pointer width (proven by typekin at \
                expansion).\""
            ),
            "{input}: {body}"
        );
    }

    #[test]
    fn bit_and_outside_refine_validates_undocumented() {
        let input = "domain = ..=100, refine = 1..=100";
        let expansion = expanded(input);
        let body = impl_body(&expansion, "BitAndRhs for Pct");

        assert!(!body.contains(PROVEN), "{input}: {body}");
        assert!(!body.contains(DOC), "{input}: {body}");
    }

    #[test]
    fn prove_checks_the_api_domain() {
        let input = "domain = ..=100, refine = ..=63, prove = math_or";
        let expansion = expansion_of(input);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Pct | Pct` is not closed: 1 | 100 = 101 is outside `..=100`"
        );
    }

    #[test]
    fn prove_accepts_an_operation_closed_over_the_api_domain() {
        let input = "domain = ..=100, refine = ..=63, prove = math_and";
        let expansion = expansion_of(input);

        assert!(expansion.is_ok(), "{input}: {:?}", expansion.err());
    }

    #[test]
    fn published_form_is_the_api_domain() {
        let input = "domain = ..=100, refine = ..=63";
        let expansion = expanded(input);

        assert!(
            expansion.contains("(0u128 , false , 0u128 , false , 100u128)"),
            "{input}: {expansion}"
        );
        assert!(
            !expansion.contains("(0u128 , false , 0u128 , false , 63u128)"),
            "{input}: {expansion}"
        );
    }
}
