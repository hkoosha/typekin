//! Miri over the `unsafe` forms (ADR 0011): valid values never reach
//! undefined behavior, and a broken assumption is reported.

use crate::fx_miri::*;
use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsafe_forms_are_sound_on_valid_values() {
        let checked = miri(
            &MIRI_SOUND,
            &cases(&[
                &MIRI_ENUM_STORAGE,
                &MIRI_NARROW_STORAGE,
                &MIRI_NON_ZERO_STORAGE,
                &MIRI_NICHE_STORAGE,
                &MIRI_FACET,
                &MIRI_PROVEN_OPERATIONS,
                &MIRI_ENUMERATED_OPERATIONS,
                &MIRI_VISIBLE_FIELD,
                &MIRI_LYING_SOURCES,
            ]),
            ALWAYS_UNSAFE,
        );

        assert_compiles(&checked, &MIRI_ENUM_STORAGE);
    }

    #[test]
    fn pattern_storage_is_sound_on_valid_values() {
        let checked = miri(
            &MIRI_PATTERN,
            &cases(&[&MIRI_PATTERN_STORAGE]),
            ALWAYS_UNSAFE,
        );

        assert_compiles(&checked, &MIRI_PATTERN_STORAGE);
    }

    #[test]
    fn a_broken_assumption_is_undefined() {
        let checked = miri(
            &MIRI_UNDEFINED,
            &cases(&[&MIRI_READ_OUTSIDE]),
            ALWAYS_UNSAFE,
        );

        assert_undefined(&checked);
    }
}
