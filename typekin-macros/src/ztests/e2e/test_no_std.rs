use crate::fx_no_std::*;
use crate::*;

#[cfg(test)]
mod core_only {
    use super::*;
    #[test]
    fn inline_proofs_need_no_runtime() {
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
        assert!(!output.contains("typekin::rt::"));
        assert!(!output.contains("typekin_rt::"));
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
        assert_compiles(&CORE_CHECKED, &NIGHTLY_MATH_FLOAT);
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
    fn runtime_text_traits_compile_for_a_no_std_alloc_consumer() {
        assert_compiles(&ALLOC_CHECKED, &RUNTIME_TEXT);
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
    fn runtime_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &RUNTIME);
    }

    #[test]
    fn runtime_primitives_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &RUNTIME_PRIMITIVES);
    }

    #[test]
    fn runtime_integer_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &RUNTIME_INT);
    }

    #[test]
    fn runtime_float_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &RUNTIME_FLOAT);
    }

    #[test]
    fn runtime_bitflag_traits_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &RUNTIME_BITFLAG);
    }

    #[test]
    fn runtime_serde_helpers_compile_in_no_std_on_stable() {
        assert_compiles(&STABLE_CHECKED, &RUNTIME_SERDE);
    }
}
