use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    /// The negative control of the whole build at level 0. Operators are
    /// by-value `#[inline(always)]` layers that rustc inlines even
    /// unoptimized, so most of them already match there; `/` and `%` keep
    /// their panic locations apart. `my_i32` and `step` match entirely at
    /// level 0 and rely on this control.
    #[test]
    fn unoptimized_integral_asm_level0() {
        assert_ok(&MY_U32, OptLevel::O0, Expect::DiffAny, U32_OPERATIONS);
    }

    #[test]
    fn optimized_integral_asm_level3() {
        assert_ok(&MY_U32, OptLevel::O3, Expect::Match, U32_OPERATIONS);
    }

    #[test]
    fn optimized_integral_const_arm_level3() {
        assert_ok(
            &MY_U64_CONST,
            OptLevel::O3,
            Expect::Match,
            U64_CONST_OPERATIONS,
        );
    }

    #[test]
    fn optimized_map_asm_level3() {
        assert_ok(&MY_U32, OptLevel::O3, Expect::Match, U32_MAP_OPERATIONS);
    }

    #[test]
    fn optimized_circular_output_asm_level3() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::O3,
            Expect::Match,
            SEQUENCE_OPERATIONS,
        );
    }

    /// `generic circular precedes` is identical at level 0 once jump targets
    /// are compared position-independently (rustc inlines the one
    /// `#[inline(always)]` layer even unoptimized), so the negative control is
    /// per fixture.
    #[test]
    fn unoptimized_generic_sequence_asm_level0() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::O0,
            Expect::DiffAny,
            GENERIC_SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_generic_sequence_asm_level3() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::O3,
            Expect::Match,
            GENERIC_SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_integral_asm_level1() {
        assert_ok(&MY_U32, OptLevel::O1, Expect::Match, U32_OPERATIONS);
    }

    #[test]
    fn optimized_integral_asm_level2() {
        assert_ok(&MY_U32, OptLevel::O2, Expect::Match, U32_OPERATIONS);
    }

    #[test]
    fn optimized_integral_asm_level_s() {
        assert_ok(&MY_U32, OptLevel::Os, Expect::Match, U32_OPERATIONS);
    }

    #[test]
    fn optimized_integral_const_asm_level1() {
        assert_ok(
            &MY_U64_CONST,
            OptLevel::O1,
            Expect::Match,
            U64_CONST_OPERATIONS,
        );
    }

    #[test]
    fn optimized_integral_const_asm_level2() {
        assert_ok(
            &MY_U64_CONST,
            OptLevel::O2,
            Expect::Match,
            U64_CONST_OPERATIONS,
        );
    }

    #[test]
    fn optimized_integral_const_asm_level_s() {
        assert_ok(
            &MY_U64_CONST,
            OptLevel::Os,
            Expect::Match,
            U64_CONST_OPERATIONS,
        );
    }

    #[test]
    fn optimized_map_asm_level1() {
        assert_ok(&MY_U32, OptLevel::O1, Expect::Match, U32_MAP_OPERATIONS);
    }

    #[test]
    fn optimized_map_asm_level2() {
        assert_ok(&MY_U32, OptLevel::O2, Expect::Match, U32_MAP_OPERATIONS);
    }

    #[test]
    fn optimized_map_asm_level_s() {
        assert_ok(&MY_U32, OptLevel::Os, Expect::Match, U32_MAP_OPERATIONS);
    }

    #[test]
    fn optimized_circular_output_asm_level1() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::O1,
            Expect::Match,
            SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_circular_output_asm_level2() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::O2,
            Expect::Match,
            SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_circular_output_asm_level_s() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::Os,
            Expect::Match,
            SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_generic_sequence_asm_level1() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::O1,
            Expect::Match,
            GENERIC_SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_generic_sequence_asm_level2() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::O2,
            Expect::Match,
            GENERIC_SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_generic_sequence_asm_level_s() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::Os,
            Expect::Match,
            GENERIC_SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_i32_asm_level1() {
        assert_ok(&MY_I32, OptLevel::O1, Expect::Match, I32_SIZE_OPERATIONS);
    }

    #[test]
    fn optimized_i32_asm_level2() {
        assert_ok(&MY_I32, OptLevel::O2, Expect::Match, I32_OPERATIONS);
    }

    #[test]
    fn optimized_i32_asm_level3() {
        assert_ok(&MY_I32, OptLevel::O3, Expect::Match, I32_OPERATIONS);
    }

    #[test]
    fn optimized_i32_asm_level_s() {
        assert_ok(&MY_I32, OptLevel::Os, Expect::Match, I32_SIZE_OPERATIONS);
    }

    #[test]
    fn optimized_i32_conversions_not_longer_level2() {
        assert_not_longer(&MY_I32, OptLevel::O2, I32_CONVERSION_OPERATIONS);
    }

    #[test]
    fn optimized_i32_conversions_not_longer_level3() {
        assert_not_longer(&MY_I32, OptLevel::O3, I32_CONVERSION_OPERATIONS);
    }

    #[test]
    fn optimized_step_asm_level1() {
        assert_ok(&STEP, OptLevel::O1, Expect::Match, STEP_OPERATIONS);
    }

    #[test]
    fn optimized_step_asm_level2() {
        assert_ok(&STEP, OptLevel::O2, Expect::Match, STEP_OPERATIONS);
    }

    #[test]
    fn optimized_step_asm_level3() {
        assert_ok(&STEP, OptLevel::O3, Expect::Match, STEP_OPERATIONS);
    }

    #[test]
    fn optimized_step_asm_level_s() {
        assert_ok(&STEP, OptLevel::Os, Expect::Match, STEP_OPERATIONS);
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_integral_asm_level_z() {
        assert_ok(&MY_U32, OptLevel::Oz, Expect::Match, U32_OPERATIONS);
    }

    #[test]
    fn optimized_integral_const_asm_level_z() {
        assert_ok(
            &MY_U64_CONST,
            OptLevel::Oz,
            Expect::Match,
            U64_CONST_OPERATIONS,
        );
    }

    #[test]
    fn optimized_map_asm_level_z() {
        assert_ok(&MY_U32, OptLevel::Oz, Expect::Match, U32_MAP_OPERATIONS);
    }

    #[test]
    fn optimized_circular_output_asm_level_z() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::Oz,
            Expect::Match,
            SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_generic_sequence_asm_level_z() {
        assert_ok(
            &MY_SEQUENCE,
            OptLevel::Oz,
            Expect::Match,
            GENERIC_SEQUENCE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_i32_asm_level_z() {
        assert_ok(&MY_I32, OptLevel::Oz, Expect::Match, I32_SIZE_OPERATIONS);
    }

    #[test]
    fn optimized_step_asm_level_z() {
        assert_ok(&STEP, OptLevel::Oz, Expect::Match, STEP_OPERATIONS);
    }
}
