#[cfg(test)]
mod tests {
    use crate::typ::integral::cfg::Cfg;

    /// The error of the integral configuration `input`.
    fn integral_error(input: &str) -> syn::Error {
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    /// The error of the bitflag configuration `input`.
    fn bitflag_error(input: &str) -> syn::Error {
        let this = syn::parse_str::<crate::typ::bitflag::cfg::Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    /// The error of the text configuration `input`.
    fn text_error(input: &str) -> syn::Error {
        let this = syn::parse_str::<crate::typ::text::cfg::Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    #[test]
    fn external_path_needs_external() {
        let input = "without = external, external_path = crate::kin";
        let error = integral_error(input);

        assert_eq!(
            error.to_string(),
            "`external_path` requires `external`; remove `without = external`"
        );
        assert_eq!(
            error.span().start().column,
            input.find("crate").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn bitflag_nested_external_belongs_on_the_root() {
        let input = "integral = [with = external]";
        let error = bitflag_error(input);

        assert_eq!(
            error.to_string(),
            "`external` belongs on the bitflag root, not in integral = [..]"
        );
    }

    #[test]
    fn bitflag_nested_external_path_belongs_on_the_root() {
        let input = "integral = [external_path = crate::kin]";
        let error = bitflag_error(input);

        assert_eq!(
            error.to_string(),
            "external_path belongs on the bitflag root, not in integral = [..]"
        );
    }

    #[test]
    fn bitflag_external_path_needs_external() {
        let input = "without = external, external_path = crate::kin";
        let error = bitflag_error(input);

        assert_eq!(
            error.to_string(),
            "`external_path` requires `external`; remove `without = external`"
        );
    }

    #[test]
    fn text_external_path_needs_external() {
        let it = "without = external, external_path = ::my_facet";
        let this = text_error(it);
        assert_eq!(
            this.to_string(),
            "`external_path` requires `external`; remove `without = external`"
        );
    }
}
