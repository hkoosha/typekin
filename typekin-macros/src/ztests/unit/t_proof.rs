#[cfg(test)]
mod tests {
    use quote::format_ident;

    use crate::integral::cfg::Cfg;
    use crate::integral::maker::{
        StoragePlan,
        ekran_with,
    };
    use crate::zmachinery::zz_lib::Named as _;
    use crate::zmachinery::zz_values::N;

    fn expansion_of(
        input: &str,
        el: N,
    ) -> syn::Result<String> {
        let config = syn::parse_str::<Cfg>(input)?;
        let storage =
            StoragePlan::new(el, config.requires_non_zero_storage(), false);
        return ekran_with(
            format_ident!("Percent"),
            format_ident!("{}", el.name()),
            Box::new(config),
            storage,
            &syn::Visibility::Inherited,
        )
        .map(|it| it.scoped.to_string());
    }

    fn proven_expansion_of(
        input: &str,
        el: N,
    ) -> String {
        let expansion = expansion_of(input, el);
        assert!(expansion.is_ok(), "{input}");
        return expansion.unwrap();
    }

    /// The body of the helper `fn {name}` up to the next item.
    fn helper_body<'a>(
        expansion: &'a str,
        name: &str,
    ) -> &'a str {
        let start = expansion
            .find(&format!("fn {name} ("))
            .unwrap_or_else(|| panic!("no fn {name}: {expansion}"));
        let rest = &expansion[start..];
        let end = rest.find("# [inline (always)]").unwrap_or(rest.len());
        return &rest[..end];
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

    const PROOF_DOC: &str = "\" Cannot fail validation: every result lies in \
        the domain `..=127` at every pointer width (proven by typekin at \
        expansion).\"";

    #[test]
    fn proven_shr_is_documented() {
        let input = "domain = ..=127";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(&expansion, ":: core :: ops :: Shr < usize >");

        assert!(body.contains(PROOF_DOC), "{input}: {body}");
    }

    #[test]
    fn proven_shr_assign_is_documented() {
        let input = "domain = ..=127";
        let expansion = proven_expansion_of(input, N::U008);
        let body =
            impl_body(&expansion, ":: core :: ops :: ShrAssign < usize >");

        assert!(body.contains(PROOF_DOC), "{input}: {body}");
    }

    #[test]
    fn same_type_only_proof_skips_validation_for_the_same_type() {
        let input = "with = proven, domain = 1..=1023 | 49_152..=65_535";
        let expansion = proven_expansion_of(input, N::U016);
        let same = impl_body(&expansion, "BitOrRhs for Percent");
        let friend = impl_body(&expansion, "BitOrRhs for T");

        assert!(
            same.contains("Percent :: _proven (value)"),
            "{input}: {same}"
        );
        assert!(
            friend.contains("Percent :: _or_panic (value)"),
            "{input}: {friend}"
        );
    }

    #[test]
    fn proven_operator_is_documented() {
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);

        assert!(
            expansion.contains(
                "\" Cannot fail validation: every result lies in the domain \
                `..=100` at every pointer width (proven by typekin at \
                expansion).\""
            ),
            "{input}: {expansion}"
        );
    }

    /// The checked form's constructor of a proven result.
    const MAKE_PROVEN: &str = "Percent :: _make_proven (value)";

    #[test]
    fn proven_checked_method_skips_validation() {
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    #[test]
    fn proven_constructor_rechecks_in_debug_builds() {
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);
        let body = helper_body(&expansion, "_proven");

        assert!(
            body.contains(":: core :: debug_assert !"),
            "{input}: {body}"
        );
    }

    #[test]
    fn wider_integers_prove_by_default() {
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U016);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    #[test]
    fn lens_domain_proves_a_wide_type() {
        let input = "domain = abs in ..=1000";
        let expansion = proven_expansion_of(input, N::I032);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    /// A domain of eight intervals, the default budget.
    const EIGHT_INTERVALS: &str = "1..=2 | 4..=5 | 7..=8 | 10..=11 | 13..=14 \
        | 16..=17 | 19..=20 | 22..=23";

    /// A domain of nine intervals, one past the default budget.
    const NINE_INTERVALS: &str = "1..=2 | 4..=5 | 7..=8 | 10..=11 | 13..=14 \
        | 16..=17 | 19..=20 | 22..=23 | 25..=26";

    /// The `{Op}Rhs` method of the operator impl `header` names, without
    /// its checked form.
    fn regular_form<'a>(
        expansion: &'a str,
        header: &str,
    ) -> &'a str {
        let body = impl_body(expansion, header);
        let end = body.find("type Value").unwrap_or(body.len());
        return &body[..end];
    }

    /// The `strict` same-type addition of `domain` under `unsafe_code =
    /// deny`: `wrapping_add` where a proof shows it cannot overflow,
    /// `checked_add` otherwise.
    fn strict_add(
        flags: &str,
        domain: &str,
    ) -> String {
        let input = format!(
            "enforcement = strict, unsafe_code = deny, {flags} domain = \
            {domain}"
        );
        let expansion = proven_expansion_of(&input, N::U016);
        return regular_form(&expansion, "AddRhs for Percent").to_string();
    }

    #[test]
    fn default_budget_covers_eight_intervals() {
        let body = strict_add("", EIGHT_INTERVALS);

        assert!(body.contains("wrapping_add"), "{body}");
        assert!(!body.contains("checked_add"), "{body}");
    }

    #[test]
    fn default_budget_skips_nine_intervals() {
        let body = strict_add("", NINE_INTERVALS);

        assert!(body.contains("checked_add"), "{body}");
    }

    #[test]
    fn max_proof_budget_raises_the_budget() {
        let body = strict_add("with = max_proof_budget,", NINE_INTERVALS);

        assert!(body.contains("wrapping_add"), "{body}");
        assert!(!body.contains("checked_add"), "{body}");
    }

    #[test]
    fn explicit_proven_keeps_the_default_budget() {
        let body = strict_add("with = proven,", NINE_INTERVALS);

        assert!(body.contains("checked_add"), "{body}");
    }

    #[test]
    fn opting_out_keeps_the_check() {
        let body = strict_add("without = proven,", EIGHT_INTERVALS);

        assert!(body.contains("checked_add"), "{body}");
    }

    #[test]
    fn strict_neg_without_min_wraps() {
        let input = "enforcement = strict, domain = -100..=100";
        let expansion = proven_expansion_of(input, N::I032);
        let body = impl_body(&expansion, ":: core :: ops :: Neg for Percent");

        assert!(body.contains("wrapping_neg"), "{input}: {body}");
        assert!(!body.contains("checked_neg"), "{input}: {body}");
    }

    #[test]
    fn strict_division_by_a_nonzero_domain_tests_nothing() {
        let input = "enforcement = strict, unsafe_code = deny, domain = \
            1..=1000";
        let expansion = proven_expansion_of(input, N::U032);
        let body = regular_form(&expansion, "DivRhs for Percent");

        assert!(body.contains("wrapping_div"), "{input}: {body}");
        assert!(!body.contains("rhs == 0"), "{input}: {body}");
    }

    #[test]
    fn proven_addition_is_unchecked_when_unsafe_is_allowed() {
        let input = "enforcement = strict, domain = ..=1000";
        let expansion = proven_expansion_of(input, N::U016);
        let body = regular_form(&expansion, "AddRhs for Percent");

        assert!(
            body.contains("unsafe { lhs . unchecked_add (rhs) }"),
            "{body}"
        );
        assert!(body.contains(":: core :: debug_assert !"), "{body}");
    }

    #[test]
    fn proven_division_assumes_its_divisor_when_unsafe_is_allowed() {
        let input = "enforcement = strict, domain = 1..=1000";
        let expansion = proven_expansion_of(input, N::U032);
        let body = regular_form(&expansion, "DivRhs for Percent");

        assert!(
            body.contains(":: core :: hint :: assert_unchecked"),
            "{body}"
        );
        assert!(body.contains("lhs / rhs"), "{body}");
    }

    #[test]
    fn sequential_division_by_a_domain_with_zero_tests_only_zero() {
        let input = "profile = sequential, with = math_div, domain = 0..=1000";
        let expansion = proven_expansion_of(input, N::I032);
        let body = regular_form(&expansion, "DivRhs for Percent");

        assert!(body.contains("rhs == 0"), "{input}: {body}");
        assert!(body.contains("wrapping_div"), "{input}: {body}");
        assert!(!body.contains("checked_div"), "{input}: {body}");
    }

    #[test]
    fn signed_division_with_min_keeps_its_check() {
        let input = "enforcement = strict, domain = ..=0";
        let expansion = proven_expansion_of(input, N::I032);
        let body = regular_form(&expansion, "DivRhs for Percent");

        assert!(body.contains("checked_div"), "{input}: {body}");
    }

    #[test]
    fn strict_ilog2_of_a_positive_domain_calls_the_function() {
        let input = "enforcement = strict, with = core_int, domain = 1..";
        let expansion = proven_expansion_of(input, N::U032);
        let body = helper_body(&expansion, "ilog2");

        assert!(!body.contains("checked_ilog2"), "{input}: {body}");
    }

    #[test]
    fn strict_ilog2_of_a_domain_with_zero_tests_first() {
        let input = "enforcement = strict, with = core_int, domain = ..=1000";
        let expansion = proven_expansion_of(input, N::U032);
        let body = helper_body(&expansion, "ilog2");

        assert!(body.contains("checked_ilog2"), "{input}: {body}");
    }

    #[test]
    fn eight_bit_integers_opt_out_of_proofs() {
        let input = "without = proven, domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(!body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    #[test]
    fn structural_neg_proof_ignores_the_proven_flag() {
        let input = "domain = -100..=100";
        let expansion = proven_expansion_of(input, N::I016);
        let body = impl_body(&expansion, ":: core :: ops :: Neg for Percent");

        assert!(body.contains("Self :: _proven (value)"), "{input}: {body}");
    }

    #[test]
    fn prove_raises_the_budget() {
        let symmetric = "-11..=-10 | -8..=-7 | -5..=-4 | -2..=-2 | 0..=0 \
            | 2..=2 | 4..=5 | 7..=8 | 10..=11";
        let input = format!(
            "enforcement = strict, unsafe_code = deny, domain = {symmetric}, \
            prove = math_neg"
        );
        let expansion = proven_expansion_of(&input, N::I016);
        let body = regular_form(&expansion, "AddRhs for Percent");

        assert!(body.contains("wrapping_add"), "{input}: {body}");
        assert!(!body.contains("checked_add"), "{input}: {body}");
    }

    #[test]
    fn prove_rejects_disabled_proofs() {
        let input = "without = proven, domain = ..=100, prove = math_rem";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs closure proofs; remove `without = proven`"
        );
    }

    #[test]
    fn rejects_max_proof_budget_without_proofs() {
        let input =
            "without = proven, with = max_proof_budget, domain = ..=100";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`max_proof_budget` needs closure proofs; remove `without = proven`"
        );
        assert_eq!(
            error.span().start().column,
            input.find("max_proof_budget").unwrap(),
            "{input}"
        );
    }

    #[test]
    fn rejects_max_proof_budget_when_operations_report_failure() {
        let input =
            "panic_at = nothing, with = max_proof_budget, domain = ..=100";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "panic_at = nothing validates every result and takes no closure proofs"
        );
    }

    #[test]
    fn rejects_proofs_when_operations_report_failure() {
        let input = "panic_at = nothing, with = proven, domain = ..=100";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "panic_at = nothing validates every result and takes no closure proofs"
        );
    }

    #[test]
    fn rejects_prove_when_operations_report_failure() {
        let input = "panic_at = nothing, domain = ..=100, prove = math_rem";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "panic_at = nothing validates every result and takes no `prove`"
        );
    }

    #[test]
    fn prove_reports_a_counterexample() {
        let input = "domain = ..=100, prove = math_add";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Percent + Percent` is not closed: 1 + 100 = 101 is outside \
            `..=100`"
        );
    }

    #[test]
    fn prove_reports_a_width_specific_counterexample() {
        let input = "domain = ..=70_000, prove = saturating_add";
        let expansion = expansion_of(input, N::USIZ);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Percent::saturating_add` is not closed: saturating_add(1, 70000) \
            = 70001 is outside `..=70_000` at 32-bit pointer width"
        );
    }

    #[test]
    fn prove_reports_unbounded_results() {
        let input = "domain = 0..=10 | 20..=30, prove = math_and";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "cannot prove `Percent & Percent`: results may reach 0..=30, \
            outside `0..=10 | 20..=30`"
        );
    }

    #[test]
    fn prove_reports_a_counterexample_in_a_hole() {
        let input = "domain = ..=100 & !{50}, prove = math_div";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Percent / Percent` is not closed: 100 / 2 = 50 is outside \
            `..=100 & !{50}`"
        );
    }

    #[test]
    fn prove_rejects_an_opaque_domain() {
        let input = "domain = ..=100 & !mul(3), prove = math_div";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs an interval domain; `!mul(3)` is opaque to \
            closure proofs"
        );
    }

    #[test]
    fn prove_rejects_callbacks() {
        let input = "valid = crate::is_valid, prove = math_div";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs an interval domain; `valid` callbacks are opaque \
            to closure proofs"
        );
    }

    #[test]
    fn prove_rejects_an_unknown_operation() {
        let input = "domain = ..=100, prove = math_foo";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "unknown operation `math_foo` for `prove`"
        );
    }

    #[test]
    fn prove_rejects_a_disabled_operation() {
        let input = "domain = ..=100, without = math_div, prove = math_div";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` lists `math_div`, which is not generated"
        );
    }

    #[test]
    fn prove_rejects_a_method_of_a_disabled_group() {
        let input = "domain = ..=100, without = core_int, prove = midpoint";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` lists `midpoint`, which is not generated"
        );
    }

    #[test]
    fn prove_rejects_a_right_hand_side_that_is_not_a_friend() {
        let input = "domain = ..=100, prove = math_div(Other)";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Other` is not a primitive integer or a friend of `Percent`"
        );
    }

    #[test]
    fn prove_rejects_a_right_hand_side_on_a_method() {
        let input = "domain = ..=100, prove = midpoint(u8)";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`midpoint` takes no right-hand side type in `prove`"
        );
    }
}
