use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unoptimized_facet_asm_level0() {
        assert_ok(
            &FACET_INT,
            OptLevel::O0,
            Expect::DiffAny,
            FACET_INT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_asm_level1() {
        assert_ok(
            &FACET_INT,
            OptLevel::O1,
            Expect::Match,
            FACET_INT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_asm_level2() {
        assert_ok(
            &FACET_INT,
            OptLevel::O2,
            Expect::Match,
            FACET_INT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_asm_level3() {
        assert_ok(
            &FACET_INT,
            OptLevel::O3,
            Expect::Match,
            FACET_INT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_asm_level_s() {
        assert_ok(
            &FACET_INT,
            OptLevel::Os,
            Expect::Match,
            FACET_INT_OPERATIONS,
        );
    }

    #[test]
    fn unoptimized_rescale_asm_level0() {
        assert_ok(
            &FACET_INT,
            OptLevel::O0,
            Expect::DiffAny,
            RESCALE_OPERATIONS,
        );
    }

    // The enum target's clamp compares more bits than the hand-written one.
    #[test]
    fn optimized_rescale_asm_level1() {
        assert_not_longer(&FACET_INT, OptLevel::O1, RESCALE_OPERATIONS);
    }

    // On x86-64, different inlining orders have made LLVM schedule the
    // quotient differently between modes (one more `mov`).
    #[test]
    fn optimized_rescale_asm_level2() {
        assert_not_longer(&FACET_INT, OptLevel::O2, RESCALE_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_asm_level3() {
        assert_not_longer(&FACET_INT, OptLevel::O3, RESCALE_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_asm_level_s() {
        assert_ok(&FACET_INT, OptLevel::Os, Expect::Match, RESCALE_OPERATIONS);
    }

    #[test]
    fn optimized_rescale_clamp_is_free_asm_level3() {
        assert_ok(
            &FACET_INT,
            OptLevel::O3,
            Expect::Match,
            RESCALE_CLAMP_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_clamp_is_free_asm_level_s() {
        assert_ok(
            &FACET_INT,
            OptLevel::Os,
            Expect::Match,
            RESCALE_CLAMP_OPERATIONS,
        );
    }

    #[test]
    fn unoptimized_rescale_written_asm_level0() {
        assert_ok(
            &FACET_INT,
            OptLevel::O0,
            Expect::DiffAny,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_written_asm_level1() {
        assert_ok(
            &FACET_INT,
            OptLevel::O1,
            Expect::Match,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_written_asm_level2() {
        assert_ok(
            &FACET_INT,
            OptLevel::O2,
            Expect::Match,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_written_asm_level3() {
        assert_ok(
            &FACET_INT,
            OptLevel::O3,
            Expect::Match,
            RESCALE_WRITTEN_OPERATIONS,
        );
    }

    // The same instructions in another order and other registers: LLVM
    // schedules the map's inlined layers differently from the flat code.
    #[test]
    fn optimized_rescale_written_asm_level_s() {
        assert_not_longer(&FACET_INT, OptLevel::Os, RESCALE_WRITTEN_OPERATIONS);
    }

    #[test]
    fn unoptimized_facet_kinds_asm_level0() {
        assert_ok(
            &FACET_KINDS,
            OptLevel::O0,
            Expect::DiffAny,
            FACET_KINDS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_kinds_asm_level1() {
        assert_ok(
            &FACET_KINDS,
            OptLevel::O1,
            Expect::Match,
            FACET_KINDS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_kinds_asm_level2() {
        assert_ok(
            &FACET_KINDS,
            OptLevel::O2,
            Expect::Match,
            FACET_KINDS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_kinds_asm_level3() {
        assert_ok(
            &FACET_KINDS,
            OptLevel::O3,
            Expect::Match,
            FACET_KINDS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_kinds_asm_level_s() {
        assert_ok(
            &FACET_KINDS,
            OptLevel::Os,
            Expect::Match,
            FACET_KINDS_OPERATIONS,
        );
    }

    #[test]
    fn unoptimized_facet_ops_asm_level0() {
        assert_ok(
            &FACET_OPS,
            OptLevel::O0,
            Expect::DiffAny,
            FACET_OPS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_asm_level1() {
        assert_ok(
            &FACET_OPS,
            OptLevel::O1,
            Expect::Match,
            FACET_OPS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_asm_level2() {
        assert_ok(
            &FACET_OPS,
            OptLevel::O2,
            Expect::Match,
            FACET_OPS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_asm_level3() {
        assert_ok(
            &FACET_OPS,
            OptLevel::O3,
            Expect::Match,
            FACET_OPS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_asm_level_s() {
        assert_ok(
            &FACET_OPS,
            OptLevel::Os,
            Expect::Match,
            FACET_OPS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_reported_asm_level1() {
        assert_ok(
            &FACET_OPS,
            OptLevel::O1,
            Expect::Match,
            FACET_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_reported_asm_level2() {
        assert_not_longer(
            &FACET_OPS,
            OptLevel::O2,
            FACET_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_reported_asm_level3() {
        assert_not_longer(
            &FACET_OPS,
            OptLevel::O3,
            FACET_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_reported_asm_level_s() {
        assert_ok(
            &FACET_OPS,
            OptLevel::Os,
            Expect::Match,
            FACET_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_selected_asm_level1() {
        assert_not_longer(
            &FACET_OPS,
            OptLevel::O1,
            FACET_OPS_SELECTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_selected_asm_level2() {
        assert_not_longer(
            &FACET_OPS,
            OptLevel::O2,
            FACET_OPS_SELECTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_selected_asm_level3() {
        assert_not_longer(
            &FACET_OPS,
            OptLevel::O3,
            FACET_OPS_SELECTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_selected_asm_level_s() {
        assert_not_longer(
            &FACET_OPS,
            OptLevel::Os,
            FACET_OPS_SELECTED_OPERATIONS,
        );
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_facet_asm_level_z() {
        assert_ok(
            &FACET_INT,
            OptLevel::Oz,
            Expect::Match,
            FACET_INT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_rescale_asm_level_z() {
        assert_ok(&FACET_INT, OptLevel::Oz, Expect::Match, RESCALE_OPERATIONS);
    }

    // As at opt-level s.
    #[test]
    fn optimized_rescale_written_asm_level_z() {
        assert_not_longer(&FACET_INT, OptLevel::Oz, RESCALE_WRITTEN_OPERATIONS);
    }

    #[test]
    fn optimized_facet_kinds_asm_level_z() {
        assert_ok(
            &FACET_KINDS,
            OptLevel::Oz,
            Expect::Match,
            FACET_KINDS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_asm_level_z() {
        assert_ok(
            &FACET_OPS,
            OptLevel::Oz,
            Expect::Match,
            FACET_OPS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_reported_asm_level_z() {
        assert_ok(
            &FACET_OPS,
            OptLevel::Oz,
            Expect::Match,
            FACET_OPS_REPORTED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_facet_ops_selected_asm_level_z() {
        assert_not_longer(
            &FACET_OPS,
            OptLevel::Oz,
            FACET_OPS_SELECTED_OPERATIONS,
        );
    }
}
