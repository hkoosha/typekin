/// `refine`, the accepted domain (ADR 0006): its subset check, where it is
/// rejected, and which domain proofs, doc lines, and `prove` read.
#[cfg(test)]
mod subset {
    use crate::domain::float::MathProvider;
    use crate::integral::cfg::Cfg;
    use crate::zmachinery::zz_values::N;

    pub(super) fn resolution(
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

    pub(super) fn resolve_error(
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
        let input = "domain = ..=100, refine = {7} & !{7}";
        let error = resolve_error(input, N::U008);

        assert_eq!(error.to_string(), "domain admits no u8 value");
        assert_eq!(
            error.span().start().column,
            input.find("{7} & !{7}").unwrap(),
            "{input}"
        );
    }
}

/// `refine = [domain = SET, valid = CALLBACKS]`: its grammar, the values its
/// set admits outside `domain`, and the limit on them.
#[cfg(test)]
mod callbacks {
    use super::subset::{
        resolution,
        resolve_error,
    };
    use crate::integral::cfg::Cfg;
    use crate::zmachinery::zz_values::{
        N,
        Width,
    };

    fn resolved(
        input: &str,
        subject: N,
    ) -> Cfg {
        let resolved = resolution(input, subject);
        assert!(resolved.is_ok(), "{input}: {:?}", resolved.err());
        return resolved.unwrap();
    }

    fn parse_error(input: &str) -> syn::Error {
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.err().unwrap();
    }

    #[test]
    fn rejects_a_list_without_valid() {
        let input = "domain = ..=100, refine = [domain = ..=50]";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`refine = [..]` adds `valid` callbacks; narrow the set alone \
            with `refine = SET`"
        );
        assert_eq!(
            error.span().start().column,
            input.find('[').unwrap(),
            "{input}"
        );
    }

