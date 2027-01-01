use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unoptimized_storage_asm_level0() {
        assert_ok(&STORAGE, OptLevel::O0, Expect::DiffAny, STORAGE_OPERATIONS);
    }

    #[test]
    fn optimized_storage_asm_level1() {
        assert_ok(&STORAGE, OptLevel::O1, Expect::Match, STORAGE_OPERATIONS);
    }

    #[test]
    fn optimized_storage_asm_level2() {
        assert_ok(&STORAGE, OptLevel::O2, Expect::Match, STORAGE_OPERATIONS);
    }

    #[test]
    fn optimized_storage_asm_level3() {
        assert_ok(&STORAGE, OptLevel::O3, Expect::Match, STORAGE_OPERATIONS);
    }

    #[test]
    fn optimized_storage_asm_level_s() {
        assert_ok(&STORAGE, OptLevel::Os, Expect::Match, STORAGE_OPERATIONS);
    }

    #[test]
    fn safe_code_keeps_checks_level2() {
        assert_ok(
            &STORAGE_SAFE,
            OptLevel::O2,
            Expect::DiffEach,
            STORAGE_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn unsafe_forms_are_not_longer_level1() {
        assert_unsafe_not_longer(
            &STORAGE,
            &STORAGE_SAFE,
            OptLevel::O1,
            STORAGE_UNSAFE_PROBES,
        );
    }

    #[test]
    fn proven_int_sums_state_no_wrap_level1() {
        assert_ok(
            &STORAGE,
            OptLevel::O1,
            Expect::DiffEach,
            STORAGE_NO_WRAP_OPERATIONS,
        );
    }

    #[test]
    fn unsafe_forms_are_not_longer_level2() {
        assert_unsafe_not_longer(
            &STORAGE,
            &STORAGE_SAFE,
            OptLevel::O2,
            STORAGE_UNSAFE_PROBES,
        );
    }

    #[test]
    fn unsafe_forms_are_not_longer_level3() {
        assert_unsafe_not_longer(
            &STORAGE,
            &STORAGE_SAFE,
            OptLevel::O3,
            STORAGE_UNSAFE_PROBES,
        );
    }

    #[test]
    fn unsafe_forms_are_not_longer_level_s() {
        assert_unsafe_not_longer(
            &STORAGE,
            &STORAGE_SAFE,
            OptLevel::Os,
            STORAGE_UNSAFE_PROBES,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level1() {
        assert_ok(
            &STORAGE_SAFE,
            OptLevel::O1,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level2() {
        assert_ok(
            &STORAGE_SAFE,
            OptLevel::O2,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level3() {
        assert_ok(
            &STORAGE_SAFE,
            OptLevel::O3,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level_s() {
        assert_ok(
            &STORAGE_SAFE,
            OptLevel::Os,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn unoptimized_pattern_storage_asm_level0() {
        assert_ok(
            &PATTERN_STORAGE,
            OptLevel::O0,
            Expect::DiffAny,
            PATTERN_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn pattern_storage_is_not_longer_than_assumptions_level1() {
        assert_not_longer(
            &PATTERN_STORAGE,
            OptLevel::O1,
            PATTERN_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_pattern_storage_asm_level2() {
        assert_ok(
            &PATTERN_STORAGE,
            OptLevel::O2,
            Expect::Match,
            PATTERN_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_pattern_storage_asm_level3() {
        assert_ok(
            &PATTERN_STORAGE,
            OptLevel::O3,
            Expect::Match,
            PATTERN_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_pattern_storage_asm_level_s() {
        assert_ok(
            &PATTERN_STORAGE,
            OptLevel::Os,
            Expect::Match,
            PATTERN_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn unoptimized_narrow_storage_asm_level0() {
        assert_ok(
            &STORAGE,
            OptLevel::O0,
            Expect::DiffAny,
            STORAGE_NARROW_OPERATIONS,
        );
    }

    #[test]
    fn narrow_storage_is_not_longer_than_assumptions_level1() {
        assert_not_longer(&STORAGE, OptLevel::O1, STORAGE_NARROW_OPERATIONS);
    }

    #[test]
    fn optimized_narrow_storage_asm_level2() {
        assert_ok(
            &STORAGE,
            OptLevel::O2,
            Expect::Match,
            STORAGE_NARROW_OPERATIONS,
        );
    }

    #[test]
    fn optimized_narrow_storage_asm_level3() {
        assert_ok(
            &STORAGE,
            OptLevel::O3,
            Expect::Match,
            STORAGE_NARROW_OPERATIONS,
        );
    }

    #[test]
    fn optimized_narrow_storage_asm_level_s() {
        assert_ok(
            &STORAGE,
            OptLevel::Os,
            Expect::Match,
            STORAGE_NARROW_OPERATIONS,
        );
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_storage_asm_level_z() {
        assert_ok(&STORAGE, OptLevel::Oz, Expect::Match, STORAGE_OPERATIONS);
    }

    #[test]
    fn unsafe_forms_are_not_longer_level_z() {
        assert_unsafe_not_longer(
            &STORAGE,
            &STORAGE_SAFE,
            OptLevel::Oz,
            STORAGE_UNSAFE_PROBES,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level_z() {
        assert_ok(
            &STORAGE_SAFE,
            OptLevel::Oz,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn optimized_pattern_storage_asm_level_z() {
        assert_ok(
            &PATTERN_STORAGE,
            OptLevel::Oz,
            Expect::Match,
            PATTERN_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_narrow_storage_asm_level_z() {
        assert_ok(
            &STORAGE,
            OptLevel::Oz,
            Expect::Match,
            STORAGE_NARROW_OPERATIONS,
        );
    }
}
