#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::domain::syntax::Domain;
    use crate::zmachinery::values::{
        Int,
        N,
        Width,
    };

    fn parse_error(source: &str) -> String {
        let this = syn::parse_str::<Domain>(source);
        assert!(this.is_err(), "{source}");
        return this.err().unwrap().to_string();
    }

    fn domain(source: &str) -> Domain {
        let this = syn::parse_str::<Domain>(source);
        assert!(this.is_ok(), "{source}: {:?}", this.err());
        return this.unwrap();
    }

    fn emitted(
        source: &str,
        subject: N,
    ) -> String {
        let resolved = domain(source).resolve(subject, false);
        assert!(resolved.is_ok(), "{source}: {:?}", resolved.err());
        return resolved.unwrap().emit(&quote! { it }).to_string();
    }

    fn resolve_error(
        source: &str,
        subject: N,
    ) -> String {
        let resolved = domain(source).resolve(subject, false);
        assert!(resolved.is_err(), "{source}");
        return resolved.err().unwrap().to_string();
    }

    // -------------------------------------------------------------------------
    // Grammar

    #[test]
    fn worked_example_emits_the_written_condition() {
        let source = "(1..12 | 87..) & !{10} & !mul(3)";
        let emitted = emitted(source, N::U032);

        assert_eq!(
            emitted,
            "(((it >= (1)) & (it < (12))) || (it >= (87))) && \
            (it != (10)) && ((it % (3)) != 0)",
            "{source}"
        );
    }

    #[test]
    fn written_text_is_spaced_around_set_operators() {
        let source = "(1..12|87..)&!{10,20}&(abs!in..=3)";
        let domain = domain(source);

        assert_eq!(
            domain.text(),
            "(1..12 | 87..) & !{10, 20} & (abs !in ..=3)",
            "{source}"
        );
    }

    #[test]
    fn roster_is_a_union_of_values() {
        let source = "{1, 3, 7}";
        let emitted = emitted(source, N::U032);

        assert_eq!(
            emitted, "(it == (1)) || (it == (3)) || (it == (7))",
            "{source}"
        );
    }

    #[test]
    fn complement_of_a_roster_excludes_each_value() {
        let source = "!{1, 3}";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "(it != (1)) && (it != (3))", "{source}");
    }

    #[test]
    fn empty_roster_is_rejected() {
        let source = "{}";
        let error = parse_error(source);

        assert_eq!(error, "write at least one value: {1}");
    }

    #[test]
    fn range_in_a_roster_is_rejected() {
        let source = "{1..3}";
        let error = parse_error(source);

        assert_eq!(
            error,
            "{…} lists single values; write ranges outside braces: {1} | 3..5"
        );
    }

    #[test]
    fn multiples_test_divisibility() {
        let source = "mul(3)";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "((it % (3)) == 0)", "{source}");
    }

    #[test]
    fn multiples_need_parentheses() {
        let source = "mul";
        let error = parse_error(source);

        assert_eq!(error, "write mul(3) for the multiples of 3");
    }

    #[test]
    fn multiples_take_one_constant() {
        let source = "mul(3, 4)";
        let error = parse_error(source);

        assert_eq!(error, "mul takes one constant: mul(3)");
    }

    #[test]
    fn complement_of_a_range_needs_no_parentheses() {
        let source = "!1..5";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "(! ((it >= (1)) & (it < (5))))", "{source}");
    }

    #[test]
    fn not_in_excludes_a_function_s_results() {
        let source = "abs !in ..3";
        let emitted = emitted(source, N::I032);

        assert_eq!(emitted, "(! ((it) . unsigned_abs () < (3)))", "{source}");
    }

    #[test]
    fn not_in_complements_listed_results_per_value() {
        let source = "count_ones !in {0, 1}";
        let emitted = emitted(source, N::U032);

        assert_eq!(
            emitted,
            "((it) . count_ones () != (0)) && ((it) . count_ones () != (1))",
            "{source}"
        );
    }

    #[test]
    fn complement_before_an_image_suggests_not_in() {
        let source = "!abs in ..3";
        let error = parse_error(source);

        assert_eq!(
            error,
            "a leading `!` reads as complementing `abs`; write `abs !in ..3`"
        );
    }

    #[test]
    fn complement_before_a_not_in_image_suggests_in() {
        let source = "!rem_euclid(16) !in {3}";
        let error = parse_error(source);

        assert_eq!(
            error,
            "a leading `!` reads as complementing `rem_euclid(16)`; write \
            `rem_euclid(16) in {3}`"
        );
    }

    #[test]
    fn double_complement_is_the_set() {
        let source = "!!{3}";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "(it == (3))", "{source}");
    }

    #[test]
    fn image_after_an_operator_needs_no_parentheses() {
        let source = "{0} | abs in 5..10";
        let emitted = emitted(source, N::I032);

        assert_eq!(
            emitted,
            "(it == (0)) || (((it) . unsigned_abs () >= (5)) & \
            ((it) . unsigned_abs () < (10)))",
            "{source}"
        );
    }

    #[test]
    fn operator_after_an_image_is_ambiguous() {
        let source = "abs in ..5 | 10..";
        let error = parse_error(source);

        assert_eq!(
            error,
            "ambiguous `|` after `abs in ..5`; write `abs in (..5 | …)` to \
            extend the function's results, or `(abs in ..5) | …` to combine \
            sets"
        );
    }

    #[test]
    fn operator_after_a_not_in_image_is_ambiguous() {
        let source = "rem_euclid(16) !in {3, 5} & mul(2)";
        let error = parse_error(source);

        assert_eq!(
            error,
            "ambiguous `&` after `rem_euclid(16) !in {3, 5}`; write \
            `rem_euclid(16) !in ({3, 5} & …)` to extend the function's \
            results, or `(rem_euclid(16) !in {3, 5}) & …` to combine sets"
        );
    }

    #[test]
    fn parenthesized_values_form_one_image() {
        let source = "abs in (..5 | 10..)";
        let emitted = emitted(source, N::I032);

        assert_eq!(
            emitted,
            "((it) . unsigned_abs () < (5)) || \
            ((it) . unsigned_abs () >= (10))",
            "{source}"
        );
    }

    #[test]
    fn function_inside_image_values_is_rejected() {
        let source = "abs in (count_ones in {1})";
        let error = parse_error(source);

        assert_eq!(
            error,
            "after `in` come the function's results: a range, {…}, mul(…), \
            or (…)"
        );
    }

    #[test]
    fn double_pipe_is_rejected() {
        let source = "1..2 || 5..6";
        let error = parse_error(source);

        assert_eq!(error, "expected | or & between domain sets");
    }

    #[test]
    fn arithmetic_between_sets_is_rejected() {
        let source = "{1} - {2}";
        let error = parse_error(source);

        assert_eq!(
            error,
            "domains have no arithmetic; combine sets with |, &, and !"
        );
    }

    #[test]
    fn arithmetic_in_a_bound_is_rejected() {
        let source = "1..10 - 2";
        let error = parse_error(source);

        assert_eq!(error, "need a constant; arithmetic is not supported");
    }

    #[test]
    fn parenthesized_constant_is_rejected() {
        let source = "(1)..5";
        let error = parse_error(source);

        assert_eq!(error, "constants take no parentheses; write 1..5");
    }

    #[test]
    fn parenthesized_constant_in_a_roster_is_rejected() {
        let source = "{(5)}";
        let error = parse_error(source);

        assert_eq!(error, "constants take no parentheses; write 1..5");
    }

    #[test]
    fn bare_literal_is_not_a_set() {
        let source = "1";
        let error = parse_error(source);

        assert_eq!(error, "a value alone is not a set; write it as {…}");
    }

    #[test]
    fn bracket_list_is_ordinary_invalid_syntax() {
        let source = "[1..2, 3..4]";
        let error = parse_error(source);

        assert_eq!(error, "expected a range, {…}, mul(…), a function, or (…)");
    }

    #[test]
    fn lens_arguments_are_emitted_parenthesized() {
        let source = "rem_euclid(16) in {3}";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "((it) . rem_euclid ((16)) == (3))", "{source}");
    }

    // -------------------------------------------------------------------------
    // Typing and diagnostics

    #[test]
    fn mismatched_type_constant_is_rejected() {
        let source = "..u8::MAX";
        let error = resolve_error(source, N::U032);

        assert_eq!(
            error,
            "u8::MAX does not match the u32 operand; write u32::MAX or a \
            literal"
        );
    }

    #[test]
    fn lens_result_type_types_its_constants() {
        let source = "abs in ..=i32::MAX";
        let error = resolve_error(source, N::I032);

        assert_eq!(error, "abs yields u32 here; write u32::MAX or a literal");
    }

    #[test]
    fn mismatched_suffix_is_rejected() {
        let source = "..5u8";
        let error = resolve_error(source, N::U032);

        assert_eq!(error, "u8 suffix does not match the u32 operand");
    }

    #[test]
    fn float_constant_on_integer_is_rejected() {
        let source = "..5.0";
        let error = resolve_error(source, N::U032);

        assert_eq!(error, "integer domains need integer literals; write 1");
    }

    #[test]
    fn division_by_zero_is_rejected() {
        let source = "mul(0)";
        let error = resolve_error(source, N::U032);

        assert_eq!(error, "division by zero");
    }

    #[test]
    fn divisor_one_is_rejected() {
        let source = "!mul(1)";
        let error = resolve_error(source, N::U032);

        assert_eq!(error, "every integer is divisible by 1");
    }

    #[test]
    fn negative_divisor_is_rejected() {
        let source = "mul(-3)";
        let error = resolve_error(source, N::I032);

        assert_eq!(error, "negative divisors are not supported");
    }

    #[test]
    fn ilog2_in_emits_value_intervals() {
        let source = "ilog2 in 3..=5";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "((it >= (8)) & (it <= (63)))", "{source}");
    }

    #[test]
    fn ilog2_on_signed_is_rejected() {
        let source = "ilog2 in ..3";
        let error = resolve_error(source, N::I032);

        assert_eq!(error, "ilog2 requires an unsigned operand");
    }

    #[test]
    fn abs_on_unsigned_is_rejected() {
        let source = "abs in ..=3";
        let error = resolve_error(source, N::U032);

        assert_eq!(error, "abs on u32 is the identity; remove it");
    }

    #[test]
    fn function_without_values_is_rejected() {
        let source = "count_ones";
        let error = resolve_error(source, N::U032);

        assert_eq!(
            error,
            "count_ones needs `in` and a set of its results; for example \
            count_ones in ..=3"
        );
    }

    #[test]
    fn signed_only_predicate_on_unsigned_is_rejected() {
        let source = "is_negative";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "is_negative requires a signed operand");
    }

    #[test]
    fn unknown_function_lists_alternatives() {
        let source = "sqrt in ..=3";
        let error = resolve_error(source, N::I032);

        assert!(
            error
                .starts_with("unknown domain function sqrt; available for i32"),
            "{error}"
        );
    }

    #[test]
    fn unknown_function_lists_only_unsigned_functions_for_unsigned() {
        let source = "sqrt in ..=3";
        let error = resolve_error(source, N::U008);

        assert_eq!(
            error,
            "unknown domain function sqrt; available for u8: count_ones, \
            count_zeros, leading_zeros, trailing_zeros, leading_ones, \
            trailing_ones, isqrt, ilog2, abs_diff, rem_euclid, div_euclid, \
            is_power_of_two"
        );
    }

    #[test]
    fn unknown_function_lists_only_signed_functions_for_signed() {
        let source = "sqrt in ..=3";
        let error = resolve_error(source, N::I008);

        assert_eq!(
            error,
            "unknown domain function sqrt; available for i8: count_ones, \
            count_zeros, leading_zeros, trailing_zeros, leading_ones, \
            trailing_ones, abs, unsigned_abs, abs_diff, signum, rem_euclid, \
            div_euclid, is_positive, is_negative"
        );
    }

    #[test]
    fn mismatched_minimum_suggests_the_operand_s_minimum() {
        let source = "i64::MIN..0";
        let error = resolve_error(source, N::I128);

        assert_eq!(
            error,
            "i64::MIN does not match the i128 operand; write i128::MIN or a \
            literal"
        );
    }

    #[test]
    fn mismatched_negated_maximum_keeps_its_sign() {
        let source = "-i64::MAX..0";
        let error = resolve_error(source, N::I128);

        assert_eq!(
            error,
            "-i64::MAX does not match the i128 operand; write -i128::MAX or \
            a literal"
        );
    }

    #[test]
    fn mismatched_lens_minimum_suggests_the_result_s_minimum() {
        let source = "abs in u64::MIN..=3";
        let error = resolve_error(source, N::I032);

        assert_eq!(error, "abs yields u32 here; write u32::MIN or a literal");
    }

    #[test]
    fn empty_range_is_rejected() {
        let source = "5..1";
        let error = resolve_error(source, N::U032);

        assert!(error.starts_with("this range is empty"), "{error}");
    }

    #[test]
    fn tautology_is_rejected() {
        let source = "0..";
        let error = resolve_error(source, N::U032);

        assert_eq!(error, "domain admits every u32 value; remove the domain");
    }

    #[test]
    fn contradiction_is_rejected() {
        let source = "..0";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "domain admits no u8 value");
    }

    #[test]
    fn complement_of_its_own_value_admits_every_value() {
        let source = "{1} | !{1}";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "domain admits every u8 value; remove the domain");
    }

    #[test]
    fn lens_covering_every_result_admits_every_value() {
        let source = "isqrt in ..=15";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "domain admits every u8 value; remove the domain");
    }

    #[test]
    fn lens_result_never_reached_admits_no_value() {
        let source = "signum in {2}";
        let error = resolve_error(source, N::I008);

        assert_eq!(error, "domain admits no i8 value");
    }

    #[test]
    fn multiples_and_their_complement_admit_no_value() {
        let source = "mul(2) & !mul(2)";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "domain admits no u8 value");
    }

    #[test]
    fn every_value_at_one_pointer_width_only_is_accepted() {
        let source = "..=65_535 | {70_000}";
        let resolved = domain(source).resolve(N::USIZ, false);

        assert!(resolved.is_ok(), "{source}: {:?}", resolved.err());
    }

    #[test]
    fn lens_argument_must_fit_every_width() {
        let source = "abs_diff(100_000) in ..5";
        let error = resolve_error(source, N::ISIZ);

        assert_eq!(error, "100_000 does not fit 16-bit isize");
    }

    #[test]
    fn lens_argument_of_a_fixed_width_type_fits_its_width() {
        let source = "abs_diff(100_000) in ..5";
        let resolved = domain(source).resolve(N::U032, false);

        assert!(resolved.is_ok(), "{source}: {:?}", resolved.err());
    }

    #[test]
    fn lens_argument_outside_a_fixed_width_type_names_no_width() {
        let source = "abs_diff(300) in ..5";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "300 does not fit u8");
    }

    #[test]
    fn negative_lens_argument_on_usize_names_no_width() {
        let source = "abs_diff(-1) in ..5";
        let error = resolve_error(source, N::USIZ);

        assert_eq!(error, "-1 does not fit usize");
    }

    #[test]
    fn constant_outside_a_fixed_width_type_is_rejected() {
        let source = "1..=300";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "300 does not fit u8");
    }

    #[test]
    fn negative_constant_on_an_unsigned_type_is_rejected() {
        let source = "-5..10";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "-5 does not fit u8");
    }

    #[test]
    fn constant_outside_a_lens_result_names_the_lens() {
        let source = "abs in ..=1000";
        let error = resolve_error(source, N::I008);

        assert_eq!(error, "1000 does not fit u8, which abs yields here");
    }

    #[test]
    fn divisor_outside_a_fixed_width_type_is_rejected() {
        let source = "!mul(300)";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "300 does not fit u8");
    }

    #[test]
    fn constant_outside_usize_at_some_widths_folds() {
        let source = "1..=300 | 70_000..";
        let emitted = emitted(source, N::USIZ);

        assert!(
            emitted.contains("target_pointer_width = \"16\""),
            "{source}: {emitted}"
        );
    }

    #[test]
    fn constant_outside_usize_at_every_width_is_rejected() {
        let source = "-5..10";
        let error = resolve_error(source, N::USIZ);

        assert_eq!(error, "-5 does not fit usize");
    }

    #[test]
    fn long_run_of_complements_cancels_in_pairs() {
        let source = format!("{}{{1}}", "!".repeat(200_000));
        let emitted = emitted(&source, N::U008);

        assert_eq!(emitted, "(it == (1))");
    }

    #[test]
    fn odd_run_of_complements_complements() {
        let source = format!("{}{{1}}", "!".repeat(200_001));
        let emitted = emitted(&source, N::U008);

        assert_eq!(emitted, "(it != (1))");
    }

    #[test]
    fn complement_run_before_an_image_suggests_not_in() {
        let source = "!!!abs in ..3";
        let error = parse_error(source);

        assert_eq!(
            error,
            "a leading `!` reads as complementing `abs`; write `abs !in ..3`"
        );
    }

    #[test]
    fn parentheses_up_to_the_nesting_limit_are_accepted() {
        let source = format!("{}{{1}}{}", "(".repeat(64), ")".repeat(64));
        let emitted = emitted(&source, N::U008);

        assert_eq!(emitted, "(it == (1))");
    }

    #[test]
    fn parentheses_beyond_the_nesting_limit_are_rejected() {
        let source = format!("{}{{1}}{}", "(".repeat(65), ")".repeat(65));
        let error = parse_error(&source);

        assert_eq!(
            error,
            "parentheses nest deeper than 64 levels; flatten the domain"
        );
    }

    // -------------------------------------------------------------------------
    // Folding and normalization

    #[test]
    fn unsigned_lower_bound_at_zero_is_dropped() {
        let source = "0..10";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "(it < (10))", "{source}");
    }

    #[test]
    fn overlapping_intervals_merge() {
        let source = "1..5 | 3..10";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "((it >= (1)) & (it < (10)))", "{source}");
    }

    #[test]
    fn adjacent_intervals_merge() {
        let source = "1..=4 | 5..10";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "((it >= (1)) & (it < (10)))", "{source}");
    }

    #[test]
    fn disjoint_intervals_are_sorted() {
        let source = "8..10 | 2..=4";
        let emitted = emitted(source, N::U032);

        assert_eq!(
            emitted,
            "((it >= (2)) & (it <= (4))) || ((it >= (8)) & (it < (10)))",
            "{source}"
        );
    }

    #[test]
    fn same_operand_intervals_intersect() {
        let source = "1.. & ..10 & 3..";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "((it >= (3)) & (it < (10)))", "{source}");
    }

    #[test]
    fn singleton_interval_emits_equality() {
        let source = "5..=5";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "(it == (5))", "{source}");
    }

    #[test]
    fn redundant_not_equal_is_dropped() {
        let source = "1..10 & !{20}";
        let emitted = emitted(source, N::U032);

        assert_eq!(emitted, "((it >= (1)) & (it < (10)))", "{source}");
    }

    #[test]
    fn not_equal_at_an_interval_end_makes_it_exclusive() {
        let source = "5..=10 & !{5} & !{10}";
        let emitted = emitted(source, N::U008);

        assert_eq!(emitted, "((it > (5)) & (it < (10)))", "{source}");
    }

    #[test]
    fn not_equals_at_an_interval_end_chain() {
        let source = "!{6} & 5..=10 & !{5}";
        let emitted = emitted(source, N::U008);

        assert_eq!(emitted, "((it > (6)) & (it <= (10)))", "{source}");
    }

    #[test]
    fn excluding_a_singleton_interval_leaves_nothing() {
        let source = "{5} & !{5}";
        let error = resolve_error(source, N::U008);

        assert_eq!(error, "domain admits no u8 value");
    }

    #[test]
    fn relevant_not_equals_are_never_rewritten() {
        let source = "!{10} & !{20} & !{30}";
        let emitted = emitted(source, N::U032);

        assert_eq!(
            emitted, "(it != (10)) && (it != (20)) && (it != (30))",
            "{source}"
        );
    }

    #[test]
    fn non_zero_is_folded_into_the_domain() {
        let source = "1..";
        let resolved = domain(source).resolve(N::U032, true);
        assert!(resolved.is_ok(), "{source}");
        let emitted = resolved.unwrap().emit(&quote! { it }).to_string();

        assert_eq!(emitted, "(it >= (1))", "{source}");
    }

    #[test]
    fn per_width_folding_emits_a_cfg_block() {
        let source = "..=65_535";
        let emitted = emitted(source, N::USIZ);

        assert!(
            emitted.contains("target_pointer_width = \"16\""),
            "{emitted}"
        );
        assert!(
            emitted.contains("let __typekin_domain_valid = true"),
            "{source}: {emitted}"
        );
    }

    // -------------------------------------------------------------------------
    // Zero membership

    #[test]
    fn count_zeros_of_zero_is_the_16_bit_width() {
        let source = "count_zeros in {16}";
        let resolved = domain(source).resolve(N::USIZ, false);
        assert!(resolved.is_ok(), "{source}");
        let zero = Int::NonNegative(0);

        assert!(resolved.unwrap().contains(zero, Width::W16), "{source}");
    }
}

