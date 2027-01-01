//! Rejections only rustc can report: privacy, name resolution, trait
//! bounds inside generated code, borrow checking, and constant evaluation.
//! Typekin's own diagnostics are unit-tested in `src/ztests/unit/`, and
//! missing traits or methods are asserted in the fast modules.

use crate::fx_compile_fail::*;
use crate::*;

#[cfg(test)]
mod extremes {
    use super::*;

    #[test]
    fn absent_extreme_fails_const_unwrap() {
        assert_rejected(&CHECKED, &ABSENT_EXTREME);
    }
}

#[cfg(test)]
mod hiding {
    use super::*;

    #[test]
    fn hidden_type_rejects_tuple_construction_in_defining_module() {
        assert_rejected(&CHECKED, &HIDDEN_TUPLE_CONSTRUCTION);
    }

    #[test]
    fn hidden_type_rejects_field_access_in_defining_module() {
        assert_rejected(&CHECKED, &HIDDEN_FIELD_ACCESS);
    }

    #[test]
    fn hidden_type_cannot_see_fn_local_validator() {
        assert_rejected(&CHECKED, &HIDDEN_FN_LOCAL_VALIDATOR);
    }
}

#[cfg(test)]
mod generated_unsafe {
    use super::*;
    use crate::fx_compile_pass::{
        SAFE_FAMILIES,
        SWITCH_BLANK,
        SWITCH_DEPENDENCY,
        SWITCH_FORBIDDEN,
        SWITCH_REQUIRED,
        SWITCH_UNSET,
        check_switch,
    };

    const INVALID: &str = "TYPEKIN_UNSAFE must be unset, auto";

    #[test]
    fn switch_rejects_invalid_values_at_build_time() {
        let checked = check_switch(Some("true"));
        assert_build_failure(&checked, INVALID);
    }

    /// Negative control: the same crate with a valid switch must not
    /// satisfy the build-failure assertion.
    #[test]
    #[should_panic(expected = "fixture compiled")]
    fn valid_switch_fails_the_build_failure_assertion() {
        assert_build_failure(&SWITCH_FORBIDDEN, INVALID);
    }

    /// Negative control: an error inside a case is no failure of a dependency,
    /// even when its message matches.
    #[test]
    #[should_panic(expected = "expected a build failure")]
    fn rejected_case_fails_the_build_failure_assertion() {
        assert_build_failure(&SWITCH_ERRORS, SWITCH_PATTERN.expected);
    }

    #[test]
    fn switch_rejects_pattern_storage() {
        assert_rejected_at(
            &SWITCH_ERRORS,
            &SWITCH_PATTERN,
            "overlay = [pattern_storage, unsafe]",
        );
    }

    #[test]
    fn blank_switch_leaves_the_choice_to_the_type() {
        assert_rejected_at(
            &SWITCH_BLANK,
            &FORBIDDEN_ENUM_UNSAFE,
            "struct Level",
        );
    }

    #[test]
    fn required_unsafe_reaches_types_without_the_overlay() {
        let rejected = Rejection {
            name: SAFE_FAMILIES.name,
            source: SAFE_FAMILIES.source,
            expected: "of an `unsafe`",
        };
        assert_rejected(&SWITCH_REQUIRED, &rejected);
    }

    #[test]
    fn required_unsafe_reaches_dependencies() {
        let rejected = Rejection {
            name: SWITCH_DEPENDENCY.name,
            source: SWITCH_DEPENDENCY.source,
            expected: "assertion failed",
        };
        assert_rejected(&SWITCH_REQUIRED, &rejected);
    }

    #[test]
    fn forbidden_unsafe_code_rejects_enum_unsafe() {
        assert_rejected_at(
            &SWITCH_UNSET,
            &FORBIDDEN_ENUM_UNSAFE,
            "struct Level",
        );
    }

    #[test]
    fn forbidden_unsafe_code_rejects_proven_unsafe() {
        assert_rejected_at(
            &SWITCH_UNSET,
            &FORBIDDEN_PROVEN_UNSAFE,
            "struct Score",
        );
    }

    #[test]
    fn forbidden_unsafe_code_rejects_float_vouching() {
        assert_rejected_at(
            &SWITCH_UNSET,
            &FORBIDDEN_FLOAT_UNSAFE,
            "struct Ratio",
        );
    }

