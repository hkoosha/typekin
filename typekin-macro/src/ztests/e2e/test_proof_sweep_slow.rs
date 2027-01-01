//! The closure proofs against the code `Maker::compute` emits: every
//! operator of `u8` and `i8`-backed types under each arithmetic overlay, over
//! every operand pair, in a build whose `debug_assert!`s run and whose
//! arithmetic wraps.

use crate::fx_proof_sweep::*;
use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations_on_valid_operands_build_valid_results() {
        let checked = test_asserted(
            &PROOF_SWEEP,
            &cases(&[
                &SWEEP,
                &SWEEP_INT,
                &SWEEP_FUNCTIONS,
                &SWEEP_WRAPPING,
                &SWEEP_SEQUENTIAL,
                &SWEEP_CIRCULAR,
                &SWEEP_DELTA,
                &SWEEP_SATURATING,
            ]),
            ALWAYS_UNSAFE,
        );

        assert_compiles(&checked, &SWEEP);
    }

    #[test]
    fn an_invalid_operand_fails_the_sweep() {
        let checked = test_asserted(
            &PROOF_SWEEP_CONTROL,
            &cases(&[
                &SWEEP,
                &SWEEP_CONTROL,
            ]),
            &[],
        );

        assert_compiles(&checked, &SWEEP_CONTROL);
    }
}