/// The exact evaluator `Within` forms are checked against: every lens agrees
/// with Rust's own method on every 8- and 16-bit value at every pointer
/// width.
#[cfg(test)]
mod lens_values {
    use crate::domain::int::{
        Operand,
        RNode,
        lens_value,
    };
    use crate::domain::syntax::Domain;
    use crate::zmachinery::values::{
        Int,
        N,
        Width,
    };

    /// The operand of `{lens} in {0}` resolved for `subject` at `width`.
    fn operand_of(
        lens: &str,
        subject: N,
        width: Width,
    ) -> Operand {
        let source = format!("{lens} in {{0}}");
        let domain = syn::parse_str::<Domain>(&source);
        assert!(domain.is_ok(), "{source}");
        let resolved = domain.unwrap().resolve(subject, false);
        assert!(resolved.is_ok(), "{source}: {:?}", resolved.err());
        let resolved = resolved.unwrap();
        let RNode::Interval { operand, .. } =
            &resolved.per_width[width.index()]
        else {
            panic!("{source} is not a single interval");
        };
        return operand.clone();
    }

    /// `lens` on every value of `subject` equals `real` at every width.
    fn assert_exact(
        lens: &str,
        subject: N,
        real: impl Fn(i128) -> i128,
    ) {
        let (min, max) = subject.bounds_for_pointer_width(Width::W64);
        for width in Width::ALL {
            let operand = operand_of(lens, subject, width);
            for value in min.to_i128()..=max.to_i128() {
                let it = Int::from_i128(value);
                let expected = Int::from_i128(real(value));
                assert_eq!(
                    lens_value(&operand, it, width),
                    expected,
                    "{lens} of {value}: {subject:?} at {width} bits"
                );
            }
        }
    }

