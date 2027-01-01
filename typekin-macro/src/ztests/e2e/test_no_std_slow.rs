use crate::fx_no_std::*;
use crate::*;

#[cfg(test)]
mod core_only {
    use super::*;
    #[test]
    fn inline_proofs_need_no_facet() {
        let dir = inline_crate();
        let mut check = fixture_cargo();
        check.current_dir(&dir).args([
            "+stable",
            "check",
            "--offline",
        ]);
        exe("stable inline consumer", check);

        let mut expand = fixture_cargo();
        expand.current_dir(&dir).arg(nightly_toolchain()).args([
            "rustc",
            "--offline",
            "--quiet",
            "--",
            "-Zunpretty=expanded",
        ]);
        let output = exe("inline expansion", expand);
        assert!(!output.contains("typekin::facet::"));
        assert!(!output.contains("typekin_facet::"));
    }

    #[test]
    fn integral_compiles_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &INTEGRAL);
    }

    #[test]
    fn bitflag_compiles_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &BITFLAG);
    }

    #[test]
    fn float_compiles_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &FLOAT);
    }

    #[test]
    fn validated_float_compiles_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &VALIDATED_FLOAT);
    }

    #[test]
    fn float_point_compiles_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &FLOAT_POINT);
    }

    #[test]
    fn nightly_math_float_compiles_for_a_no_std_consumer() {
        assert_compiles(&CORE_NIGHTLY_CHECKED, &NIGHTLY_MATH_FLOAT);
    }

    #[test]
    fn error_types_compile_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &ERROR_TYPES);
    }

    #[test]
    fn rescale_and_clamping_compile_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &RESCALE_AND_CLAMPING);
    }

    #[test]
    fn static_text_compiles_for_a_no_std_consumer() {
        assert_compiles(&CORE_CHECKED, &STATIC_TEXT);
    }
}

#[cfg(test)]
mod with_alloc {
    use super::*;

    #[test]
    fn text_compiles_for_a_no_std_alloc_consumer() {
        assert_compiles(&ALLOC_CHECKED, &TEXT);
    }

    #[test]
    fn text_error_compiles_for_a_no_std_alloc_consumer() {
        assert_compiles(&ALLOC_CHECKED, &TEXT_ERROR);
    }

    #[test]
    fn text_constraints_compile_for_a_no_std_alloc_consumer() {
        assert_compiles(&ALLOC_CHECKED, &TEXT_CONSTRAINTS);
    }

    #[test]
    fn facet_text_traits_compile_for_a_no_std_alloc_consumer() {
        assert_compiles(&ALLOC_CHECKED, &FACET_TEXT);
    }

    #[test]
    fn text_owners_compile_for_a_no_std_alloc_consumer() {
        assert_compiles(&ALLOC_CHECKED, &TEXT_OWNERS);
    }
}

#[cfg(test)]
mod with_alloc_and_serde {
    use super::*;

    #[test]
    fn serde_compiles_for_a_no_std_alloc_consumer() {
        assert_compiles(&SERDE_CHECKED, &SERDE_TYPES);
    }
}

#[cfg(test)]
mod without_alloc_and_serde_and_stable {
    use super::*;

    #[test]
    fn generic_integrals_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &GENERIC);
    }

    #[test]
    fn facet_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &FACET);
    }

    #[test]
    fn facet_primitives_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &FACET_PRIMITIVES);
    }

    #[test]
    fn facet_integer_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &crate::fx_no_std::FACET_INT);
    }

    #[test]
    fn facet_float_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &FACET_FLOAT);
    }

    #[test]
    fn facet_bitflag_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &FACET_BITFLAG);
    }

    #[test]
    fn facet_serde_helpers_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &FACET_SERDE);
    }
}
