//! The negative control of the comparison itself: the same instructions
//! reading different data must differ, in a linked binary and in an object.

use crate::fx_cross_asm::*;
use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_data_differs_on_the_host() {
        assert_ok(&DATA, OptLevel::O3, Expect::DiffEach, DATA_OPERATIONS);
    }

    #[test]
    fn different_data_differs_on_aarch64() {
        assert_cross(
            &DATA,
            AARCH64,
            OptLevel::O3,
            Expect::DiffEach,
            DATA_OPERATIONS,
        );
    }

    #[test]
    fn different_data_differs_on_armv7() {
        assert_cross(
            &DATA,
            ARMV7,
            OptLevel::O3,
            Expect::DiffEach,
            DATA_OPERATIONS,
        );
    }

    #[test]
    fn different_data_differs_on_i686() {
        assert_cross(
            &DATA,
            I686,
            OptLevel::O3,
            Expect::DiffEach,
            DATA_OPERATIONS,
        );
    }
}