    #[test]
    fn abs_is_exact() {
        let lens = "abs";
        assert_exact(lens, N::I008, |it| i128::from((it as i8).unsigned_abs()));
        assert_exact(lens, N::I016, |it| {
            i128::from((it as i16).unsigned_abs())
        });
    }

    #[test]
    fn unsigned_abs_is_exact() {
        let lens = "unsigned_abs";
        assert_exact(lens, N::I008, |it| i128::from((it as i8).unsigned_abs()));
        assert_exact(lens, N::I016, |it| {
            i128::from((it as i16).unsigned_abs())
        });
    }

    #[test]
    fn abs_diff_is_exact() {
        assert_exact("abs_diff(5)", N::U008, |it| {
            i128::from((it as u8).abs_diff(5))
        });
        assert_exact("abs_diff(-7)", N::I008, |it| {
            i128::from((it as i8).abs_diff(-7))
        });
        assert_exact("abs_diff(300)", N::U016, |it| {
            i128::from((it as u16).abs_diff(300))
        });
        assert_exact("abs_diff(-300)", N::I016, |it| {
            i128::from((it as i16).abs_diff(-300))
        });
    }

    #[test]
    fn signum_is_exact() {
        let lens = "signum";
        assert_exact(lens, N::I008, |it| i128::from((it as i8).signum()));
        assert_exact(lens, N::I016, |it| i128::from((it as i16).signum()));
    }