    #[test]
    fn forbidden_unsafe_code_rejects_bitflag_unsafe() {
        assert_rejected_at(
            &SWITCH_UNSET,
            &FORBIDDEN_BITFLAG_UNSAFE,
            "enum Flag",
        );
    }

    #[test]
    fn forbidden_unsafe_code_rejects_text_vouching() {
        assert_rejected_at(
            &SWITCH_UNSET,
            &FORBIDDEN_TEXT_UNSAFE,
            "struct Name",
        );
    }

    #[test]
    fn forbidden_unsafe_code_rejects_packed_vouching() {
        assert_rejected_at(
            &SWITCH_UNSET,
            &FORBIDDEN_PACKED_UNSAFE,
            "struct Header",
        );
    }
}

#[cfg(test)]
mod bitflags {
    use super::*;

    #[test]
    fn bitflag_rejects_a_variant_outside_the_nested_domain() {
        assert_rejected(&CHECKED, &BITFLAG_VARIANT_OUTSIDE_DOMAIN);
    }

    #[test]
    fn bitflag_needs_a_const_callback_even_under_none() {
        assert_rejected(&CHECKED, &BITFLAG_NON_CONST_CALLBACK);
    }

    #[test]
    fn bitflag_value_type_of_a_private_enum_is_private() {
        assert_rejected(&CHECKED, &BITFLAG_PRIVATE_VALUE);
    }
}

#[cfg(test)]
mod friends {
    use super::*;

    #[test]
    fn friend_construction_cannot_change_direction() {
        assert_rejected(&CHECKED, &FRIEND_DIRECTION);
    }

    #[test]
    fn float_rejects_a_lossy_integral_newtype_friend() {
        assert_rejected(&CHECKED, &LOSSY_INTEGRAL_FRIEND);
    }

    #[test]
    fn integral_rejects_a_float_newtype_friend() {
        assert_rejected(&CHECKED, &FLOAT_FRIEND_OF_INTEGRAL);
    }

    #[test]
    fn friends_reports_a_value_without_into_at_the_key() {
        assert_rejected_at(
            &CHECKED,
            &FRIENDS_VALUE_WITHOUT_INTO,
            "value = u16",
        );
    }

    #[test]
    fn integral_rejects_a_non_copy_rel_friend() {
        assert_rejected(&CHECKED, &NON_COPY_REL_FRIEND);
    }

    #[test]
    fn integral_rejects_a_generic_non_copy_rel_friend() {
        assert_rejected(&CHECKED, &NON_COPY_GENERIC_REL_FRIEND);
    }
}

#[cfg(test)]
mod generic_markers {
    use super::*;

    #[test]
    fn lifetime_markers_cannot_escape_their_borrow() {
        assert_rejected(&CHECKED, &LIFETIME_ESCAPE);
    }

    #[test]
    fn bare_marker_gate_conflicts_with_caller_subtraction() {
        assert_rejected_at(&COHERENCE, &BARE_MARKER_OPERAND, "Sub<Other<D>>");
    }

    #[test]
    fn a_higher_ranked_marker_does_not_coerce() {
        assert_rejected(&CHECKED, &HIGHER_RANKED_MARKER);
    }

    #[test]
    fn a_marker_with_split_lifetimes_does_not_coerce() {
        assert_rejected(&CHECKED, &SPLIT_LIFETIMES_MARKER);
    }

    #[test]
    fn a_marker_with_merged_lifetimes_does_not_coerce() {
        assert_rejected(&CHECKED, &MERGED_LIFETIMES_MARKER);
    }
}

#[cfg(test)]
mod literal_macros {
    use super::*;

    #[test]
    fn literal_rejects_a_same_named_type_at_the_call_site() {
        assert_rejected(&CHECKED, &LITERAL_SAME_NAMED_TYPE);
    }

    #[test]
    fn lit_path_must_name_the_annotated_type() {
        assert_rejected(&CHECKED, &LITERAL_PATH_OF_ANOTHER_TYPE);
    }

    #[test]
    fn literal_export_of_one_macro_needs_lit_path() {
        assert_rejected(&CHECKED, &LITERAL_EXPORT_OF_ONE_MACRO);
    }

