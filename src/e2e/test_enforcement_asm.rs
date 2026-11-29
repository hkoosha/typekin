use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unoptimized_enforcement_asm_level0() {
        assert_ok(
            &ENFORCEMENT,
            OptLevel::O0,
            Expect::DiffAny,
            ENFORCEMENT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_enforcement_asm_level1() {
        assert_ok(
            &ENFORCEMENT,
            OptLevel::O1,
            Expect::Match,
            ENFORCEMENT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_enforcement_asm_level2() {
        assert_ok(
            &ENFORCEMENT,
            OptLevel::O2,
            Expect::Match,
            ENFORCEMENT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_enforcement_asm_level3() {
        assert_ok(
            &ENFORCEMENT,
            OptLevel::O3,
            Expect::Match,
            ENFORCEMENT_OPERATIONS,
        );
    }

    #[test]
    fn optimized_enforcement_asm_level_s() {
        assert_ok(
            &ENFORCEMENT,
            OptLevel::Os,
            Expect::Match,
            ENFORCEMENT_OPERATIONS,
        );
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_enforcement_asm_level_z() {
        assert_ok(
            &ENFORCEMENT,
            OptLevel::Oz,
            Expect::Match,
            ENFORCEMENT_OPERATIONS,
        );
    }
}
