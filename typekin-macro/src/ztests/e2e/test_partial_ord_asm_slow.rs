//! A canary for the toolchain, not a check of typekin's output: core's
//! default `PartialOrd::ge` still compiles to more than the raw comparison
//! for floats on AArch64 and ARMv7 at opt-levels 1, s, and z, which is why
//! typekin writes `lt`, `le`, `gt`, and `ge` itself (ADR 0019). Integers
//! already compile alike either way. When one of these fails after a
//! toolchain update, LLVM folds the default `ge` as well: the explicit
//! methods no longer save instructions there, and ADR 0019's evidence needs
//! revisiting.

use crate::fx_cross_asm::*;
use crate::*;

#[cfg(test)]
mod aarch64 {
    use super::*;

    #[test]
    fn core_default_ge_costs_level1() {
        assert_cross_longer(
            &PARTIAL_ORD,
            AARCH64,
            OptLevel::O1,
            CORE_DEFAULT_GE_OPERATIONS,
        );
    }

    #[test]
    fn core_default_ge_costs_level_s() {
        assert_cross_longer(
            &PARTIAL_ORD,
            AARCH64,
            OptLevel::Os,
            CORE_DEFAULT_GE_OPERATIONS,
        );
    }

    #[test]
    fn core_default_ge_costs_level_z() {
        assert_cross_longer(
            &PARTIAL_ORD,
            AARCH64,
            OptLevel::Oz,
            CORE_DEFAULT_GE_OPERATIONS,
        );
    }
}

#[cfg(test)]
mod armv7 {
    use super::*;

    #[test]
    fn core_default_ge_costs_level1() {
        assert_cross_longer(
            &PARTIAL_ORD,
            ARMV7,
            OptLevel::O1,
            CORE_DEFAULT_GE_OPERATIONS,
        );
    }

    #[test]
    fn core_default_ge_costs_level_s() {
        assert_cross_longer(
            &PARTIAL_ORD,
            ARMV7,
            OptLevel::Os,
            CORE_DEFAULT_GE_OPERATIONS,
        );
    }

    #[test]
    fn core_default_ge_costs_level_z() {
        assert_cross_longer(
            &PARTIAL_ORD,
            ARMV7,
            OptLevel::Oz,
            CORE_DEFAULT_GE_OPERATIONS,
        );
    }
}