    #[test]
    fn count_ones_is_exact() {
        let lens = "count_ones";
        assert_exact(lens, N::U008, |it| i128::from((it as u8).count_ones()));
        assert_exact(lens, N::I008, |it| i128::from((it as i8).count_ones()));
        assert_exact(lens, N::U016, |it| i128::from((it as u16).count_ones()));
        assert_exact(lens, N::I016, |it| i128::from((it as i16).count_ones()));
    }

    #[test]
    fn count_zeros_is_exact() {
        let lens = "count_zeros";
        assert_exact(lens, N::U008, |it| i128::from((it as u8).count_zeros()));
        assert_exact(lens, N::I008, |it| i128::from((it as i8).count_zeros()));
        assert_exact(lens, N::U016, |it| i128::from((it as u16).count_zeros()));
        assert_exact(lens, N::I016, |it| i128::from((it as i16).count_zeros()));
    }

    #[test]
    fn leading_zeros_is_exact() {
        let lens = "leading_zeros";
        assert_exact(lens, N::U008, |it| {
            i128::from((it as u8).leading_zeros())
        });
        assert_exact(lens, N::I008, |it| {
            i128::from((it as i8).leading_zeros())
        });
        assert_exact(lens, N::U016, |it| {
            i128::from((it as u16).leading_zeros())
        });
        assert_exact(lens, N::I016, |it| {
            i128::from((it as i16).leading_zeros())
        });
    }

