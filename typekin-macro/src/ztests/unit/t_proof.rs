#[cfg(test)]
mod tests {
    use quote::format_ident;

    use crate::domain::float::MathProvider;
    use crate::machinery::values::N;
    use crate::typ::numeric::cfg::Cfg;
    use crate::typ::numeric::maker::ekran_with;
    use crate::typ::numeric::storage::StoragePlan;

    fn expansion_of(
        input: &str,
        el: N,
    ) -> syn::Result<String> {
        return expansion_named("Percent", input, el);
    }

    /// The expansion of a type named `name` (`r#…` for a raw
    /// identifier).
    fn expansion_named(
        name: &str,
        input: &str,
        el: N,
    ) -> syn::Result<String> {
        let mut config = syn::parse_str::<Cfg>(input)?;
        // Storage follows the resolved domain, as `ekran` settles it.
        config.validation.resolve(el.into(), MathProvider::None)?;
        let storage = StoragePlan::new(el, config.requires_non_zero_storage());
        return ekran_with(
            format_ident!("{}", name),
            Box::new(config),
            storage,
        )
        .and_then(|it| it.ekran(&syn::Visibility::Inherited))
        .map(|it| it.to_string());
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
        the type's domain.\"";

    #[test]
    fn proven_shr_is_documented() {
        let input = "domain = ..=127";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(
            &expansion,
            ":: core :: ops :: Shr < :: core :: primitive :: u32 >",
        );

        assert!(body.contains(PROOF_DOC), "{input}: {body}");
    }

    #[test]
    fn proven_shr_assign_is_documented() {
        let input = "domain = ..=127";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(
            &expansion,
            ":: core :: ops :: ShrAssign < :: core :: primitive :: u32 >",
        );

        assert!(body.contains(PROOF_DOC), "{input}: {body}");
    }

    #[test]
    fn same_type_only_proof_skips_validation_for_the_same_type() {
        let input = "without = external, with = proven, domain = 1..=1023 | 49_152..=65_535";
        let expansion = proven_expansion_of(input, N::U016);
        let same = impl_body(&expansion, "BitOrRhs for Percent");
        let friend = impl_body(&expansion, "BitOrRhs for __T");

        assert!(
            same.contains("PercentItems :: proven (value)"),
            "{input}: {same}"
        );
        assert!(
            friend.contains("PercentItems :: or_panic (value)"),
            "{input}: {friend}"
        );
    }

    #[test]
    fn proven_operator_is_documented() {
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);

        assert!(expansion.contains(PROOF_DOC), "{input}: {expansion}");
    }

    /// The checked form's constructor of a proven result.
    const MAKE_PROVEN: &str = "PercentItems :: make_proven (value)";

    #[test]
    fn proven_checked_method_skips_validation() {
        let input = "without = external, domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    #[test]
    fn facet_mixed_overrides_keep_both_option_constructors() {
        // Addition cannot overflow, but its result may exceed the domain.
        // Checked subtraction, when it has a result, stays in the domain.
        let input = "overlay = sequential, domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);

        assert!(
            expansion.contains("PercentItems :: make (value)"),
            "{input}"
        );
        assert!(expansion.contains("fn make (value"), "{input}");
        assert!(expansion.contains(MAKE_PROVEN), "{input}");
        assert!(expansion.contains("fn make_proven ("), "{input}");
    }

    #[test]
    fn facet_proven_only_overrides_omit_the_validating_constructor() {
        // Here addition can overflow and uses the facet default.
        let input = "overlay = sequential, domain = ..=200";
        let expansion = proven_expansion_of(input, N::U008);

        assert!(expansion.contains(MAKE_PROVEN), "{input}");
        assert!(expansion.contains("fn make_proven ("), "{input}");
        assert!(!expansion.contains("fn make (value"), "{input}");
    }

    #[test]
    fn facet_defaults_need_neither_option_constructor() {
        let input = "overlay = sequential, without = proven, domain = 10..=90";
        let expansion = proven_expansion_of(input, N::U008);

        assert!(!expansion.contains("fn make (value"), "{input}");
        assert!(!expansion.contains("fn make_proven ("), "{input}");
    }

    #[test]
    fn saturating_overrides_validate_unclamped_checked_results() {
        let input = "overlay = saturating, domain = 10..=90";
        let expansion = proven_expansion_of(input, N::U008);

        // Only regular forms clamp. A checked result can be out of range.
        assert!(
            expansion.contains("PercentItems :: make (value)"),
            "{input}"
        );
        assert!(expansion.contains("fn make (value"), "{input}");
        assert!(!expansion.contains("fn make_proven ("), "{input}");
    }

    #[test]
    fn proven_constructor_rechecks_in_debug_builds() {
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);
        let body = helper_body(&expansion, "proven");

        assert!(
            body.contains(":: core :: debug_assert !"),
            "{input}: {body}"
        );
    }

