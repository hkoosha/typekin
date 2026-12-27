/// The accepted values of `TYPEKIN_NO_UNSAFE`.
#[cfg(test)]
mod switch {
    use crate::typ::integral::cfg::UnsafeCode;

    #[test]
    fn unset_is_off() {
        assert!(!UnsafeCode::is_disabled_by(None));
    }

    #[test]
    fn zero_is_off() {
        assert!(!UnsafeCode::is_disabled_by(Some("0")));
    }

    #[test]
    fn lowercase_false_is_off() {
        assert!(!UnsafeCode::is_disabled_by(Some("false")));
    }

    #[test]
    fn uppercase_false_is_off() {
        assert!(!UnsafeCode::is_disabled_by(Some("FALSE")));
    }

    #[test]
    fn capitalized_false_is_off() {
        assert!(!UnsafeCode::is_disabled_by(Some("False")));
    }

    #[test]
    fn one_is_on() {
        assert!(UnsafeCode::is_disabled_by(Some("1")));
    }

    #[test]
    fn lowercase_true_is_on() {
        assert!(UnsafeCode::is_disabled_by(Some("true")));
    }

    #[test]
    fn uppercase_true_is_on() {
        assert!(UnsafeCode::is_disabled_by(Some("TRUE")));
    }

    #[test]
    fn capitalized_true_is_on() {
        assert!(UnsafeCode::is_disabled_by(Some("True")));
    }

    #[test]
    #[should_panic(expected = "TYPEKIN_NO_UNSAFE must be unset or one of")]
    fn empty_is_rejected() {
        let _ = UnsafeCode::is_disabled_by(Some(""));
    }

    #[test]
    #[should_panic(expected = "TYPEKIN_NO_UNSAFE must be unset or one of")]
    fn other_case_is_rejected() {
        let _ = UnsafeCode::is_disabled_by(Some("tRUE"));
    }

    #[test]
    #[should_panic(expected = "TYPEKIN_NO_UNSAFE must be unset or one of")]
    fn surrounding_space_is_rejected() {
        let _ = UnsafeCode::is_disabled_by(Some("1 "));
    }

    #[test]
    #[should_panic(expected = "TYPEKIN_NO_UNSAFE must be unset or one of")]
    fn other_number_is_rejected() {
        let _ = UnsafeCode::is_disabled_by(Some("2"));
    }
}
