#[cfg(test)]
mod tests {
    use crate::typing::friendship::Cfg;

    #[test]
    fn accepts_friend_self() {
        let it = "
            mapped = Inspect for convert(Foo),
            relation = u8
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
    }

    #[test]
    fn rejects_an_unknown_attribute_at_its_key() {
        for key in [
            "friends",
            "mod",
            "with",
        ] {
            let it = format!("relation = u8, {key} = nothing");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), "unknown attribute", "{it}");
            assert_eq!(
                error.span().start().column,
                it.find(key).unwrap(),
                "{it}",
            );
        }
    }

    #[test]
    fn rejects_a_capability_declared_twice_for_a_source() {
        for first in [
            "Bit",
            "Make + Bit",
        ] {
            let it = format!(
                "relation = u8, \
                mapped = [{first} for a(Source), Bit for b(Source)]"
            );
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
        }
    }

    #[test]
    fn rejects_a_malformed_mapped_entry() {
        for entry in [
            "",
            "Inspect + 1 for convert(Source)",
            "Inspect for convert()",
            "Inspect for convert(Source), Inspect for convert(Other)",
        ] {
            let it = format!("relation = u8, mapped = {entry}");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
        }
    }

    #[test]
    fn rejects_missing_single_friend_before_attribute() {
        let it = "
            relation = u8,
            mapped =,
            seal = Seal
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_duplicate_friends_after_custom_friend() {
        let it = "
            relation = u8,
            mapped = Inspect for Foo(Source),
            mapped = []
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }
}

#[cfg(test)]
mod friend_key {
    use crate::typing::friendship::Cfg;

    #[test]
    fn mapped_rejects_a_return_type() {
        let it = "relation = u8, mapped = Make for convert(Source) -> u64";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "only a conversion to an integer type declares its return type; \
            the function returns the relation or the `value` type",
            "{it}",
        );
    }

    #[test]
    fn friend_is_rejected_for_mapped() {
        let it = "relation = u8, friend = Inspect for Source";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "a `friend` proves its values against a domain, and `relation` \
            has none; write `mapped = Capability for function(Type)`",
            "{it}",
        );
    }
}

/// A source declared twice names one conversion: each declaration also
/// grants `Make`, which `of` calls.
#[cfg(test)]
mod repeated_source {
    use crate::typing::friendship::Cfg;

    const MESSAGE: &str =
        "a source declared again must name the same conversion";

    #[test]
    fn rejects_another_conversion_beside_a_capability() {
        let it = "relation = u8, mapped = [a(Src), Math for b(Src)]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        let error = this.unwrap_err();
        assert_eq!(error.to_string(), MESSAGE, "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("Math").unwrap(),
            "{it}"
        );
    }

    #[test]
    fn rejects_another_conversion_without_capabilities() {
        let it = "relation = u8, mapped = [a(Src), b(Src)]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        let error = this.unwrap_err();
        assert_eq!(error.to_string(), MESSAGE, "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("b(Src)").unwrap(),
            "{it}"
        );
    }

    #[test]
    fn accepts_the_same_conversion_with_other_capabilities() {
        let it = "relation = u8, mapped = [Make for a(Src), Bit for a(Src)]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
    }

    #[test]
    fn rejects_an_overlap_at_the_second_declaration() {
        let it = "relation = u8, mapped = [Bit for a(Src), Bit for a(Src)]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        let error = this.unwrap_err();
        assert_eq!(
            error.to_string(),
            "friend capabilities overlap for a source type",
            "{it}"
        );
        assert_eq!(
            error.span().start().column,
            it.rfind("Bit").unwrap(),
            "{it}"
        );
    }
}
