/// The accepted values of `TYPEKIN_UNSAFE`, and what each one allows.
#[cfg(test)]
mod policy {
    use crate::machinery::lib::UnsafePolicy;

    #[test]
    fn each_value_chooses_a_policy() {
        for (value, expected) in [
            (None, UnsafePolicy::Auto),
            (Some(""), UnsafePolicy::Auto),
            (Some("  "), UnsafePolicy::Auto),
            (Some("auto"), UnsafePolicy::Auto),
            (Some(" auto "), UnsafePolicy::Auto),
            (Some("always_forbidden"), UnsafePolicy::AlwaysForbidden),
            (Some("always_required"), UnsafePolicy::AlwaysRequired),
        ] {
            assert_eq!(UnsafePolicy::of(value), expected, "{value:?}");
        }
    }

    #[test]
    fn other_values_are_rejected() {
        for value in [
            "0",
            "1",
            "never",
            "AUTO",
            "always",
        ] {
            let result = std::panic::catch_unwind(|| {
                return UnsafePolicy::of(Some(value));
            });
            assert!(result.is_err(), "{value:?}");
            let panic = result.unwrap_err();

            assert_eq!(
                panic.downcast_ref::<&str>(),
                Some(
                    &"TYPEKIN_UNSAFE must be unset, auto, always_forbidden or \
                    always_required"
                ),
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
}
