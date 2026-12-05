#[cfg(test)]
mod tests {
    use syn::parse::Parser as _;

    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;
    use crate::integral::profile::ProfileKind;

    /// `#[typekin::version(input)]`'s configuration.
    fn version_config(input: &str) -> syn::Result<Cfg> {
        let parser = |input: syn::parse::ParseStream| {
            return Cfg::parse_with_profile(input, ProfileKind::Version);
        };
        return parser.parse_str(input);
    }

    /// The error of `#[typekin::version(input)]` at parse time.
    fn config_error(input: &str) -> syn::Error {
        let this = version_config(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    /// The error of expanding `source` under `#[typekin::version(input)]`.
    fn item_error(
        input: &str,
        source: &str,
    ) -> syn::Error {
        let config = version_config(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(config.unwrap()), item.unwrap());
        assert!(expansion.is_err(), "{input}: {source}");
        return expansion.unwrap_err();
    }

    #[cfg(test)]
    mod current {
        use super::*;

        #[test]
        fn outside_supported_fails_at_current() {
            let input = "supported = 1..=2, current = 3";
            let error = item_error(input, "struct Format(u16);");

            assert_eq!(
                error.to_string(),
                "`current` is not in `supported`: 3 is outside `1..=2`",
            );
            assert_eq!(
                error.span().start().column,
                input.find('3').unwrap(),
                "{input}",
            );
        }

        #[test]
        fn in_a_hole_of_supported_fails() {
            let input = "supported = 1..=5 & !{3}, current = 3";
            let error = item_error(input, "struct Format(u16);");

            assert_eq!(
                error.to_string(),
                "`current` is not in `supported`: 3 is outside `1..=5 & !{3}`",
            );
        }

        #[test]
        fn outside_supported_at_one_pointer_width_names_it() {
            let input = "supported = 1..=65535 | 70000.., current = 70000";
            let error = item_error(input, "struct Format(usize);");

            assert_eq!(
                error.to_string(),
                "`current` is not a usize value: 70000 at 16-bit pointer width",
            );
        }

        #[test]
        fn beyond_the_raw_type_fails() {
            let input = "supported = 1.., current = 300";
            let error = item_error(input, "struct Format(u8);");

            assert_eq!(error.to_string(), "`current` is not a u8 value: 300");
        }

        #[test]
        fn of_another_type_fails() {
            let input = "supported = 1.., current = u32::MAX";
            let error = item_error(input, "struct Format(u8);");

            assert_eq!(
                error.to_string(),
                "u32::MAX does not match the u8 operand; write u8::MAX or a \
                literal",
            );
        }

        #[test]
        fn is_required() {
            let error = config_error("supported = 1..=2");

            assert_eq!(
                error.to_string(),
                "a version needs `current = VALUE`, the version this build \
                writes",
            );
        }
    }

    #[cfg(test)]
    mod supported {
        use super::*;

        #[test]
        fn of_every_value_fails() {
            let input = "supported = .., current = 1";
            let error = item_error(input, "struct Format(u8);");

            assert_eq!(
                error.to_string(),
                "supported admits every u8 value; a version needs values this \
                build does not read",
            );
        }

        #[test]
        fn of_no_value_fails() {
            let input = "supported = 300.., current = 1";
            let error = item_error(input, "struct Format(u8);");

            assert_eq!(error.to_string(), "supported admits no u8 value");
        }

        #[test]
        fn is_required() {
            let error = config_error("current = 1");

            assert_eq!(
                error.to_string(),
                "a version needs `supported = SET`, the versions this build \
                reads",
            );
        }
    }

    #[cfg(test)]
    mod field {
        use super::*;

        #[test]
        fn signed_fails_at_the_field_type() {
            let source = "struct Format(i16);";
            let error = item_error("supported = 1..=2, current = 1", source);

            assert_eq!(
                error.to_string(),
                "a version is an unsigned integer: u8, u16, u32, u64, u128, or \
                usize",
            );
            assert_eq!(
                error.span().start().column,
                source.find("i16").unwrap(),
                "{source}",
            );
        }

        #[test]
        fn float_fails() {
            let source = "struct Format(f32);";
            let tokens = source.parse::<proc_macro2::TokenStream>();
            assert!(tokens.is_ok(), "{source}");
            let this =
                crate::profile_kind(ProfileKind::Version, &tokens.unwrap());
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                "the version profile requires an integer value field",
            );
        }
    }

    #[cfg(test)]
    mod keys {
        use super::*;

        #[test]
        fn domain_is_rejected() {
            let input = "supported = 1..=2, current = 1, domain = 1..";
            let error = config_error(input);

            assert_eq!(
                error.to_string(),
                "a version accepts every raw value; `supported` names the \
                versions this build reads",
            );
            assert_eq!(
                error.span().start().column,
                input.find("domain").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn refine_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, refine = 1..");

            assert_eq!(
                error.to_string(),
                "a version accepts every raw value; `supported` names the \
                versions this build reads",
            );
        }

        #[test]
        fn valid_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, valid = is_even");

            assert_eq!(
                error.to_string(),
                "a version accepts every raw value; check it with \
                `require_supported` after construction",
            );
        }

        #[test]
        fn profile_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, profile = int");

            assert_eq!(error.to_string(), "profile is selected by this macro");
        }

        #[test]
        fn panic_at_is_rejected() {
            let error = config_error(
                "supported = 1..=2, current = 1, panic_at = nothing",
            );

            assert_eq!(
                error.to_string(),
                "nothing in a version panics; `require_supported` returns its \
                error",
            );
        }

        #[test]
        fn enforcement_is_rejected() {
            let error = config_error(
                "supported = 1..=2, current = 1, enforcement = strict",
            );

            assert_eq!(
                error.to_string(),
                "nothing in a version panics, so there is no check to enforce",
            );
        }

        #[test]
        fn message_is_rejected() {
            let error = config_error(
                "supported = 1..=2, current = 1, message = \"too new\"",
            );

            assert_eq!(
                error.to_string(),
                "a version accepts every raw value, so it has no ingress \
                message; `noun` words the message of `require_supported`",
            );
        }

        #[test]
        fn facet_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, facet = int");

            assert_eq!(
                error.to_string(),
                "a version has no operators for a facet to select",
            );
        }