    #[test]
    fn rejects_an_empty_list() {
        let input = "domain = ..=100, refine = []";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`refine = [..]` adds `valid` callbacks; narrow the set alone \
            with `refine = SET`"
        );
    }

    #[test]
    fn rejects_another_key_in_the_list() {
        let input =
            "domain = ..=100, refine = [valid = is_even, with = proven]";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`refine = [..]` takes `domain` and `valid`, not `with`"
        );
        assert_eq!(
            error.span().start().column,
            input.find("with").unwrap(),
            "{input}"
        );
    }

    #[test]
    fn rejects_a_duplicated_key_in_the_list() {
        let input = "domain = ..=100, refine = [valid = a, valid = b]";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "duplicated arg");
    }

    #[test]
    fn rejects_a_callback_with_a_reason() {
        let input = "domain = ..=100, refine = [valid = check -> Reason]";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "only `text` callbacks name a reason (`check -> Reason`); \
            integral `valid` callbacks return `bool`"
        );
    }

    #[test]
    fn rejects_callbacks_without_domain() {
        let input = "refine = [valid = is_even]";
        let error = resolve_error(input, N::U008);

        assert_eq!(
            error.to_string(),
            "`refine` narrows a `domain`; declare the `domain` it narrows \
            beside it"
        );
        assert_eq!(
            error.span().start().column,
            input.find('[').unwrap(),
            "{input}"
        );
    }

    #[test]
    fn callbacks_follow_valid_in_either_order() {
        let input = "refine = [valid = crate::is_small], valid = crate::is_even, \
            domain = ..=100";
        let config = resolved(input, N::U008);

        assert_eq!(
            config.verdict().as_deref(),
            Some("not in ..=100 or rejected by is_even, is_small")
        );
    }

    #[test]
    fn api_view_keeps_valid_alone() {
        let input = "valid = crate::is_even, domain = ..=100, \
            refine = [domain = ..=50, valid = crate::is_small]";
        let config = resolved(input, N::U008);
        let api = config.validation.api_view();

        assert_eq!(config.validation.callbacks.len(), 2, "{input}");
        assert_eq!(api.callbacks.len(), 1, "{input}");
        assert_eq!(api.domain_text(), "..=100");
        assert_eq!(config.validation.domain_text(), "..=50");
    }

    #[test]
    fn callbacks_alone_keep_the_domain() {
        let input = "domain = 1..=100, refine = [valid = crate::is_even]";
        let config = resolved(input, N::U008);

        assert_eq!(config.validation.domain_text(), "1..=100");
        assert!(config.validation.domain_excludes_zero(), "{input}");
        assert!(config.validation.escapes().is_none(), "{input}");
    }

    #[test]
    fn keeps_nothing_for_a_set_inside_domain() {
        let input = "domain = ..=100, refine = [domain = ..=50, valid = f]";
        let config = resolved(input, N::U008);

        assert!(config.validation.escapes().is_none(), "{input}");
    }

    #[test]
    fn keeps_the_values_outside_domain() {
        let input = "domain = 2..=100, refine = [domain = ..=50, valid = f]";
        let config = resolved(input, N::U008);
        let escapes = config.validation.escapes();
        assert!(escapes.is_some(), "{input}");
        let form = &escapes.unwrap()[Width::W64.index()];

        assert_eq!(form.count(), 2, "{input}: {form:?}");
        assert_eq!(form.pieces[0].lo.to_string(), "0", "{input}: {form:?}");
    }

    #[test]
    fn accepts_values_outside_domain_at_the_limit() {
        let input = "domain = ..=100, refine = [domain = ..=65_636, valid = f]";
        let config = resolved(input, N::U032);
        let escapes = config.validation.escapes();
        assert!(escapes.is_some(), "{input}");

        assert_eq!(escapes.unwrap()[Width::W64.index()].count(), 65_536);
    }

    #[test]
    fn rejects_values_outside_domain_above_the_limit() {
        let input = "domain = ..=100, refine = [domain = ..=65_637, valid = f]";
        let error = resolve_error(input, N::U032);

        assert_eq!(
            error.to_string(),
            "`refine` admits 65537 values outside `domain`, above the limit \
            of 65536 that its `valid` callbacks are checked on; narrow the \
            `refine` set"
        );
        assert_eq!(
            error.span().start().column,
            input.find("..=65_637").unwrap(),
            "{input}"
        );
    }

    #[test]
    fn reports_a_width_specific_limit() {
        let input = "domain = ..=100, refine = [domain = ..=70_000, valid = f]";
        let error = resolve_error(input, N::USIZ);

        assert_eq!(
            error.to_string(),
            "`refine` admits 69900 values outside `domain`, above the limit \
            of 65536 that its `valid` callbacks are checked on; narrow the \
            `refine` set at 32-bit pointer width"
        );
    }

    #[test]
    fn rejects_values_outside_domain_without_a_form() {
        let input = "domain = ..=200, refine = [domain = count_ones in ..=3, valid = f]";
        let error = resolve_error(input, N::U008);

        assert_eq!(
            error.to_string(),
            "cannot prove `refine` within `domain`: the domain uses \
            `count_ones`"
        );
    }

    #[test]
    fn rejects_a_list_on_a_float() {
        use syn::parse::Parser;

        let input = "domain = 0.0..=1.0, refine = [valid = is_small]";
        let this = Cfg::parse_float.parse_str(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.err().unwrap().to_string(),
            "`refine` requires an integer type; narrow the float `domain` \
            itself"
        );
    }
}

/// Every site that takes no `refine` rejects it at the key or the
/// expression.
#[cfg(test)]
mod sites {
    use syn::parse::Parser;

