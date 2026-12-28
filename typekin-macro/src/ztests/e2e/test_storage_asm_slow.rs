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
    fn denied_unsafe_keeps_checks_level2() {
        assert_ok(
            &STORAGE,
            OptLevel::O2,
            Expect::DiffEach,
            STORAGE_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn unsafe_forms_are_not_longer_level1() {
        assert_not_longer(&STORAGE, OptLevel::O1, STORAGE_DEFAULT_OPERATIONS);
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
        assert_not_longer(&STORAGE, OptLevel::O2, STORAGE_DEFAULT_OPERATIONS);
    }

    #[test]
    fn unsafe_forms_are_not_longer_level3() {
        assert_not_longer(&STORAGE, OptLevel::O3, STORAGE_DEFAULT_OPERATIONS);
    }

    #[test]
    fn unsafe_forms_are_not_longer_level_s() {
        assert_not_longer(&STORAGE, OptLevel::Os, STORAGE_DEFAULT_OPERATIONS);
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level1() {
        assert_ok(
            &STORAGE,
            OptLevel::O1,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level2() {
        assert_ok(
            &STORAGE,
            OptLevel::O2,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level3() {
        assert_ok(
            &STORAGE,
            OptLevel::O3,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level_s() {
        assert_ok(
            &STORAGE,
            OptLevel::Os,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn unoptimized_pattern_storage_asm_level0() {
        assert_ok(
            &STORAGE,
            OptLevel::O0,
            Expect::DiffAny,
            STORAGE_PATTERN_OPERATIONS,
        );
    }

    #[test]
    fn pattern_storage_is_not_longer_than_assumptions_level1() {
        assert_not_longer(&STORAGE, OptLevel::O1, STORAGE_PATTERN_OPERATIONS);
    }

    #[test]
    fn optimized_pattern_storage_asm_level2() {
        assert_ok(
            &STORAGE,
            OptLevel::O2,
            Expect::Match,
            STORAGE_PATTERN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_pattern_storage_asm_level3() {
        assert_ok(
            &STORAGE,
            OptLevel::O3,
            Expect::Match,
            STORAGE_PATTERN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_pattern_storage_asm_level_s() {
        assert_ok(
            &STORAGE,
            OptLevel::Os,
            Expect::Match,
            STORAGE_PATTERN_OPERATIONS,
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
        assert_not_longer(&STORAGE, OptLevel::Oz, STORAGE_DEFAULT_OPERATIONS);
    }

    #[test]
    fn safe_enum_construction_keeps_a_table_level_z() {
        assert_ok(
            &STORAGE,
            OptLevel::Oz,
            Expect::DiffEach,
            STORAGE_MATCH_OPERATIONS,
        );
    }

    #[test]
    fn optimized_pattern_storage_asm_level_z() {
        assert_ok(
            &STORAGE,
            OptLevel::Oz,
            Expect::Match,
            STORAGE_PATTERN_OPERATIONS,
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