    #[test]
    fn literal_item_form_rejects_outer_generic_parameters() {
        assert_rejected(&CHECKED, &LITERAL_OUTER_GENERICS);
    }

    #[test]
    fn literal_rejects_a_value_outside_the_domain() {
        assert_rejected(&CHECKED, &LITERAL_OUTSIDE_DOMAIN);
    }

    #[test]
    fn literal_rejects_a_float_outside_the_domain() {
        assert_rejected(&CHECKED, &LITERAL_FLOAT_OUTSIDE_DOMAIN);
    }

    #[test]
    fn literal_rejects_a_value_failing_a_valid_callback() {
        assert_rejected(&CHECKED, &LITERAL_FAILING_CALLBACK);
    }

    #[test]
    fn literal_error_appends_the_tokens_unquoted() {
        assert_rejected(&CHECKED, &LITERAL_TOKENS_UNQUOTED);
    }

    #[test]
    fn literal_error_uses_the_noun() {
        assert_rejected(&CHECKED, &LITERAL_NOUN);
    }

    #[test]
    fn text_literal_rejects_a_text_failing_a_constraint() {
        assert_rejected(&CHECKED, &TEXT_LITERAL_CONSTRAINT);
    }

    #[test]
    fn text_literal_rejects_a_text_outside_the_domain() {
        assert_rejected(&CHECKED, &TEXT_LITERAL_DOMAIN);
    }

    #[test]
    fn text_literal_rejects_a_text_failing_a_valid_callback() {
        assert_rejected(&CHECKED, &TEXT_LITERAL_CALLBACK);
    }

    #[test]
    fn text_literal_needs_a_const_callback() {
        assert_rejected(&CHECKED, &TEXT_LITERAL_NON_CONST_CALLBACK);
    }
}

#[cfg(test)]
mod constness {
    use super::*;

    #[test]
    fn default_validation_rejects_a_runtime_callback() {
        assert_rejected(&CHECKED, &INTEGRAL_NON_CONST_CALLBACK);
    }

    #[test]
    fn default_static_text_rejects_a_runtime_callback() {
        assert_rejected(&CHECKED, &STATIC_TEXT_NON_CONST_CALLBACK);
    }

    #[test]
    fn konst_false_disables_constant_validation() {
        assert_rejected(&CHECKED, &NONE_VALIDATION_NOT_CONST);
    }

    #[test]
    fn konst_false_disables_constant_bit_counts() {
        assert_rejected(&CHECKED, &NONE_BIT_COUNT_NOT_CONST);
    }

    #[test]
    fn float_domain_sqrt_is_not_const() {
        assert_rejected(&CHECKED, &SQRT_DOMAIN_NOT_CONST);
    }
}

#[cfg(test)]
mod within {
    use super::*;

    #[test]
    fn within_refutes_a_value_outside_the_domain() {
        assert_rejected(&CHECKED, &WITHIN_OUTSIDE_DOMAIN);
    }

    #[test]
    fn within_refutes_a_value_outside_the_raw_range() {
        assert_rejected(&CHECKED, &WITHIN_OUTSIDE_RAW_RANGE);
    }

    #[test]
    fn within_table_refutes_a_failing_callback() {
        assert_rejected(&CHECKED, &WITHIN_FAILING_CALLBACK);
    }

    #[test]
    fn within_reports_an_opaque_source() {
        assert_rejected(&CHECKED, &WITHIN_OPAQUE_SOURCE);
    }

    #[test]
    fn within_reports_a_check_over_budget() {
        assert_rejected(&CHECKED, &WITHIN_OVER_BUDGET);
    }

    #[test]
    fn typekin_text_friend_rejects_an_owned_source_of_a_static_target() {
        assert_rejected(&CHECKED, &TYPEKIN_TEXT_FRIEND_OWNED_SOURCE);
    }

    #[test]
    fn within_refutes_a_source_from_another_crate() {
        assert_rejected(&CHECKED, &WITHIN_OTHER_CRATE);
    }

    #[test]
    fn bare_dependency_path_is_read_as_a_caller_item() {
        assert_rejected(&CHECKED, &BARE_DEPENDENCY_PATH);
    }

