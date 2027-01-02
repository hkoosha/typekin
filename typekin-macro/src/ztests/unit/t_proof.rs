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
        let mut config = syn::parse_str::<Cfg>(input)?;
        // Storage follows the resolved domain, as `ekran` settles it.
        config.validation.resolve(el.into(), MathProvider::None)?;
        let storage = StoragePlan::new(el, config.requires_non_zero_storage());
        return ekran_with(format_ident!("Percent"), Box::new(config), storage)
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
        let input = "domain = 1..=1023 | 49_152..=65_535";
        let expansion = proven_expansion_of(input, N::U016);
        let same = impl_body(&expansion, "BitOrRhs < Percent ,");

        assert!(
            same.contains("PercentItems :: proven (value)"),
            "{input}: {same}"
        );
        // A raw operand keeps the facet module's body, which validates.
        assert!(
            !expansion.contains("BitOrRhs < :: core :: primitive :: u16 ,"),
            "{input}: {expansion}"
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
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);
        let body = impl_body(&expansion, "RemRhs < Percent ,");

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
        let input = "domain = ..=100";
        let expansion = proven_expansion_of(input, N::U016);
        let body = impl_body(&expansion, "RemRhs < Percent ,");

        assert!(body.contains(MAKE_PROVEN), "{input}: {body}");
    }

    #[test]
    fn lens_domain_proves_a_wide_type() {
        let input = "domain = abs in ..=1000";
        let expansion = proven_expansion_of(input, N::I032);
        let body = impl_body(&expansion, "RemRhs < Percent ,");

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

    /// Whether the type under `flags` has its own same-type `&` on `MASKS`, which
    /// skips validation. Without a proof, it uses the facet module's.
    fn proves_masks_bitand(flags: &str) -> bool {
        let input = format!("{flags} domain = {MASKS}");
        let expansion = proven_expansion_of(&input, N::U016);
        let header = "BitAndRhs < Percent ,";
        if !expansion.contains(header) {
            return false;
        }
        let body = regular_form(&expansion, header);
        assert!(body.contains("PercentItems :: proven (value)"), "{body}");
        return true;
    }

    #[test]
    fn default_work_widens_eleven_points() {
        assert!(!proves_masks_bitand(""));
    }

    #[test]
    fn max_proof_budget_raises_the_work() {
        assert!(proves_masks_bitand("overlay = max_proof_budget,"));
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
        let input = "without = proven, domain = ..=100";
        let expansion = proven_expansion_of(input, N::U008);

        assert!(
            !expansion.contains("RemRhs < Percent ,"),
            "{input}: {expansion}"
        );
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

    /// How the constructor of a result starts that the compiler is asked about.
    const ASKED: &str = "PercentItems :: or_panic_unless_closed :: <";

    /// Whether the type of `input` asks the compiler about `{header}`, in the
    /// operator and in its checked form. Otherwise it uses the facet module's
    /// operator, which checks.
    fn asks(
        input: &str,
        el: N,
        header: &str,
    ) -> bool {
        let expansion = proven_expansion_of(input, el);
        if !expansion.contains(header) {
            return false;
        }
        let body = impl_body(&expansion, header);
        assert!(body.contains(ASKED), "{input}: {body}");
        assert!(
            body.contains("PercentItems :: make_unless_closed :: <"),
            "{input}: {body}"
        );
        assert!(!body.contains(PROOF_DOC), "{input}: {body}");
        assert!(body.contains("# [track_caller]"), "{input}: {body}");
        return true;
    }

    const OWN_FUNCTION: &str = "domain = crate::is_valid(_)";

    /// 251 values without the function.
    const FEW_VALUES: &str = "domain = ..=1000 & mul(4) & crate::is_valid(_)";

    #[test]
    fn own_function_asks_the_compiler() {
        assert!(asks(OWN_FUNCTION, N::U008, "DivRhs < Percent ,"));
    }

    #[test]
    fn own_function_asks_about_a_primitive_right_hand_side() {
        let header = "DivRhs < :: core :: primitive :: u8 ,";

        assert!(asks(OWN_FUNCTION, N::U008, header));
    }

    #[test]
    fn own_function_over_few_values_asks_for_a_wider_type() {
        assert!(asks(FEW_VALUES, N::U016, "DivRhs < Percent ,"));
    }

    #[test]
    fn primitive_right_hand_side_of_a_wider_type_is_validated() {
        let header = "DivRhs < :: core :: primitive :: u16 ,";

        assert!(!asks(FEW_VALUES, N::U016, header));
    }

    #[test]
    fn own_function_over_many_values_is_validated() {
        assert!(!asks(OWN_FUNCTION, N::U016, "DivRhs < Percent ,"));
    }

    #[test]
    fn own_function_outside_constants_is_validated() {
        let input = format!("without = konst, {OWN_FUNCTION}");

        assert!(!asks(&input, N::U008, "DivRhs < Percent ,"));
    }

    #[test]
    fn opting_out_of_proofs_asks_nothing() {
        let input = format!("without = proven, {OWN_FUNCTION}");

        assert!(!asks(&input, N::U008, "DivRhs < Percent ,"));
    }

    #[test]
    fn checked_overlay_asks_nothing() {
        let input = format!("overlay = checked, {OWN_FUNCTION}");

        assert!(!asks(&input, N::U008, "DivRhs < Percent ,"));
    }

    /// An ordinary constant would be evaluated in every build.
    #[test]
    fn questions_are_constants_of_generic_functions() {
        let expansion = proven_expansion_of(OWN_FUNCTION, N::U008);

        assert!(
            expansion.contains("fn closed < const __QUESTION :"),
            "{expansion}"
        );
        assert!(
            expansion.contains("fn valid_values < const __USED :"),
            "{expansion}"
        );
    }

    #[test]
    fn domain_without_own_functions_asks_nothing() {
        let expansion = proven_expansion_of("domain = ..=100", N::U008);

        assert!(!expansion.contains("unless_closed"), "{expansion}");
        assert!(!expansion.contains("fn closed"), "{expansion}");
    }

    #[test]
    fn checked_overlay_rejects_a_proof_budget() {
        let input = "overlay = [checked, max_proof_budget], domain = ..=100";
        let expansion = expansion_of(input, N::U008);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "the `checked` overlay validates every result and takes no \
            closure proofs",
            "{input}",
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

        /// The `sequential` same-type addition of `domain` without `unsafe`.
        /// It is the type's own only where a proof shows that it cannot
        /// overflow.
        fn sequential_add(domain: &str) -> String {
            let input = format!("overlay = sequential, domain = {domain}");
            let expansion = proven_expansion_of(&input, N::U016);
            return regular_form(&expansion, "AddRhs < Percent ,").to_string();
        }

        #[test]
        fn default_work_covers_eight_intervals() {
            let body = sequential_add(EIGHT_INTERVALS);

            assert!(body.contains("wrapping_add"), "{body}");
            assert!(!body.contains("checked_add"), "{body}");
        }

        #[test]
        fn widened_intervals_still_fit() {
            let body = sequential_add(NINE_INTERVALS);

            assert!(body.contains("wrapping_add"), "{body}");
            assert!(!body.contains("checked_add"), "{body}");
        }

        /// Without an own body, `+` is the facet module's, which checks.
        #[test]
        fn opting_out_keeps_the_check() {
            let input = format!(
                "overlay = sequential, without = proven, \
                domain = {EIGHT_INTERVALS}"
            );
            let expansion = proven_expansion_of(&input, N::U016);

            assert!(!expansion.contains("AddRhs < Percent ,"), "{expansion}");
            assert!(
                expansion
                    .contains("type Arith = :: typekin :: facet :: Sequential"),
                "{expansion}"
            );
        }

        #[test]
        fn int_addition_stays_the_operator() {
            let input = "domain = ..=1000";
            let expansion = proven_expansion_of(input, N::U016);

            assert!(!expansion.contains("AddRhs < Percent ,"), "{expansion}");
            assert!(
                expansion
                    .contains("type Arith = :: typekin :: facet :: Primitive"),
                "{expansion}"
            );
        }
    }

    /// With the overlay `unsafe`, a proof removes the overflow check.
    #[cfg(test)]
    mod unsafe_on {
        use super::*;

        #[test]
        fn proven_addition_is_unchecked() {
            let input = "overlay = [sequential, unsafe], \
                domain = ..=1000";
            let expansion = proven_expansion_of(input, N::U016);
            let body = regular_form(&expansion, "AddRhs < Percent ,");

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
                    "overlay = [{overlays}], \
                    domain = ..=1000"
                );
                return proven_expansion_of(&input, N::U016);
            });

            assert!(last.contains("unchecked_add"), "{last}");
            assert_eq!(last, first);
        }

        #[test]
        fn int_addition_proven_to_fit_is_unchecked() {
            let input = "overlay = unsafe, \
                domain = ..=1000";
            let expansion = proven_expansion_of(input, N::U016);
            let body = regular_form(&expansion, "AddRhs < Percent ,");

            assert!(
                body.contains("unsafe { lhs . unchecked_add (rhs) }"),
                "{body}"
            );
        }
    }
}