    #[test]
    fn wider_integers_prove_by_default() {
        let input = "without = external, domain = ..=100";
        let expansion = proven_expansion_of(input, N::U016);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    #[test]
    fn lens_domain_proves_a_wide_type() {
        let input = "without = external, domain = abs in ..=1000";
        let expansion = proven_expansion_of(input, N::I032);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    /// The masks `2^k - 1` up to 1023: closed under a same-type `&` (the
    /// lesser of two), not under a raw one, and no longer shown so once
    /// widening to the default work's eight parts joins 0 to 7.
    const MASKS: &str = "{0, 1, 3, 7, 15, 31, 63, 127, 255, 511, 1023}";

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

    /// The same-type `&` of `MASKS` under `flags`.
    fn masks_bitand(flags: &str) -> String {
        let input = format!("without = external, {flags} domain = {MASKS}");
        let expansion = proven_expansion_of(&input, N::U016);
        return regular_form(&expansion, "BitAndRhs for Percent").to_string();
    }

    /// A same-type result built without validation.
    const PROVEN: &str = "PercentItems :: proven (value)";

    #[test]
    fn default_work_widens_eleven_points() {
        let body = masks_bitand("");

        assert!(!body.contains(PROVEN), "{body}");
    }

    #[test]
    fn max_proof_budget_raises_the_work() {
        let body = masks_bitand("with = max_proof_budget,");

        assert!(body.contains(PROVEN), "{body}");
    }

    #[test]
    fn explicit_proven_keeps_the_default_work() {
        let body = masks_bitand("with = proven,");

        assert!(!body.contains(PROVEN), "{body}");
    }

    #[test]
    fn sequential_neg_without_min_wraps() {
        let input = "overlay = sequential, domain = -100..=100";
        let expansion = proven_expansion_of(input, N::I032);
        let body = impl_body(&expansion, ":: core :: ops :: Neg for Percent");

        assert!(body.contains("wrapping_neg"), "{input}: {body}");
        assert!(!body.contains("checked_neg"), "{input}: {body}");
    }

    #[test]
    fn eight_bit_integers_opt_out_of_proofs() {
        let input = "without = [external, proven], domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(!body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    #[test]
    fn structural_neg_proof_ignores_the_proven_flag() {
        let input = "domain = -100..=100";
        let expansion = proven_expansion_of(input, N::I016);
        let body = impl_body(&expansion, ":: core :: ops :: Neg for Percent");

        assert!(
            body.contains("PercentItems :: proven (value)"),
            "{input}: {body}"
        );
    }

    #[test]
    fn prove_raises_the_work() {
        let body = masks_bitand("prove = bitand,");

        assert!(body.contains(PROVEN), "{body}");
    }

    #[test]
    fn prove_rejects_disabled_proofs() {
        let input = "without = proven, domain = ..=100, prove = rem";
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
    fn checked_overlay_rejects_proof_flags() {
        for flag in [
            "max_proof_budget",
            "proven",
        ] {
            let input =
                format!("overlay = checked, with = {flag}, domain = ..=100");
            let expansion = expansion_of(&input, N::U008);
            assert!(expansion.is_err(), "{input}");

            assert_eq!(
                expansion.unwrap_err().to_string(),
                "the `checked` overlay validates every result and takes no \
                closure proofs",
                "{input}",
            );
        }
    }

    #[test]
    fn rejects_prove_when_operations_report_failure() {
        let input = "overlay = checked, domain = ..=100, prove = rem";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "the `checked` overlay validates every result and takes no `prove`"
        );
    }

    #[test]
    fn prove_reports_a_counterexample() {
        let input = "domain = ..=100, prove = add";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Percent + Percent` is not closed: 1 + 100 = 101 is outside \
            `..=100`"
        );
    }

    #[test]
    fn checked_success_does_not_prove_wrapping_addition() {
        let input = "overlay = sequential, domain = mul(3),
            with = core_wrapping, prove = [add, wrapping_add]";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        let error = expansion.unwrap_err().to_string();
        assert!(
            error.contains("`Percent::wrapping_add` is not closed"),
            "{error}"
        );
        assert!(error.contains("outside `mul(3)`"), "{error}");
    }

    #[test]
    fn same_type_success_does_not_prove_raw_addition() {
        let input = "domain = mul(4), prove = [add, add(u8)]";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        let error = expansion.unwrap_err().to_string();
        assert!(error.contains("`Percent + u8` is not closed"), "{error}");
        assert!(error.contains("0 + 1 = 1"), "{error}");
    }

    #[test]
    fn prove_names_a_raw_identifier_type_without_its_prefix() {
        let input = "domain = ..=100, prove = add";
        let expansion = expansion_named("r#Type", input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Type + Type` is not closed: 1 + 100 = 101 is outside `..=100`"
        );
    }

    #[test]
    fn prove_reports_a_width_specific_counterexample() {
        let input = "domain = ..=70_000, with = core_saturating, prove = saturating_add";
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
        let input = "domain = 0..=10 | 20..=30, prove = bitand";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "cannot prove `Percent & Percent`: results may reach 0..=30, \
            outside `0..=10 | 20..=30`"
        );
    }

    #[test]
    fn prove_reports_a_domain_of_too_many_pieces() {
        // Multiples of 4, so every result is valid and there is no example.
        let values = (0..=256).map(|it| (4 * it).to_string());
        let values = values.collect::<Vec<_>>().join(", ");
        let input = format!("domain = {{{values}}}, prove = bitand");
        let expansion = expansion_of(&input, N::U016);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "cannot prove `Percent & Percent`: the domain has more than 256 \
            pieces, the limit"
        );
    }