    #[test]
    fn trailing_zeros_is_exact() {
        let lens = "trailing_zeros";
        assert_exact(lens, N::U008, |it| {
            i128::from((it as u8).trailing_zeros())
        });
        assert_exact(lens, N::I008, |it| {
            i128::from((it as i8).trailing_zeros())
        });
        assert_exact(lens, N::U016, |it| {
            i128::from((it as u16).trailing_zeros())
        });
        assert_exact(lens, N::I016, |it| {
            i128::from((it as i16).trailing_zeros())
        });
    }

    #[test]
    fn leading_ones_is_exact() {
        let lens = "leading_ones";
        assert_exact(lens, N::U008, |it| i128::from((it as u8).leading_ones()));
        assert_exact(lens, N::I008, |it| i128::from((it as i8).leading_ones()));
        assert_exact(lens, N::U016, |it| {
            i128::from((it as u16).leading_ones())
        });
        assert_exact(lens, N::I016, |it| {
            i128::from((it as i16).leading_ones())
        });
    }

    #[test]
    fn trailing_ones_is_exact() {
        let lens = "trailing_ones";
        assert_exact(lens, N::U008, |it| {
            i128::from((it as u8).trailing_ones())
        });
        assert_exact(lens, N::I008, |it| {
            i128::from((it as i8).trailing_ones())
        });
        assert_exact(lens, N::U016, |it| {
            i128::from((it as u16).trailing_ones())
        });
        assert_exact(lens, N::I016, |it| {
            i128::from((it as i16).trailing_ones())
        });
    }

