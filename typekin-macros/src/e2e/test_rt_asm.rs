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
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_rt_asm_level_z() {
        assert_ok(&RT_INT, OptLevel::Oz, Expect::Match, RT_INT_OPERATIONS);
    }

    #[test]
    fn optimized_rt_kinds_asm_level_z() {
        assert_ok(&RT_KINDS, OptLevel::Oz, Expect::Match, RT_KINDS_OPERATIONS);
    }
}