    use crate::integral::cfg::Cfg;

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
        let this = Cfg::parse_float.parse_str(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.err().unwrap().to_string(),
            "`refine` requires an integer type; narrow the float `domain` \
            itself"
        );
    }

    #[test]
    fn rejects_refine_on_text() {
        let input = r#"domain = {"a", "b"}, refine = {"a"}"#;
        let this = syn::parse_str::<crate::text::cfg::Cfg>(input);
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

    use crate::domain::float::MathProvider;
    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran_with;
    use crate::integral::storage::StoragePlan;
    use crate::zmachinery::zz_values::N;

    fn expansion_of(input: &str) -> syn::Result<String> {
        let mut config = syn::parse_str::<Cfg>(input)?;
        // Storage follows the resolved domain, as `ekran` settles it.
        config
            .validation
            .resolve(N::U008.into(), MathProvider::Core)?;
        let storage = StoragePlan::new(
            N::U008,
            config.requires_non_zero_storage(),
            false,
        );
        return ekran_with(
            format_ident!("Pct"),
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

    const PROVEN: &str = "Pct :: _proven (__value)";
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
        let input = "domain = ..=100, refine = ..=63, prove = bitor";
        let expansion = expansion_of(input);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Pct | Pct` is not closed: 1 | 100 = 101 is outside `..=100`"
        );
    }

    #[test]
    fn prove_accepts_an_operation_closed_over_the_api_domain() {
        let input = "domain = ..=100, refine = ..=63, prove = bitand";
        let expansion = expansion_of(input);

        assert!(expansion.is_ok(), "{input}: {:?}", expansion.err());
    }

    #[test]
    fn prove_checks_what_the_accepted_domain_still_validates() {
        let input = "domain = ..=100, refine = 1..=100, prove = div";
        let expansion = expansion_of(input);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Pct / Pct` is not closed: 1 / 2 = 0 is outside `1..=100`"
        );
    }

    #[test]
    fn prove_rejects_refine_callbacks() {
        let input = "domain = ..=100, refine = [valid = crate::is_even], \
            without = domain_consts, prove = bitand";
        let expansion = expansion_of(input);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs an interval domain; `refine`'s `valid` callbacks \
            are opaque to closure proofs"
        );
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

    const PROOF: &str = "__TYPEKIN_REFINE_PROOF";

    #[test]
    fn refine_callbacks_block_a_proof_closed_over_both_domains() {
        let input = "domain = ..=100, refine = [valid = crate::is_even], \
            without = domain_consts";
        let expansion = expanded(input);
        let body = impl_body(&expansion, "BitAndRhs for Pct");

        assert!(!body.contains(PROVEN), "{input}: {body}");
        assert!(!body.contains(DOC), "{input}: {body}");
    }

    #[test]
    fn refine_callbacks_leave_the_published_form() {
        let input = "domain = ..=100, refine = [valid = crate::is_even], \
            without = domain_consts";
        let expansion = expanded(input);

        assert!(
            expansion.contains("(0u128 , false , 0u128 , false , 100u128)"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn domain_consts_need_their_removal_beside_refine_callbacks() {
        let input = "domain = ..=100, refine = [valid = is_even]";
        let expansion = expansion_of(input);
        assert!(expansion.is_err(), "{input}");
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`MIN` and `MAX` need the smallest and the largest valid value at \
            expansion time, but `valid = is_even` is opaque; add \
            `without = domain_consts`"
        );
        assert_eq!(
            error.span().start().column,
            input.find("is_even").unwrap(),
            "{input}"
        );
    }

    #[test]
    fn proof_runs_for_values_outside_domain() {
        let input = "domain = 2..=100, refine = [domain = ..=50, valid = f], \
            without = domain_consts";
        let expansion = expanded(input);

        assert!(expansion.contains(PROOF), "{input}: {expansion}");
        assert!(
            expansion.contains(
                "\"Pct: refine not within domain: value not in 2..=100 \
                accepted by f: \""
            ),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn no_proof_for_a_set_inside_domain() {
        let input = "domain = ..=100, refine = [domain = ..=50, valid = f], \
            without = domain_consts";
        let expansion = expanded(input);

        assert!(!expansion.contains(PROOF), "{input}: {expansion}");
    }
}
