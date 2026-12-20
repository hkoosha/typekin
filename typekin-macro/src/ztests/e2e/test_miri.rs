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
                &MIRI_NON_ZERO_BORROW,
                &MIRI_NICHE_STORAGE,
                &MIRI_PATTERN_STORAGE,
                &MIRI_PROVEN_OPERATIONS,
                &MIRI_ENUMERATED_OPERATIONS,
                &MIRI_VISIBLE_FIELD,
                &MIRI_LYING_SOURCES,
            ]),
        );

        assert_compiles(&checked, &MIRI_ENUM_STORAGE);
    }

    #[test]
    fn facet_paths_are_sound_on_valid_values() {
        let checked = miri(&MIRI_FACET_SOUND, &cases(&[&MIRI_FACET]));

        assert_compiles(&checked, &MIRI_FACET);
    }

    #[test]
    fn a_broken_assumption_is_undefined() {
        let checked = miri(&MIRI_UNDEFINED, &cases(&[&MIRI_READ_OUTSIDE]));

        assert_undefined(&checked);
    }
}
