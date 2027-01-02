/// The accepted values of `TYPEKIN_UNSAFE` and `TYPEKIN_TEST_FLAGS`, and what
/// each one allows.
#[cfg(test)]
mod policy {
    use crate::machinery::lib::{
        TestFlags,
        UnsafePolicy,
    };

    /// The message of the panic that stops the build.
    fn panic_of<T>(
        read: impl FnOnce() -> T + std::panic::UnwindSafe
    ) -> String {
        let panic = std::panic::catch_unwind(read).err();
        assert!(panic.is_some(), "the value is accepted");
        return panic
            .unwrap()
            .downcast_ref::<&str>()
            .expect("a literal message")
            .to_string();
    }

    #[test]
    fn each_value_chooses_a_policy() {
        for (value, expected) in [
            (None, UnsafePolicy::Auto),
            (Some(""), UnsafePolicy::Auto),
            (Some("auto"), UnsafePolicy::Auto),
            (Some(" auto "), UnsafePolicy::Auto),
            (Some("always_forbidden"), UnsafePolicy::AlwaysForbidden),
            (Some("\talways_forbidden\n"), UnsafePolicy::AlwaysForbidden),
        ] {
            assert_eq!(UnsafePolicy::of(value), expected, "{value:?}");
        }
    }

    #[test]
    fn other_values_are_rejected() {
        for value in [
            " ",
            " \t\n",
            "0",
            "1",
            "never",
            "AUTO",
            "always",
            "always_required",
            "unsafe__always_required",
        ] {
            assert_eq!(
                panic_of(|| UnsafePolicy::of(Some(value))),
                "TYPEKIN_UNSAFE must be unset, empty, auto or always_forbidden",
                "{value:?}",
            );
        }
    }

    #[test]
    fn only_auto_looks_at_the_request() {
        for (policy, requested, expected) in [
            (UnsafePolicy::Auto, false, false),
            (UnsafePolicy::Auto, true, true),
            (UnsafePolicy::AlwaysForbidden, false, false),
            (UnsafePolicy::AlwaysForbidden, true, false),
            (UnsafePolicy::AlwaysRequired, false, true),
            (UnsafePolicy::AlwaysRequired, true, true),
        ] {
            assert_eq!(
                policy.allows(requested),
                expected,
                "{policy:?}, requested: {requested}",
            );
        }
    }

    #[test]
    fn each_list_turns_on_its_flags() {
        for (value, expected) in [
            (None, false),
            (Some(""), false),
            (Some("unsafe__always_required"), true),
            (Some("unsafe__always_required,"), true),
            (Some(" unsafe__always_required "), true),
            (Some("\tunsafe__always_required,\n"), true),
            (
                Some("unsafe__always_required,unsafe__always_required"),
                true,
            ),
        ] {
            let flags = TestFlags::of(value);

            assert_eq!(flags.unsafe_always_required, expected, "{value:?}");
        }
    }

    #[test]
    fn malformed_lists_are_rejected() {
        for value in [
            " ",
            " \t\n",
            ",",
            ",unsafe__always_required",
            "unsafe__always_required,,",
            "unsafe__always_required, unsafe__always_required",
            "unsafe__always_required ,",
            "unsafe__always_required;",
            "unsafe-always-required",
            "1unsafe",
            "unsafe__always_required,2",
            "unsafé",
        ] {
            let message = panic_of(|| TestFlags::of(Some(value)));
            let expected = "TYPEKIN_TEST_FLAGS must be unset, empty or a \
                comma-separated list of words";

            assert!(message.starts_with(expected), "{value:?}: {message}");
        }
    }

    #[test]
    fn unknown_flags_are_rejected() {
        for value in [
            "always_required",
            "Unsafe__Always_Required",
            "_",
            "a1",
            "unsafe__always_required,other",
            "other,unsafe__always_required",
        ] {
            assert_eq!(
                panic_of(|| TestFlags::of(Some(value))),
                "TYPEKIN_TEST_FLAGS has an unknown flag; the only one is \
                unsafe__always_required",
                "{value:?}",
            );
        }
    }

    #[test]
    fn the_flag_overrules_every_policy() {
        let on = TestFlags::of(Some("unsafe__always_required"));
        let off = TestFlags::of(None);
        for policy in [
            UnsafePolicy::Auto,
            UnsafePolicy::AlwaysForbidden,
        ] {
            assert_eq!(policy.overruled(on), UnsafePolicy::AlwaysRequired);
            assert_eq!(policy.overruled(off), policy);
        }
    }
}
