use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    /// Identical even unoptimized: the one inline layer vanishes at level 0.
    /// `domain_knowledge_changes_the_code_level2` is the control.
    #[test]
    fn unoptimized_saturating_asm_level0() {
        assert_ok(
            &SATURATING_SAFE,
            OptLevel::O0,
            Expect::Match,
            SATURATING_OPERATIONS,
        );
        assert_ok(
            &SATURATING,
            OptLevel::O0,
            Expect::Match,
            SATURATING_STORAGE_OPERATIONS,
        );
    }

    /// Handwritten code that doesn't assume the domain differs from typekin's,
    /// whose storage tells LLVM the domain.
    #[test]
    fn domain_knowledge_changes_the_code_level2() {
        assert_ok(
            &SATURATING,
            OptLevel::O2,
            Expect::DiffAny,
            SATURATING_OPERATIONS,
        );
    }

    #[test]
    fn optimized_saturating_asm_level1() {
        assert_ok(
            &SATURATING_SAFE,
            OptLevel::O1,
            Expect::Match,
            SATURATING_OPERATIONS,
        );
        assert_ok(
            &SATURATING,
            OptLevel::O1,
            Expect::Match,
            SATURATING_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_saturating_asm_level2() {
        assert_ok(
            &SATURATING_SAFE,
            OptLevel::O2,
            Expect::Match,
            SATURATING_OPERATIONS,
        );
        assert_ok(
            &SATURATING,
            OptLevel::O2,
            Expect::Match,
            SATURATING_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_saturating_asm_level3() {
        assert_ok(
            &SATURATING_SAFE,
            OptLevel::O3,
            Expect::Match,
            SATURATING_OPERATIONS,
        );
        assert_ok(
            &SATURATING,
            OptLevel::O3,
            Expect::Match,
            SATURATING_STORAGE_OPERATIONS,
        );
    }

    #[test]
    fn optimized_saturating_asm_level_s() {
        assert_ok(
            &SATURATING_SAFE,
            OptLevel::Os,
            Expect::Match,
            SATURATING_OPERATIONS,
        );
        assert_ok(
            &SATURATING,
            OptLevel::Os,
            Expect::Match,
            SATURATING_STORAGE_OPERATIONS,
        );
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    #[test]
    fn optimized_saturating_asm_level_z() {
        assert_ok(
            &SATURATING_SAFE,
            OptLevel::Oz,
            Expect::Match,
            SATURATING_OPERATIONS,
        );
        assert_ok(
            &SATURATING,
            OptLevel::Oz,
            Expect::Match,
            SATURATING_STORAGE_OPERATIONS,
        );
    }
}
