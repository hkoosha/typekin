use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unoptimized_flag_ops_asm_level0() {
        assert_ok(
            &FLAG_OPS,
            OptLevel::O0,
            Expect::DiffAny,
            FLAG_OPS_OPERATIONS,
        );
    }

    #[test]
    fn optimized_flag_ops_asm_level1() {
        assert_ok(&FLAG_OPS, OptLevel::O1, Expect::Match, FLAG_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_flag_ops_asm_level2() {
        assert_ok(&FLAG_OPS, OptLevel::O2, Expect::Match, FLAG_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_flag_ops_asm_level3() {
        assert_ok(&FLAG_OPS, OptLevel::O3, Expect::Match, FLAG_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_flag_ops_asm_level_s() {
        assert_ok(&FLAG_OPS, OptLevel::Os, Expect::Match, FLAG_OPS_OPERATIONS);
    }

    #[test]
    fn optimized_flag_ops_control_asm_level1() {
        assert_ok(
            &FLAG_OPS,
            OptLevel::O1,
            Expect::DiffEach,
            FLAG_OPS_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn optimized_flag_ops_control_asm_level2() {
        assert_ok(
            &FLAG_OPS,
            OptLevel::O2,
            Expect::DiffEach,
            FLAG_OPS_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn optimized_flag_ops_control_asm_level3() {
        assert_ok(
            &FLAG_OPS,
            OptLevel::O3,
            Expect::DiffEach,
            FLAG_OPS_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn optimized_flag_ops_control_asm_level_s() {
        assert_ok(
            &FLAG_OPS,
            OptLevel::Os,
            Expect::DiffEach,
            FLAG_OPS_CONTROL_OPERATIONS,
        );
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_flag_ops_asm_level_z() {
        assert_ok(&FLAG_OPS, OptLevel::Oz, Expect::Match, FLAG_OPS_OPERATIONS);
    }
}
