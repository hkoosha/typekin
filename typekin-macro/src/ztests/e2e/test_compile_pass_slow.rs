//! Consumers that only a separate crate can express: another crate using
//! exported literal macros or `Within` sources, `cargo check` alone, and
//! crate-level incomplete features.

use crate::fx_compile_pass::*;
use crate::*;

#[cfg(test)]
mod unsafe_code {
    use super::*;

    #[test]
    fn package_lint_applies_to_every_family() {
        assert_compiles(&LINTS, &LOCAL_LINT);
    }

    #[test]
    fn member_inherits_workspace_lint() {
        assert_compiles(&LINTS, &INHERITED_LINT);
    }

    #[test]
    fn warn_also_defaults_to_deny() {
        assert_compiles(&WARNINGS, &WARN_DEFAULT);
    }

    #[test]
    fn explicit_allow_overrides_the_manifest_default() {
        assert_compiles(&WARNINGS, &EXPLICIT_ALLOW);
    }

    #[test]
    fn allow_lint_opts_in_every_family() {
        assert_compiles(&ALLOWED, &ALLOW_DEFAULT);
    }

    #[test]
    fn explicit_deny_overrides_the_manifest_default() {
        assert_compiles(&ALLOWED, &EXPLICIT_DENY);
    }

    #[test]
    fn build_switch_overrides_explicit_allow() {
        assert_compiles(&SWITCH_ON, &SWITCH_ALLOW);
    }

    #[test]
    fn build_switch_removes_unsafe_borrows_in_dependencies() {
        assert_compiles(&SWITCH_ON, &SWITCH_DEPENDENCY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_literal_is_usable_from_another_crate() {
        assert_compiles(&LITERAL, &PUBLIC_LITERAL);
    }

    #[test]
    fn lit_path_exports_under_its_module_path() {
        assert_compiles(&LITERAL, &PATH_LITERAL_EXPORT);
    }

    #[test]
    fn primitive_comparison_infers_beside_a_dependency_type() {
        assert_compiles(&LITERAL, &PRIMITIVE_LEFT_OTHER_CRATE);
    }

    #[test]
    fn dependency_operators_coexist_with_a_local_operand() {
        assert_compiles(&LITERAL, &LOCAL_FACET_OPERAND);
    }

    #[test]
    fn const_parameter_types_keep_their_generic_scope() {
        assert_compiles(&DEPENDENT, &CONST_PARAMETER_TYPES);
    }

    #[test]
    fn forbidden_unsafe_code_compiles_by_default() {
        assert_compiles(&LITERAL, &SAFE_BY_DEFAULT);
    }

    #[test]
    fn facet_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_CONST);
    }

    #[test]
    fn facet_primitives_are_const_with_facet_nightly() {
        assert_compiles(&LITERAL, &FACET_PRIMITIVES_CONST);
    }

    #[test]
    fn facet_map_is_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_MAP_CONST);
    }

    #[test]
    fn facet_operators_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_OPS_CONST);
    }

    #[test]
    fn facet_integer_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_INT_CONST);
    }

    #[test]
    fn facet_float_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_FLOAT_CONST);
    }

    #[test]
    fn facet_text_reads_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_TEXT_CONST);
    }

    #[test]
    fn facet_bitflag_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_BITFLAG_CONST);
    }

    #[test]
    fn facet_packed_base_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &FACET_PACKED_CONST);
    }
}

#[cfg(test)]
mod within {
    use super::*;

    #[test]
    fn within_accepts_a_source_from_another_crate() {
        assert_compiles(&LITERAL, &WITHIN_OTHER_CRATE_SOURCE);
    }

    #[test]
    fn within_generic_target_proves_only_where_instantiated() {
        assert_compiles(&LITERAL, &WITHIN_GENERIC_UNINSTANTIATED);
    }

    #[test]
    fn facet_within_generic_target_proves_only_where_instantiated() {
        assert_compiles(&LITERAL, &FACET_WITHIN_GENERIC_UNINSTANTIATED);
    }
}