    #[test]
    fn prove_reports_a_counterexample_in_a_hole() {
        let input = "domain = ..=100 & !{50}, prove = div";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Percent / Percent` is not closed: 100 / 2 = 50 is outside \
            `..=100 & !{50}`"
        );
    }

    #[test]
    fn prove_reports_a_counterexample_over_the_proof_work() {
        let odd = "{1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31, \
            33, 35, 37, 39}";
        let input = format!("domain = {odd}, prove = add");
        let expansion = expansion_of(&input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            format!(
                "`Percent + Percent` is not closed: 1 + 1 = 2 is outside `{odd}`"
            )
        );
    }

    #[test]
    fn prove_rejects_an_opaque_domain() {
        let input = "domain = ..=100 & !(count_ones in {1}), prove = div";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs an interval domain; `count_ones in !{1}` is \
            opaque to closure proofs"
        );
    }

    #[test]
    fn prove_rejects_callbacks_over_too_many_values() {
        let input = "domain = ..=1000 & crate::is_valid(_), prove = div";
        let expansion = expansion_of(input, N::U016);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs an interval domain; the functions in `domain` are \
            opaque to closure proofs; enumeration needs the rest of the domain \
            to admit at most 256 values"
        );
    }

    #[test]
    fn prove_enumerates_callbacks_of_a_wider_type_with_few_values() {
        let input = "without = external, domain = ..=1000 & mul(4) & \
            crate::is_valid(_), prove = div";
        let expansion = proven_expansion_of(input, N::U016);
        let body = impl_body(&expansion, "DivRhs for Percent");

        assert!(
            body.contains("PercentItems :: proven (value)"),
            "{input}: {body}"
        );
        assert!(
            expansion.contains("const CLOSURE_VALUES :"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn prove_rejects_a_primitive_right_hand_side_of_a_wider_type() {
        let input =
            "domain = ..=1000 & mul(4) & crate::is_valid(_), prove = div(u16)";
        let expansion = expansion_of(input, N::U016);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs an interval domain; the functions in `domain` are \
            opaque to closure proofs; enumeration tries every right-hand side \
            value on `u8` and `i8` types only"
        );
    }

    #[test]
    fn prove_rejects_callbacks_outside_constants() {
        let input = "konst = false, domain = crate::is_valid(_), prove = div";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` needs an interval domain; the functions in `domain` are opaque to closure proofs; enumeration needs const validation; omit \
            `konst = false`"
        );
    }

    #[test]
    fn prove_enumerates_callbacks_of_an_eight_bit_type() {
        let input =
            "without = external, domain = crate::is_valid(_), prove = div";
        let expansion = proven_expansion_of(input, N::I008);
        let body = impl_body(&expansion, "DivRhs for Percent");

        assert!(
            body.contains("PercentItems :: proven (value)"),
            "{input}: {body}"
        );
        assert!(
            expansion.contains("const CLOSURE_PROOF_0 : ()"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn enumeration_covers_only_the_listed_right_hand_side() {
        let input =
            "without = external, domain = crate::is_valid(_), prove = div";
        let expansion = proven_expansion_of(input, N::U008);
        let friend = impl_body(&expansion, "DivRhs for __T");

        assert!(
            friend.contains("PercentItems :: or_panic (value)"),
            "{input}: {friend}"
        );
    }

    #[test]
    fn enumeration_of_a_primitive_right_hand_side_covers_the_same_type() {
        let input =
            "without = external, domain = crate::is_valid(_), prove = div(u8)";
        let expansion = proven_expansion_of(input, N::U008);
        let same = impl_body(&expansion, "DivRhs for Percent");

        assert!(
            same.contains("PercentItems :: proven (value)"),
            "{input}: {same}"
        );
    }

    #[test]
    fn enumerated_operator_is_documented() {
        let input = "domain = ..=100 & crate::is_valid(_), prove = div";
        let expansion = proven_expansion_of(input, N::U008);

        assert!(expansion.contains(PROOF_DOC), "{input}: {expansion}");
    }

    #[test]
    fn unlisted_operations_of_an_enumerable_type_validate() {
        let input =
            "without = external, domain = crate::is_valid(_), prove = div";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(&expansion, "RemRhs for Percent");

        assert!(
            body.contains("PercentItems :: or_panic (value)"),
            "{input}: {body}"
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
        let input = "domain = ..=100, overlay = point, prove = add";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` lists `add`, which is not generated"
        );
    }

    #[test]
    fn prove_rejects_a_method_of_a_disabled_group() {
        let input = "domain = ..=100, without = core_math, prove = midpoint";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`prove` lists `midpoint`, which is not generated"
        );
    }

    #[test]
    fn prove_accepts_every_saturating_operator() {
        let input = "overlay = saturating, domain = 1..=100, prove = [add, sub, mul, div]";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_ok(), "{input}: {:?}", expansion.err());
    }

    #[test]
    fn prove_still_checks_a_method_of_a_saturating_type() {
        let input = "overlay = saturating, domain = 1..=100, \
            with = core_saturating, prove = saturating_add";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`Percent::saturating_add` is not closed: saturating_add(1, 100) \
            = 101 is outside `1..=100`"
        );
    }

    #[test]
    fn prove_rejects_a_right_hand_side_that_is_not_a_friend() {
        for rhs in [
            "Other",
            "u64",
        ] {
            let input = format!("domain = ..=100, prove = div({rhs})");
            let expansion = expansion_of(&input, N::U008);
            assert!(expansion.is_err(), "{input}");

            assert_eq!(
                expansion.unwrap_err().to_string(),
                format!(
                    "`{rhs}` is not a `Math` friend of `Percent`: \
                    `Percent / {rhs}` is not generated"
                ),
                "{input}",
            );
        }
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

    /// Without the overlay `unsafe`, a proof picks a safe method.
    #[cfg(test)]
    mod unsafe_off {
        use super::*;

        /// A domain of eight intervals, the default work's parts.
        const EIGHT_INTERVALS: &str = "1..=2 | 4..=5 | 7..=8 | 10..=11 | 13..=14 \
            | 16..=17 | 19..=20 | 22..=23";

        /// A domain of nine intervals, one part past the default work.
        const NINE_INTERVALS: &str = "1..=2 | 4..=5 | 7..=8 | 10..=11 | 13..=14 \
            | 16..=17 | 19..=20 | 22..=23 | 25..=26";

        /// The `sequential` same-type addition of `domain` without
        /// `unsafe`: `wrapping_add` where a proof shows it cannot overflow,
        /// `checked_add` otherwise.
        fn sequential_add(
            flags: &str,
            domain: &str,
        ) -> String {
            let input = format!(
                "overlay = sequential, {flags} \
                domain = {domain}"
            );
            let expansion = proven_expansion_of(&input, N::U016);
            return regular_form(&expansion, "AddRhs for Percent").to_string();
        }

        #[test]
        fn default_work_covers_eight_intervals() {
            let body = sequential_add("without = external,", EIGHT_INTERVALS);

            assert!(body.contains("wrapping_add"), "{body}");
            assert!(!body.contains("checked_add"), "{body}");
        }

        #[test]
        fn widened_intervals_still_fit() {
            let body = sequential_add("without = external,", NINE_INTERVALS);

            assert!(body.contains("wrapping_add"), "{body}");
            assert!(!body.contains("checked_add"), "{body}");
        }

        #[test]
        fn opting_out_keeps_the_check() {
            let body = sequential_add(
                "without = [external, proven],",
                EIGHT_INTERVALS,
            );

            assert!(body.contains("checked_add"), "{body}");
        }

        #[test]
        fn int_addition_stays_the_operator() {
            let input = "without = external, domain = ..=1000";
            let expansion = proven_expansion_of(input, N::U016);
            let body = regular_form(&expansion, "AddRhs for Percent");

            assert!(body.contains("lhs + rhs"), "{body}");
            assert!(!body.contains("unchecked_add"), "{body}");
        }
    }

    /// With the overlay `unsafe`, a proof removes the overflow check.
    #[cfg(test)]
    mod unsafe_on {
        use super::*;

        #[test]
        fn proven_addition_is_unchecked() {
            let input = "without = external, overlay = [sequential, unsafe], \
                domain = ..=1000";
            let expansion = proven_expansion_of(input, N::U016);
            let body = regular_form(&expansion, "AddRhs for Percent");

            assert!(
                body.contains("unsafe { lhs . unchecked_add (rhs) }"),
                "{body}"
            );
            assert!(body.contains(":: core :: debug_assert !"), "{body}");
        }

        #[test]
        fn the_position_of_the_overlay_does_not_matter() {
            let [
                last,
                first,
            ] = [
                "sequential, unsafe",
                "unsafe, sequential",
            ]
            .map(|overlays| {
                let input = format!(
                    "without = external, overlay = [{overlays}], \
                    domain = ..=1000"
                );
                return proven_expansion_of(&input, N::U016);
            });

            assert!(last.contains("unchecked_add"), "{last}");
            assert_eq!(last, first);
        }

        #[test]
        fn int_addition_proven_to_fit_is_unchecked() {
            let input = "without = external, overlay = unsafe, \
                domain = ..=1000";
            let expansion = proven_expansion_of(input, N::U016);
            let body = regular_form(&expansion, "AddRhs for Percent");

            assert!(
                body.contains("unsafe { lhs . unchecked_add (rhs) }"),
                "{body}"
            );
        }
    }
}