    #[test]
    fn rem_euclid_is_exact() {
        assert_exact("rem_euclid(7)", N::U008, |it| {
            i128::from((it as u8).rem_euclid(7))
        });
        assert_exact("rem_euclid(7)", N::I008, |it| {
            i128::from((it as i8).rem_euclid(7))
        });
        assert_exact("rem_euclid(1000)", N::U016, |it| {
            i128::from((it as u16).rem_euclid(1000))
        });
        assert_exact("rem_euclid(1000)", N::I016, |it| {
            i128::from((it as i16).rem_euclid(1000))
        });
    }

    #[test]
    fn div_euclid_is_exact() {
        assert_exact("div_euclid(3)", N::U008, |it| {
            i128::from((it as u8).div_euclid(3))
        });
        assert_exact("div_euclid(3)", N::I008, |it| {
            i128::from((it as i8).div_euclid(3))
        });
        assert_exact("div_euclid(300)", N::U016, |it| {
            i128::from((it as u16).div_euclid(300))
        });
        assert_exact("div_euclid(300)", N::I016, |it| {
            i128::from((it as i16).div_euclid(300))
        });
    }

    #[test]
    fn isqrt_is_exact() {
        let lens = "isqrt";
        assert_exact(lens, N::U008, |it| i128::from((it as u8).isqrt()));
        assert_exact(lens, N::U016, |it| i128::from((it as u16).isqrt()));
    }
}

