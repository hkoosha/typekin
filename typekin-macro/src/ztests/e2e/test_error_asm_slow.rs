use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unoptimized_error_asm_level0() {
        assert_ok(&ERROR, OptLevel::O0, Expect::DiffAny, ERROR_OPERATIONS);
    }

    #[test]
    fn optimized_error_asm_level1() {
        assert_ok(&ERROR, OptLevel::O1, Expect::Match, ERROR_OPERATIONS);
    }

    #[test]
    fn optimized_error_asm_level2() {
        assert_ok(&ERROR, OptLevel::O2, Expect::Match, ERROR_OPERATIONS);
    }

    #[test]
    fn optimized_error_asm_level3() {
        assert_ok(&ERROR, OptLevel::O3, Expect::Match, ERROR_OPERATIONS);
    }

    #[test]
    fn optimized_error_asm_level_s() {
        assert_ok(&ERROR, OptLevel::Os, Expect::Match, ERROR_OPERATIONS);
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_error_asm_level_z() {
        assert_ok(&ERROR, OptLevel::Oz, Expect::Match, ERROR_OPERATIONS);
    }
}
