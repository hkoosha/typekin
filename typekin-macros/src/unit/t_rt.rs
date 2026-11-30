#[cfg(test)]
mod tests {
    use crate::integral_cfg::Cfg;

    /// The error of the integral configuration `input`.
    fn integral_error(input: &str) -> syn::Error {
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    /// The error of the bitflag configuration `input`.
    fn bitflag_error(input: &str) -> syn::Error {
        let this = syn::parse_str::<crate::bitflag::Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    /// The error of the text configuration `input`.
    fn text_error(input: &str) -> syn::Error {
        let this = syn::parse_str::<crate::text::Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    #[test]
    fn rt_path_needs_rt() {
        let input = "rt_path = crate::kin";
        let error = integral_error(input);

        assert_eq!(error.to_string(), "`rt_path` needs `with = rt`");
        assert_eq!(
            error.span().start().column,
            input.find("crate").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rt_path_is_rejected_in_a_facet() {
        let input = "facet = int { rt_path = crate::kin }";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "`rt_path` is wrapper-wide and cannot be configured inside a \
            facet",
        );
    }

    #[test]
    fn rt_is_rejected_in_a_facet() {
        let input = "facet = int { with = rt }";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "attribute is wrapper-wide or has no operand slot and cannot be \
            configured inside a facet",
        );
    }

    #[test]
    fn bitflag_nested_rt_belongs_on_the_root() {
        let input = "integral = [with = rt]";
        let error = bitflag_error(input);

        assert_eq!(
            error.to_string(),
            "`rt` belongs on the bitflag root, not in integral = [..]"
        );
    }

    #[test]
    fn bitflag_nested_rt_path_belongs_on_the_root() {
        let input = "integral = [rt_path = crate::kin]";
        let error = bitflag_error(input);

        assert_eq!(
            error.to_string(),
            "rt_path belongs on the bitflag root, not in integral = [..]"
        );
    }

    #[test]
    fn bitflag_rt_path_needs_rt() {
        let input = "rt_path = crate::kin";
        let error = bitflag_error(input);

        assert_eq!(error.to_string(), "`rt_path` needs `with = rt`");
    }

    #[test]
    fn bitflag_konst_try_into_under_rt_follows_konst_rt() {
        let input = "with = [rt, konst_try_into]";
        let error = bitflag_error(input);

        assert_eq!(
            error.to_string(),
            "under `rt`, the runtime's traits provide what `konst_try_into` \
            makes `const`, and they are `const` by `konst_rt`",
        );
    }

    #[test]
    fn konst_map_under_rt_follows_konst_rt() {
        let input = "with = [rt, konst_map]";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "under `rt`, the runtime's traits provide what `konst_map` makes \
            `const`, and they are `const` by `konst_rt`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("konst_map").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn non_const_map_under_const_rt_is_rejected() {
        let input = "konst = nightly, with = rt, without = konst_map";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "under `rt`, the runtime's traits provide what `konst_map` makes \
            `const`, and they are `const` by `konst_rt`",
        );
    }

    #[test]
    fn runtime_forward_cannot_be_removed() {
        let input = "with = rt, without = fn_count_ones";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "under `rt`, `count_ones` is a method of the runtime's `CoreInt`, \
            which `without` cannot remove",
        );
        assert_eq!(
            error.span().start().column,
            input.find("fn_count_ones").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn runtime_checked_form_cannot_be_removed() {
        let input = "with = rt, without = fn_checked_wrapping_add";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "under `rt`, `checked_wrapping_add` is a method of the runtime's \
            `CoreInt`, which `without` cannot remove",
        );
    }

    #[test]
    fn runtime_ascii_forward_cannot_be_removed() {
        let input = "with = [rt, core_ascii], without = fn_is_ascii_digit";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "under `rt`, `is_ascii_digit` is a method of the runtime's \
            `CoreAscii`, which `without` cannot remove",
        );
    }

    #[test]
    fn konst_try_into_under_rt_follows_konst_rt() {
        let input = "with = [rt, konst_try_into]";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "under `rt`, the runtime's traits provide what `konst_try_into` \
            makes `const`, and they are `const` by `konst_rt`",
        );
    }

    #[test]
    fn text_rt_path_needs_rt() {
        let it = "rt_path = ::my_rt";
        let this = text_error(it);
        assert_eq!(this.to_string(), "`rt_path` needs `with = rt`");
    }

    #[test]
    fn text_removal_under_rt_is_rejected() {
        let it = "with = rt, without = fn_try_push";
        let this = text_error(it);
        assert_eq!(
            this.to_string(),
            "under `rt`, `try_push` is a method of the runtime's `TextEdit`, \
            which `without` cannot remove",
        );
    }

    #[test]
    fn text_read_removal_under_rt_names_text() {
        let it = "with = rt, without = fn_len";
        let this = text_error(it);
        assert_eq!(
            this.to_string(),
            "under `rt`, `len` is a method of the runtime's `Text`, which \
            `without` cannot remove",
        );
    }

    #[test]
    fn konst_text_access_under_rt_follows_konst_rt() {
        let it = "with = [rt, konst_text_access]";
        let this = text_error(it);
        assert_eq!(
            this.to_string(),
            "under `rt`, the runtime's traits provide what \
            `konst_text_access` makes `const`, and they are `const` by \
            `konst_rt`",
        );
    }

    #[test]
    fn duration_rt_path_needs_rt() {
        let it = "unit = secs, rt_path = ::my_rt";
        let this = syn::parse_str::<crate::duration::Cfg>(it);
        assert!(this.is_err(), "{it}");
        assert_eq!(
            this.unwrap_err().to_string(),
            "`rt_path` needs `with = rt`"
        );
    }

    #[test]
    fn bytes_rt_path_needs_rt() {
        let it = "rt_path = ::my_rt";
        let this = syn::parse_str::<crate::bytes::Cfg>(it);
        assert!(this.is_err(), "{it}");
        assert_eq!(
            this.unwrap_err().to_string(),
            "`rt_path` needs `with = rt`"
        );
    }
}
