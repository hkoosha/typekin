//! Consumers that only a separate crate can express: another crate using
//! exported literal macros or `Within` sources, `cargo check` alone, and
//! crate-level incomplete features.

use crate::fx_compile_fail::FORBIDDEN_ENUM_UNSAFE;
use crate::fx_compile_pass::*;
use crate::*;

#[cfg(test)]
mod unsafe_code {
    use super::*;

    #[test]
    fn forbidden_unsafe_code_compiles_without_the_overlay() {
        assert_compiles(&LITERAL, &SAFE_FAMILIES);
    }

    #[test]
    fn build_switch_overrules_the_overlay() {
        let case = Case {
            name: FORBIDDEN_ENUM_UNSAFE.name,
            source: FORBIDDEN_ENUM_UNSAFE.source,
        };
        assert_compiles(&SWITCH_FORBIDDEN, &case);
    }

    #[test]
    fn required_unsafe_keeps_an_explicit_borrow() {
        let checked = check_with_env(
            &REQUIRED,
            &cases(&[&REQUIRED_BORROW]),
            ALWAYS_UNSAFE,
        );
        assert_compiles(&checked, &REQUIRED_BORROW);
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
    fn default_constness_works_on_stable() {
        assert_compiles(&LITERAL, &STABLE_CONST);
    }
}

#[cfg(test)]
mod nightly_feature {
    use super::*;

    #[test]
    fn facet_traits_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_CONST);
    }

    #[test]
    fn facet_primitives_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_PRIMITIVES_CONST);
    }

    #[test]
    fn facet_map_is_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_MAP_CONST);
    }

    #[test]
    fn facet_operators_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_OPS_CONST);
    }

    #[test]
    fn facet_integer_traits_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_INT_CONST);
    }

    #[test]
    fn facet_float_traits_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_FLOAT_CONST);
    }

    #[test]
    fn facet_text_reads_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_TEXT_CONST);
    }

    #[test]
    fn facet_bitflag_traits_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_BITFLAG_CONST);
    }

    #[test]
    fn facet_packed_base_traits_are_const_with_nightly() {
        assert_compiles(&NIGHTLY, &FACET_PACKED_CONST);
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