/// The consumer's functions beside the set.
#[cfg(test)]
mod functions {
    use crate::typ::integral::cfg::Cfg;

    fn config(domain: &str) -> Cfg {
        let input = format!("domain = {domain}");
        let this = syn::parse_str::<Cfg>(&input);
        assert!(this.is_ok(), "{input}: {:?}", this.err());
        return this.unwrap();
    }

    fn error(domain: &str) -> String {
        let input = format!("domain = {domain}");
        let this = syn::parse_str::<Cfg>(&input);
        assert!(this.is_err(), "{input}");
        return this.err().unwrap().to_string();
    }

    /// `domain` is published as `expected`, which can be written back.
    fn assert_dsl(
        domain: &str,
        expected: &str,
    ) {
        let dsl = config(domain).validation.domain_dsl();
        assert_eq!(dsl, expected, "{domain}");
        let again = config(expected).validation.domain_dsl();
        assert_eq!(again, expected, "{domain}");
    }

    #[test]
    fn underscore_is_every_value() {
        assert_dsl("_", "_");
    }

    #[test]
    fn underscore_stands_alone() {
        let message = "`_` is every value and stands alone; remove it to \
            restrict the type";
        assert_eq!(error("_ & 1.."), message);
        assert_eq!(error("_ & self::f(_)"), message);
    }

