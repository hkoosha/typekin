#[cfg(test)]
mod tests {
    use crate::typ::numeric::cfg::Cfg;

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
    fn integral_rejects_a_caller_supplied_proof_path() {
        let input = "domain = 1.., external_path = crate::kin";
        let error = integral_error(input);

        assert_eq!(error.to_string(), "unknown attribute", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("external_path").unwrap(),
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
    fn bitflag_value_rejects_a_caller_supplied_path() {
        let input = "integral = [external_path = crate::kin]";
        let error = bitflag_error(input);

        assert_eq!(error.to_string(), "unknown attribute", "{input}");
    }

    #[test]
    fn bitflag_rejects_a_caller_supplied_path() {
        let input = "external_path = crate::kin";
        let error = bitflag_error(input);

        assert_eq!(error.to_string(), "unknown attribute", "{input}");
    }

    #[test]
    fn text_rejects_a_caller_supplied_path() {
        let input = "with = external, external_path = ::my_facet";
        let error = text_error(input);

        assert_eq!(error.to_string(), "unknown attribute", "{input}");
    }
}
