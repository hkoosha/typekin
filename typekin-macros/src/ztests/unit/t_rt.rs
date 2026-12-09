#[cfg(test)]
mod tests {
    use crate::integral::cfg::Cfg;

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
        let this = syn::parse_str::<crate::text::maker::Cfg>(input);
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
    fn text_rt_path_needs_rt() {
        let it = "rt_path = ::my_rt";
        let this = text_error(it);
        assert_eq!(this.to_string(), "`rt_path` needs `with = rt`");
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
