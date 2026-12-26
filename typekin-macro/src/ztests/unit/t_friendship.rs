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
    fn rejects_unknown_friendship_generation_flags() {
        let it = "
            relation = u8,
            mapped = Make for convert(Source),
            with = [serde]
        ";

        let error = syn::parse_str::<Cfg>(it).unwrap_err();

        assert_eq!(error.to_string(), "unknown flag");
    }

    #[test]
    fn rejects_duplicate_capability_for_source() {
        let it = "
            relation = u8,
            mapped = [
                Make for into_make(Source),
                Make for into_other(Source),
            ]
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_duplicate_capability_in_multi_capability_friend() {
        let it = "
            relation = u8,
            mapped = [
                Make + Bit for into(Source),
                Bit for into_other(Source),
            ]
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_multiple_single_explicit_friends() {
        let it = "
            relation = u8,
            mapped = Inspect for convert(Source),
            Inspect for convert(Other)
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_missing_single_friend() {
        let it = "
            relation = u8,
            mapped =
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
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
    fn rejects_conversion_without_source() {
        let it = "
            relation = u8,
            mapped = Inspect for convert()
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_non_identifier_friend_capability() {
        let it = "
            relation = u8,
            mapped = Inspect + 1 for convert(Source)
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_unknown_attribute_after_custom_friend() {
        let it = "
            relation = u8,
            mapped = Inspect for Foo(Source),
            unknown = true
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

    #[test]
    fn mod_is_an_unknown_key() {
        let it = "relation = u8, mod = protocol, mapped = convert(Source)";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        let error = this.unwrap_err();
        assert_eq!(error.to_string(), "unknown attribute", "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("mod").unwrap(),
            "{it}"
        );
    }
}

#[cfg(test)]
mod friend_key {
    use crate::typing::friendship::Cfg;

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
