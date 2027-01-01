/// The accepted values of `TYPEKIN_NO_UNSAFE`.
#[cfg(test)]
mod switch {
    use crate::machinery::lib::forbids_unsafe;

    #[test]
    fn only_one_forbids_unsafe() {
        for (value, expected) in [
            (None, false),
            (Some("0"), false),
            (Some("1"), true),
        ] {
            assert_eq!(forbids_unsafe(value), expected, "{value:?}");
        }
    }

    #[test]
    fn other_values_are_rejected() {
        for value in [
            "",
            "1 ",
            "2",
            "true",
        ] {
            let result = std::panic::catch_unwind(|| {
                return forbids_unsafe(Some(value));
            });
            assert!(result.is_err(), "{value:?}");
            let panic = result.unwrap_err();

            assert_eq!(
                panic.downcast_ref::<&str>(),
                Some(&"TYPEKIN_NO_UNSAFE must be unset, 0 or 1"),
                "{value:?}",
            );
        }
    }
}