    #[test]
    fn within_refutes_a_usize_source_on_64_bit_targets() {
        assert_rejected(&CHECKED, &WITHIN_POINTER_WIDTH);
    }

    #[test]
    fn checked_of_takes_only_within_friends() {
        assert_rejected(&CHECKED, &WITHIN_OF_UNDER_CHECKED);
    }

    #[test]
    fn within_refutes_a_generic_target_where_instantiated() {
        assert_rejected(&BUILT, &WITHIN_GENERIC_TARGET);
    }

    #[test]
    fn within_refutes_a_generic_target_at_check() {
        assert_rejected(&CHECKED, &WITHIN_GENERIC_TARGET_CHECKED);
    }

    #[test]
    fn within_rejects_a_source_without_a_domain() {
        assert_rejected(&CHECKED, &WITHIN_SOURCE_WITHOUT_DOMAIN);
    }

    #[test]
    fn a_domain_is_bound_to_its_owner() {
        assert_rejected(&CHECKED, &FOREIGN_DOMAIN);
    }

    #[test]
    fn safe_code_cannot_vouch_for_an_integer_domain() {
        assert_rejected(&CHECKED, &SAFE_INTEGER_VOUCH);
    }

    #[test]
    fn safe_code_cannot_vouch_for_a_float_domain() {
        assert_rejected(&CHECKED, &SAFE_FLOAT_VOUCH);
    }

    #[test]
    fn safe_code_cannot_vouch_for_a_text_domain() {
        assert_rejected(&CHECKED, &SAFE_TEXT_VOUCH);
    }

    #[test]
    fn integer_targets_require_an_integer_source() {
        assert_rejected(&CHECKED, &FLOAT_AS_INTEGER);
    }

    #[test]
    fn within_rejects_a_narrower_float_kind() {
        assert_rejected(&CHECKED, &FLOAT_NARROWING);
    }

    #[test]
    fn float_within_reports_the_first_inexact_integer() {
        assert_rejected(&CHECKED, &INTEGER_INEXACT);
    }

    #[test]
    fn float_within_identifies_an_excluded_zero() {
        assert_rejected(&CHECKED, &FLOAT_OUTSIDE);
    }
}

#[cfg(test)]
mod prove_enumeration {
    use super::*;

    #[test]
    fn prove_enumeration_refutes_an_operation() {
        assert_rejected(&CHECKED, &PROVE_ENUMERATION_REFUTED);
    }

    #[test]
    fn prove_enumeration_refutes_a_signed_forward() {
        assert_rejected(&CHECKED, &PROVE_ENUMERATION_FORWARD);
    }

    #[test]
    fn prove_enumeration_refutes_a_wider_type() {
        assert_rejected(&CHECKED, &PROVE_ENUMERATION_WIDE);
    }

    #[test]
    fn prove_enumeration_refutes_a_generic_type_where_instantiated() {
        assert_rejected(&BUILT, &PROVE_ENUMERATION_GENERIC);
    }
}

#[cfg(test)]
mod rescale {
    use super::*;

    #[test]
    fn rescale_rejects_a_source_with_holes() {
        assert_rejected(&CHECKED, &RESCALE_HOLEY_SOURCE);
    }

    #[test]
    fn rescale_rejects_a_source_of_one_value() {
        assert_rejected(&CHECKED, &RESCALE_POINT_SOURCE);
    }

    #[test]
    fn rescale_friend_takes_no_of() {
        assert_rejected(&CHECKED, &RESCALE_GRANTS_NO_MAKE);
    }

    #[test]
    fn rescale_rejects_a_generic_target_where_instantiated() {
        assert_rejected(&BUILT, &RESCALE_GENERIC_TARGET);
    }

    #[test]
    fn rescale_rejects_a_generic_target_at_check() {
        assert_rejected(&CHECKED, &RESCALE_GENERIC_TARGET_CHECKED);
    }
}

#[cfg(test)]
mod packed {
    use super::*;

    #[test]
    fn packed_refutes_a_field_too_wide_for_its_window() {
        assert_rejected(&CHECKED, &PACKED_FIELD_TOO_WIDE);
    }

    #[test]
    fn packed_refutes_a_signed_field_too_wide_for_its_window() {
        assert_rejected(&CHECKED, &PACKED_SIGNED_FIELD_TOO_WIDE);
    }

