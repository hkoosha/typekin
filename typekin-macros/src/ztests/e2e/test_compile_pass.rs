//! Consumers that only a separate crate can express: another crate using
//! exported literal macros or `Within` sources, `cargo check` alone, and
//! crate-level incomplete features.

use crate::fx_compile_pass::*;
use crate::*;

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
    fn primitive_comparison_infers_beside_a_dependency_wrapper() {
        assert_compiles(&LITERAL, &PRIMITIVE_LEFT_OTHER_CRATE);
    }

    #[test]
    fn const_parameter_types_keep_their_generic_scope() {
        assert_compiles(&DEPENDENT, &CONST_PARAMETER_TYPES);
    }

    #[test]
    fn forbidden_unsafe_code_compiles_with_denied_unsafe() {
        assert_compiles(&LITERAL, &FORBIDDEN_UNSAFE_CONSUMER);
    }

    #[test]
    fn runtime_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_CONST);
    }

    #[test]
    fn runtime_primitives_are_const_with_rt_nightly() {
        assert_compiles(&LITERAL, &RUNTIME_PRIMITIVES_CONST);
    }

    #[test]
    fn runtime_map_is_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_MAP_CONST);
    }

    #[test]
    fn runtime_operators_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_OPS_CONST);
    }

    #[test]
    fn runtime_integer_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_INT_CONST);
    }

    #[test]
    fn runtime_float_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_FLOAT_CONST);
    }

    #[test]
    fn runtime_text_reads_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_TEXT_CONST);
    }

    #[test]
    fn runtime_duration_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_DURATION_CONST);
    }

    #[test]
    fn runtime_bitflag_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_BITFLAG_CONST);
    }

    #[test]
    fn runtime_bytes_and_packed_base_traits_are_const_under_nightly_konst() {
        assert_compiles(&LITERAL, &RUNTIME_BYTES_PACKED_CONST);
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
    fn rt_within_generic_target_proves_only_where_instantiated() {
        assert_compiles(&LITERAL, &RT_WITHIN_GENERIC_UNINSTANTIATED);
    }
}

#[cfg(test)]
mod refine {
    use super::*;

    #[test]
    fn refine_generic_type_proves_only_where_instantiated() {
        assert_compiles(&LITERAL, &REFINE_GENERIC_UNINSTANTIATED);
    }
}

#[cfg(test)]
mod clippy {
    use super::*;

    #[test]
    fn duration_serde_module_passes_clippy() {
        assert_compiles(&CLIPPY, &DURATION_SERDE_MODULE);
    }
}
