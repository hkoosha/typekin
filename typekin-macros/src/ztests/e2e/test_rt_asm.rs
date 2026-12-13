use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unoptimized_rt_asm_level0() {
        assert_ok(&RT_INT, OptLevel::O0, Expect::DiffAny, RT_INT_OPERATIONS);
    }

    #[test]
    fn optimized_rt_asm_level1() {
        assert_ok(&RT_INT, OptLevel::O1, Expect::Match, RT_INT_OPERATIONS);
    }

    #[test]
    fn optimized_rt_asm_level2() {
        assert_ok(&RT_INT, OptLevel::O2, Expect::Match, RT_INT_OPERATIONS);
    }

    #[test]
    fn optimized_rt_asm_level3() {
        assert_ok(&RT_INT, OptLevel::O3, Expect::Match, RT_INT_OPERATIONS);
    }

    #[test]
    fn optimized_rt_asm_level_s() {
        assert_ok(&RT_INT, OptLevel::Os, Expect::Match, RT_INT_OPERATIONS);
    }

    #[test]
    fn unoptimized_rescale_asm_level0() {
        assert_ok(&RT_INT, OptLevel::O0, Expect::DiffAny, RESCALE_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_asm_level1() {
        assert_ok(&RT_INT, OptLevel::O1, Expect::Match, RESCALE_OPERATIONS);
    }

    // On x86-64, LLVM schedules the inline copy's quotient differently from
    // the runtime's (one more `mov`), as their inlining order differs.
    #[test]
    fn optimized_rescale_asm_level2() {
        assert_not_longer(&RT_INT, OptLevel::O2, RESCALE_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_asm_level3() {
        assert_not_longer(&RT_INT, OptLevel::O3, RESCALE_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_asm_level_s() {
        assert_ok(&RT_INT, OptLevel::Os, Expect::Match, RESCALE_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_unclamped_asm_level3() {
        assert_ok(
            &RT_INT,
            OptLevel::O3,
            Expect::DiffEach,
            RESCALE_UNCLAMPED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_unclamped_asm_level_s() {
        assert_ok(
            &RT_INT,
            OptLevel::Os,
            Expect::DiffEach,
            RESCALE_UNCLAMPED_OPERATIONS,
        );
    }

    #[test]
    fn unoptimized_rescale_written_asm_level0() {
        assert_ok(
            &RT_INT,
            OptLevel::O0,
            Expect::DiffAny,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_written_asm_level1() {
        assert_ok(
            &RT_INT,
            OptLevel::O1,
            Expect::Match,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_written_asm_level2() {
        assert_ok(
            &RT_INT,
            OptLevel::O2,
            Expect::Match,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_written_asm_level3() {
        assert_ok(
            &RT_INT,
            OptLevel::O3,
            Expect::Match,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    // The same instructions in another order and other registers: LLVM
    // schedules the map's inlined layers differently from the flat code.
    #[test]
    fn optimized_rescale_written_asm_level_s() {
        assert_not_longer(&RT_INT, OptLevel::Os, RESCALE_WRITTEN_OPERATIONS);
    }

    #[test]
    fn unoptimized_rt_kinds_asm_level0() {
        assert_ok(
            &RT_KINDS,
            OptLevel::O0,
            Expect::DiffAny,
            RT_KINDS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rt_kinds_asm_level1() {
        assert_ok(&RT_KINDS, OptLevel::O1, Expect::Match, RT_KINDS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_kinds_asm_level2() {
        assert_ok(&RT_KINDS, OptLevel::O2, Expect::Match, RT_KINDS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_kinds_asm_level3() {
        assert_ok(&RT_KINDS, OptLevel::O3, Expect::Match, RT_KINDS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_kinds_asm_level_s() {
        assert_ok(&RT_KINDS, OptLevel::Os, Expect::Match, RT_KINDS_OPERATIONS);
    }

    #[test]
    fn unoptimized_rt_ops_asm_level0() {
        assert_ok(&RT_OPS, OptLevel::O0, Expect::DiffAny, RT_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_asm_level1() {
        assert_ok(&RT_OPS, OptLevel::O1, Expect::Match, RT_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_asm_level2() {
        assert_ok(&RT_OPS, OptLevel::O2, Expect::Match, RT_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_asm_level3() {
        assert_ok(&RT_OPS, OptLevel::O3, Expect::Match, RT_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_asm_level_s() {
        assert_ok(&RT_OPS, OptLevel::Os, Expect::Match, RT_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_reported_asm_level1() {
        assert_ok(
            &RT_OPS,
            OptLevel::O1,
            Expect::Match,
            RT_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rt_ops_reported_asm_level2() {
        assert_not_longer(&RT_OPS, OptLevel::O2, RT_OPS_REPORTED_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_reported_asm_level3() {
        assert_not_longer(&RT_OPS, OptLevel::O3, RT_OPS_REPORTED_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_reported_asm_level_s() {
        assert_ok(
            &RT_OPS,
            OptLevel::Os,
            Expect::Match,
            RT_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rt_ops_selected_asm_level1() {
        assert_not_longer(&RT_OPS, OptLevel::O1, RT_OPS_SELECTED_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_selected_asm_level2() {
        assert_not_longer(&RT_OPS, OptLevel::O2, RT_OPS_SELECTED_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_selected_asm_level3() {
        assert_not_longer(&RT_OPS, OptLevel::O3, RT_OPS_SELECTED_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_selected_asm_level_s() {
        assert_not_longer(&RT_OPS, OptLevel::Os, RT_OPS_SELECTED_OPERATIONS);
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_rt_asm_level_z() {
        assert_ok(&RT_INT, OptLevel::Oz, Expect::Match, RT_INT_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_asm_level_z() {
        assert_ok(&RT_INT, OptLevel::Oz, Expect::Match, RESCALE_OPERATIONS);
    }

    // As at opt-level s.
    #[test]
    fn optimized_rescale_written_asm_level_z() {
        assert_not_longer(&RT_INT, OptLevel::Oz, RESCALE_WRITTEN_OPERATIONS);
    }

    #[test]
    fn optimized_rt_kinds_asm_level_z() {
        assert_ok(&RT_KINDS, OptLevel::Oz, Expect::Match, RT_KINDS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_asm_level_z() {
        assert_ok(&RT_OPS, OptLevel::Oz, Expect::Match, RT_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_rt_ops_reported_asm_level_z() {
        assert_ok(
            &RT_OPS,
            OptLevel::Oz,
            Expect::Match,
            RT_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rt_ops_selected_asm_level_z() {
        assert_not_longer(&RT_OPS, OptLevel::Oz, RT_OPS_SELECTED_OPERATIONS);
    }
}