    #[test]
    fn dsl_keeps_the_parentheses_of_a_union() {
        assert_dsl("(1..5|{9})&self::f(_)", "(1..5 | {9}) & self::f(_)");
    }

    #[test]
    fn dsl_keeps_the_parentheses_of_an_image() {
        assert_dsl("(abs in ..5) & self::f(_)", "(abs in ..5) & self::f(_)");
    }

    #[test]
    fn dsl_writes_the_set_before_the_functions() {
        assert_dsl(
            "self::f(_) & 1.. & Self::g(_) & !{7}",
            "1.. & !{7} & self::f(_) & Self::g(_)",
        );
    }

    #[test]
    fn dsl_of_a_union_is_as_written() {
        assert_dsl("1..5 & !{2} | 7..9", "1..5 & !{2} | 7..9");
    }

    #[test]
    fn dsl_of_functions_alone() {
        let domain = "::a::b(_) & super::c(_) & crate::d(_) & e::f(_)";
        assert_dsl(domain, domain);
    }

    #[test]
    fn constant_path_stays_a_bound() {
        let domain = "..=u8::MAX & self::f(_)";
        assert_dsl(domain, domain);
    }

    #[test]
    fn unqualified_function_names_the_path_to_write() {
        assert_eq!(
            error("is_even(_)"),
            "`is_even` is no function of typekin's; name your own by a path: \
            `self::is_even(_)`",
        );
    }

    #[test]
    fn argument_other_than_the_value_is_rejected() {
        assert_eq!(
            error("::foo::bar::baz(_ * 21)"),
            "a function takes the value and nothing else: `::foo::bar::baz(_)`",
        );
    }

    #[test]
    fn second_argument_is_rejected() {
        assert_eq!(
            error("self::f(_, 2)"),
            "a function takes the value and nothing else: `self::f(_)`",
        );
    }

    #[test]
    fn path_without_a_call_is_rejected() {
        assert_eq!(
            error("self::f"),
            "a function takes the value and nothing else: `self::f(_)`",
        );
    }

    const MISPLACED: &str = "typekin cannot see what `self::f` admits, so a \
        function only narrows the whole domain: write `(..) & self::f(_)`";

    #[test]
    fn function_in_a_union_is_rejected() {
        assert_eq!(error("1..5 | self::f(_)"), MISPLACED);
    }

    #[test]
    fn function_before_a_union_is_rejected() {
        assert_eq!(error("self::f(_) | 1..5"), MISPLACED);
    }

    #[test]
    fn function_inside_a_term_of_a_union_is_rejected() {
        assert_eq!(error("1..5 | 7..9 & self::f(_)"), MISPLACED);
    }

    #[test]
    fn complemented_function_is_rejected() {
        assert_eq!(error("!self::f(_)"), MISPLACED);
    }

    #[test]
    fn parenthesized_function_is_rejected() {
        assert_eq!(error("1..5 & (self::f(_))"), MISPLACED);
    }

    #[test]
    fn function_after_in_is_rejected() {
        assert_eq!(error("abs in self::f(_)"), MISPLACED);
    }
}
