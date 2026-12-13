use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unoptimized_text_scan_asm_level0() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::O0,
            Expect::DiffAny,
            TEXT_SCAN_OPERATIONS,
        );
    }

    // At 1 and s, `try_make`'s layers alone keep a second test of the table
    // byte after the loop: the same check behind them matches.
    #[test]
    fn optimized_text_scan_asm_level1() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::O1,
            Expect::Match,
            TEXT_SCAN_LAYERED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_text_scan_asm_level2() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::O2,
            Expect::Match,
            TEXT_SCAN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_text_scan_asm_level3() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::O3,
            Expect::Match,
            TEXT_SCAN_OPERATIONS,
        );
    }

    #[test]
    fn optimized_text_scan_asm_level_s() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::Os,
            Expect::Match,
            TEXT_SCAN_LAYERED_OPERATIONS,
        );
    }

    #[test]
    fn optimized_text_scan_control_asm_level1() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::O1,
            Expect::DiffEach,
            TEXT_SCAN_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn optimized_text_scan_control_asm_level2() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::O2,
            Expect::DiffEach,
            TEXT_SCAN_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn optimized_text_scan_control_asm_level3() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::O3,
            Expect::DiffEach,
            TEXT_SCAN_CONTROL_OPERATIONS,
        );
    }

    #[test]
    fn optimized_text_scan_control_asm_level_s() {
        assert_ok(
            &TEXT_SCAN,
            OptLevel::Os,
            Expect::DiffEach,
            TEXT_SCAN_CONTROL_OPERATIONS,
        );
    }
}

#[cfg(test)]
mod opt_level_z {
    use super::*;

    // Shorter than the hand-written check; a call to an out-of-line scan
    // would be too, so only 1, 2, 3, and s pin the scan inline.
    #[test]
    fn optimized_text_scan_asm_level_z() {
        assert_not_longer(&TEXT_SCAN, OptLevel::Oz, TEXT_SCAN_OPERATIONS);
    }
}
