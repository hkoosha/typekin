#[cfg(test)]
mod tests {
    use crate::typing::friendship::Cfg;

    #[test]
    fn accepts_friend_self() {
        let it = "
            friend = _(Foo) -> Inspect,
            relation = u8
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
    }

    #[test]
    fn rejects_unknown_friendship_generation_flags() {
        let it = "
            relation = u8,
            friend = convert(Source) -> Make,
            with = [serde]
        ";

        let error = syn::parse_str::<Cfg>(it).unwrap_err();

        assert_eq!(error.to_string(), "unknown flag");
    }

    #[test]
    fn rejects_duplicate_capability_for_source() {
        let it = "
            relation = u8,
            friend = [
                into_make(Source) -> Make,
                into_other(Source) -> Make
            ]
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_duplicate_capability_in_multi_capability_friend() {
        let it = "
            relation = u8,
            friend = [
                into(Source) -> [Make, Bit],
                into_other(Source) -> Bit
            ]
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_multiple_single_explicit_friends() {
        let it = "
            relation = u8,
            friend = convert(Source) -> Inspect,
            convert(Other) -> Inspect
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_multiple_single_implicit_friends() {
        let it = "
            relation = u8,
            friend = _(Source) -> Inspect,
            _(Other) -> Inspect
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_multiple_default_friends() {
        let it = "
            relation = u8,
            friend = _ -> Inspect,
            _ -> Extra
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_missing_single_friend() {
        let it = "
            relation = u8,
            friend =
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_missing_single_friend_before_attribute() {
        let it = "
            relation = u8,
            friend =,
            seal = Seal
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_conversion_without_source() {
        let it = "
            relation = u8,
            friend = convert() -> Inspect
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_conversion_without_capabilities() {
        let it = "
            relation = u8,
            friend = convert(Source) ->
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_non_identifier_friend_capability() {
        let it = "
            relation = u8,
            friend = convert(Source) -> [Inspect, 1]
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_unknown_attribute_after_custom_friend() {
        let it = "
            relation = u8,
            friend = Foo(Source) -> [Inspect],
            unknown = true
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn rejects_duplicate_friends_after_custom_friend() {
        let it = "
            relation = u8,
            friend = Foo(Source) -> Inspect,
            friend = []
        ";
        assert!(syn::parse_str::<Cfg>(it).is_err(), "{it}");
    }

    #[test]
    fn mod_is_an_unknown_key() {
        let it = "relation = u8, mod = protocol, friend = _ -> Inspect";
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
mod typekin_friends {
    use crate::typing::friendship::Cfg;

    #[test]
    fn typekin_friend_is_rejected() {
        let it = "relation = u8, friend = typekin _(Source) -> Inspect";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`typekin` friends need an integer, float, or text target",
            "{it}",
        );
    }

    #[test]
    fn via_friend_is_rejected() {
        let it = "relation = u8, friend = _(Source) via Mask -> Inspect";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`via` friends need an integer or float target",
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
        let it = "relation = u8, friend = [a(Src), b(Src) -> Math]";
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
    fn rejects_another_conversion_without_capabilities() {
        let it = "relation = u8, friend = [a(Src), b(Src)]";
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
        let it = "relation = u8, friend = [a(Src) -> Make, a(Src) -> Bit]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
    }

    #[test]
    fn rejects_an_overlap_at_the_second_declaration() {
        let it = "relation = u8, friend = [a(Src) -> Bit, a(Src) -> Bit]";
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
            it.rfind("a(Src)").unwrap(),
            "{it}"
        );
    }
}