        #[test]
        fn produce_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, produce = u16");

            assert_eq!(
                error.to_string(),
                "a version has no operators whose output `produce` could \
                change",
            );
        }

        #[test]
        fn prove_is_rejected() {
            let error = config_error(
                "supported = 1..=2, current = 1, prove = math_add",
            );

            assert_eq!(
                error.to_string(),
                "a version has no operations to prove"
            );
        }

        #[test]
        fn unit_error_is_rejected() {
            let input = "supported = 1..=2, current = 1, error = ()";
            let error = config_error(input);

            assert_eq!(
                error.to_string(),
                "`require_supported` always returns a generated error; \
                `error = Name` names it",
            );
            assert_eq!(
                error.span().start().column,
                input.find("()").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn duplicated_supported_is_rejected() {
            let error =
                config_error("supported = 1..=2, supported = 1.., current = 1");

            assert_eq!(error.to_string(), "duplicated arg");
        }
    }

    #[cfg(test)]
    mod elsewhere {
        use super::*;

        #[test]
        fn supported_is_unknown_on_integral() {
            let input = "supported = 1..=2";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");

            assert_eq!(this.unwrap_err().to_string(), "unknown attribute");
        }

        #[test]
        fn current_is_unknown_on_a_fixed_profile() {
            let input = "current = 1";
            let parser = |input: syn::parse::ParseStream| {
                return Cfg::parse_with_profile(input, ProfileKind::Nominal);
            };
            let this = parser.parse_str(input);
            assert!(this.is_err(), "{input}");

            assert_eq!(this.unwrap_err().to_string(), "unknown attribute");
        }

        #[test]
        fn profile_version_is_rejected() {
            let input = "profile = version";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                "the version profile is its own macro; use #[typekin::version]",
            );
            assert_eq!(
                error.span().start().column,
                input.find("version").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn version_facet_is_rejected() {
            let input = "facet = version";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");

            assert_eq!(
                this.unwrap_err().to_string(),
                "a version facet has no operators to select",
            );
        }
    }

    #[cfg(test)]
    mod flags {
        use super::*;

        #[test]
        fn an_operator_is_rejected() {
            let input = "supported = 1..=2, current = 1, with = math_add";
            let error = config_error(input);

            assert_eq!(
                error.to_string(),
                "a version has no arithmetic; remove `with = math_add`",
            );
            assert_eq!(
                error.span().start().column,
                input.find("math_add").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn core_int_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, with = core_int");

            assert_eq!(
                error.to_string(),
                "a version has no arithmetic; remove `with = core_int`",
            );
        }

        #[test]
        fn a_step_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, with = fn_next");

            assert_eq!(
                error.to_string(),
                "a version does not step; remove `with = fn_next`",
            );
        }

        #[test]
        fn non_zero_is_rejected() {
            let error =
                config_error("supported = 1..=2, current = 1, with = non_zero");

            assert_eq!(
                error.to_string(),
                "a version accepts every raw value; `non_zero` would reject 0",
            );
        }

        #[test]
        fn a_math_friend_is_rejected() {
            let input =
                "supported = 1..=2, current = 1, friend = _(u8) -> Math";
            let error = config_error(input);

            assert_eq!(
                error.to_string(),
                "a version has no arithmetic; give the friend `Make` or `Rel` \
                instead of `Math`",
            );
            assert_eq!(
                error.span().start().column,
                input.find("Math").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn a_make_friend_is_accepted() {
            let input =
                "supported = 1..=2, current = 1, friend = _(u8) -> [Make, Rel]";
            let this = version_config(input);

            assert!(this.is_ok(), "{input}");
        }
    }
}