    #[test]
    fn packed_cannot_prove_non_zero_when_every_field_admits_zero() {
        assert_rejected(&CHECKED, &PACKED_NON_ZERO_UNPROVEN);
    }

    #[test]
    fn packed_rejects_a_non_const_field_by_default() {
        assert_rejected(&CHECKED, &PACKED_NON_CONST_FIELD);
    }

    #[test]
    fn packed_refutes_a_packed_field_too_wide_for_its_window() {
        assert_rejected(&CHECKED, &PACKED_PACKED_FIELD_TOO_WIDE);
    }

    #[test]
    fn packed_reports_a_plain_enum_field_at_the_field() {
        assert_rejected_at(&CHECKED, &PACKED_PLAIN_ENUM_FIELD, "mode: Mode");
    }

    #[test]
    fn packed_reports_a_float_backed_field_at_the_field() {
        assert_rejected_at(
            &CHECKED,
            &PACKED_FLOAT_BACKED_FIELD,
            "ratio: Ratio",
        );
    }

    #[test]
    fn packed_reports_an_aliased_primitive_field_at_the_field() {
        assert_rejected_at(
            &CHECKED,
            &PACKED_ALIASED_PRIMITIVE_FIELD,
            "byte: Byte",
        );
    }

    /// The negative control of `assert_rejected_at`: errors on another line
    /// than the one named fail it.
    #[test]
    #[should_panic(expected = "was rejected elsewhere than at")]
    fn rejection_at_another_line_fails_the_located_assertion() {
        assert_rejected_at(&CHECKED, &PACKED_PLAIN_ENUM_FIELD, "#[bits(0..2)]");
    }
}

#[cfg(test)]
mod facet {
    use super::*;

    #[test]
    fn facet_needs_the_facet_feature() {
        assert_rejected(&FACET_ABSENT_CHECKED, &FACET_WITHOUT_FEATURE);
    }

    #[test]
    fn facet_within_refutes_a_value_outside_the_domain() {
        assert_rejected(&CHECKED, &FACET_WITHIN_OUTSIDE_DOMAIN);
    }

    #[test]
    fn facet_within_reports_an_opaque_source() {
        assert_rejected(&CHECKED, &FACET_WITHIN_OPAQUE_SOURCE);
    }

    #[test]
    fn facet_within_reports_a_check_over_budget() {
        assert_rejected(&CHECKED, &FACET_WITHIN_OVER_BUDGET);
    }

    #[test]
    fn facet_rescale_rejects_a_source_with_holes() {
        assert_rejected(&CHECKED, &FACET_RESCALE_HOLEY_SOURCE);
    }

    #[test]
    fn facet_within_refutes_a_generic_target_where_instantiated() {
        assert_rejected(&BUILT, &FACET_WITHIN_GENERIC_TARGET);
    }

    #[test]
    fn facet_rescale_rejects_a_generic_target_where_instantiated() {
        assert_rejected(&BUILT, &FACET_RESCALE_GENERIC_TARGET);
    }
}

/// Negative controls of the rejection check: the fixture's case is rejected
/// as expected, and its error outside every case must still fail it.
#[cfg(test)]
mod harness {
    use super::*;

    #[test]
    #[should_panic(expected = "was rejected for another reason")]
    fn a_different_capability_fails_the_rejection() {
        let wrong = Rejection {
            expected: "the trait bound `Raw: Make<Whole, Token>` is not satisfied",
            ..WITHIN_OF_UNDER_CHECKED
        };
        assert_rejected(&CHECKED, &wrong);
    }

    #[test]
    #[should_panic(expected = "error outside every case")]
    fn an_error_outside_every_case_fails_a_rejection() {
        let checked = check(
            &ERROR_OUTSIDE_CASES,
            &rejections(&[&HIDDEN_TUPLE_CONSTRUCTION]),
        );

        assert_rejected(&checked, &HIDDEN_TUPLE_CONSTRUCTION);
    }

    #[test]
    #[should_panic(expected = "error outside every case")]
    fn an_error_in_another_file_fails_a_rejection() {
        let checked = check_error_in_another_file();

        assert_rejected(&checked, &HIDDEN_TUPLE_CONSTRUCTION);
    }
}
