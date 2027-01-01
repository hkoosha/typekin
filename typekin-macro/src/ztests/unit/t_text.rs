#[cfg(test)]
mod tests {
    use crate::typ::text::cfg::Cfg;
    use crate::typ::text::maker::ekran;

    /// The error of expanding `source` under `input`.
    fn expansion_error(
        input: &str,
        source: &str,
    ) -> syn::Error {
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(config.unwrap(), item.unwrap());
        assert!(expansion.is_err(), "{input}: {source}");
        return expansion.unwrap_err();
    }

    #[test]
    fn rejects_a_derived_copy_on_an_owned_text() {
        let input = "without = clone";
        let source = "#[derive(Clone, Copy)] struct Slug(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "typekin types do not support `#[derive(Copy)]`",
            "{source}",
        );
        assert_eq!(
            error.span().start().column,
            source.find("Copy").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn default_rejects_a_validation_callback_at_the_derive() {
        let input = "domain = self::is_slug(_)";
        let source = "#[derive(Clone, Default)] struct Slug(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`Default` cannot be derived with a function in the domain; use \
            `overlay = default_or_panic` for a `Default` that panics when \
            validation rejects \"\", or implement `Default` by hand",
        );
        assert_eq!(
            error.span().start().column,
            source.find("Default").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn default_rejects_a_domain_without_the_empty_text() {
        let input = r#"domain = {"draft"}"#;
        let source = "#[derive(Default)] struct Tag(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`Default` builds \"\", which the domain does not admit; add \"\" \
            to the domain or remove `Default`",
        );
        assert_eq!(
            error.span().start().column,
            source.find("Default").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn default_or_panic_rejects_a_derived_default_at_the_derive() {
        let input = "domain = self::is_slug(_), overlay = default_or_panic";
        let source = "#[derive(Default)] struct Slug(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` generates `Default`; remove \
            `#[derive(Default)]`",
        );
        assert_eq!(
            error.span().start().column,
            source.find("Default").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn default_or_panic_rejects_text_without_validation() {
        let input = "overlay = default_or_panic";
        let source = "struct Note(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` is for functions in the `domain` and for `parsed`; the \
            validation admits \"\", so use `#[derive(Default)]`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("default_or_panic").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn default_or_panic_rejects_a_domain_admitting_the_empty_text() {
        let input = r#"domain = {"", "draft"}, overlay = default_or_panic"#;
        let source = "struct Tag(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` is for functions in the `domain` and for `parsed`; the \
            validation admits \"\", so use `#[derive(Default)]`",
        );
    }

    #[test]
    fn default_or_panic_rejects_a_domain_without_the_empty_text() {
        let input = r#"domain = {"draft"}, overlay = default_or_panic"#;
        let source = "struct Tag(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` would always panic: the domain does not \
            admit \"\"",
        );
        assert_eq!(
            error.span().start().column,
            input.find("default_or_panic").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_missing_single_friend() {
        let input = "
            friend =
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_missing_single_friend_before_validation() {
        let input = "
            friend =,
            domain = self::is_slug(_)
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn mapped_rejects_a_malformed_entry() {
        for entry in [
            "Make + 1 for convert(Source)",
            "Make for convert()",
            "Make for convert(Source), Make for convert(Other)",
            "Math for convert(Source)",
        ] {
            let input = format!("mapped = {entry}");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
        }
    }

    #[test]
    fn rejects_a_conversion_with_a_return_type() {
        let input = "mapped = Make for convert(Source) -> u64";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "only a conversion to an integer type declares its return type; \
            the function returns the text",
        );
    }

    #[test]
    fn rejects_friend_without_capabilities_at_its_source() {
        let input = "mapped = convert(Source)";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a text friend needs its capability: write `Make for Type`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("Source").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_repeated_keys() {
        for setting in [
            "error = ()",
            "friend = Make for Source",
            "without = konst",
        ] {
            let input = format!("{setting}, {setting}");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");

            assert_eq!(
                this.unwrap_err().to_string(),
                "duplicated arg",
                "{input}"
            );
        }
    }

    #[test]
    fn error_rejects_a_path() {
        let it = "without = konst, domain = self::is_slug(_), \
            error = errors::SlugError";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`error` names the error type typekin generates: one identifier, \
            not a path",
        );
        assert_eq!(
            error.span().start().column,
            it.find("errors").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn error_rejects_text_without_validation() {
        let input = "without = konst, error = NameError";
        let source = "struct Name(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`error = NameError` needs something to reject: a `domain`, \
            `len`, `chars`, `forbid`, `case`, or `parsed`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("NameError").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_literal_listed_twice() {
        for domain in [
            r#"{"draft", "draft"}"#,
            r#"{"é", "\u{e9}"}"#,
        ] {
            let input = format!("domain = {domain}");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
        }
    }

    #[test]
    fn rejects_a_malformed_set_of_literals() {
        for domain in [
            r#""draft""#,
            r#"{"draft", 1}"#,
            r#"{"draft"} & self::is_slug(_)"#,
            r#"{concat!("dra", "ft")}"#,
        ] {
            let input = format!("domain = {domain}");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
        }
    }

    #[test]
    fn rejects_unknown_attribute() {
        let input = "unknown = true";
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_an_unknown_overlay_at_its_name() {
        for name in [
            "sequential",
            "checked",
            "ordering",
            "conversions",
            "clone",
            "hash",
        ] {
            let input = format!("overlay = [unsafe, {name}]");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
            let error = this.err().unwrap();

            assert_eq!(error.to_string(), "unknown overlay", "{input}");
            assert_eq!(
                error.span().start().column,
                input.find(name).unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn takes_its_own_features_and_parts() {
        for input in [
            "overlay = [unsafe, debug, display, from_str, equality, konst, serde]",
            "without = [clone, debug, display, from_str, Eq, hash, konst]",
        ] {
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_ok(), "{input}: {:?}", this.err());
        }
    }

    #[test]
    fn rejects_rel_friend() {
        let input = "friend = Rel for Self";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "text always compares with itself; remove the `Rel` friend",
            "{input}",
        );
    }

    #[test]
    fn rejects_rel_beside_make() {
        let input = "mapped = Make + Rel for convert(Self)";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "text always compares with itself; remove the `Rel` friend",
            "{input}",
        );
    }

    #[test]
    fn repeated_part_is_rejected_at_the_repetition() {
        let input = "without = [display, clone, Display]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated part", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("Display").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_duplicate_make_friends_for_source() {
        let input =
            "mapped = [Make for first(Source), Make for second(Source)]";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated friend", "{input}");
        assert_eq!(
            error.span().start().column,
            input.rfind("Source").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn reporting_error_emits_no_is_valid() {
        let input = "len = 1..=8, error = TagError";
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_str::<syn::ItemStruct>("struct Tag(String);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(config.unwrap(), item.unwrap());
        assert!(expansion.is_ok(), "{input}");

        let emitted = expansion.unwrap().to_string();

        assert!(!emitted.contains("fn is_valid"), "{input}: {emitted}");
    }
}

#[cfg(test)]
mod owners {
    use crate::typ::text::cfg::Cfg;
    use crate::typ::text::maker::ekran;

    /// The error of expanding `source` under `input`, and the column of
    /// its span.
    fn owner_error(
        input: &str,
        source: &str,
    ) -> (String, usize) {
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(config.unwrap(), item.unwrap());
        assert!(expansion.is_err(), "{input}: {source}");
        let error = expansion.unwrap_err();
        return (error.to_string(), error.span().start().column);
    }

    #[test]
    fn unknown_field_type_names_the_owners() {
        let source = "struct Tag(Rc<str>);";
        let (message, column) = owner_error("", source);
        assert_eq!(
            message,
            "expected a tuple struct with exactly one String, Box<str>, \
            Arc<str>, or &'static str field",
        );
        assert_eq!(column, source.find("Rc").unwrap(), "{source}");
    }

    #[test]
    fn static_str_rejects_from_str() {
        let input = "overlay = from_str";
        let (message, column) = owner_error(input, "struct Tag(&'static str);");
        assert_eq!(
            message,
            "`&'static str` text cannot implement `FromStr`: the input does \
            not live for `'static`",
        );
        assert_eq!(column, input.find("from_str").unwrap(), "{input}");
    }

    #[test]
    fn static_str_rejects_parsed_beside_const_try_make() {
        let input = "parsed = u16";
        let (message, column) =
            owner_error(input, "struct Port(&'static str);");
        assert_eq!(
            message,
            "`parsed` calls `FromStr`, which is not const, and a `&'static \
            str` text's `try_make` is const; write `without = konst`",
        );
        assert_eq!(column, input.find("u16").unwrap(), "{input}");
    }

    #[test]
    fn static_str_accepts_parsed_without_konst() {
        let input = "parsed = u16, without = konst";
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let source = "struct Port(&'static str);";
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(config.unwrap(), item.unwrap());
        assert!(expansion.is_ok(), "{input}");
    }

    #[cfg(all(test, feature = "nightly"))]
    mod nightly_on {
        use super::*;

        #[test]
        fn string_rejects_parsed_beside_const_try_make() {
            let input = "parsed = u16";
            let (message, column) = owner_error(input, "struct Port(String);");
            assert_eq!(
                message,
                "`parsed` calls `FromStr`, which is not const, and a `String` \
                text's `try_make` is const; write `without = konst`",
            );
            assert_eq!(column, input.find("u16").unwrap(), "{input}");
        }
    }
}

#[cfg(test)]
mod typekin_friends {
    use crate::typ::text::cfg::Cfg;
    use crate::typ::text::maker::ekran;

    /// The error of expanding `Name(String)` under `input`.
    fn expansion_error(input: &str) -> String {
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_str::<syn::ItemStruct>("struct Name(String);");
        let expansion = ekran(config.unwrap(), item.unwrap());
        assert!(expansion.is_err(), "{input}");
        return expansion.unwrap_err().to_string();
    }

    #[test]
    fn primitive_friend_is_rejected() {
        let error = expansion_error("friend = Make for u8");

        assert_eq!(
            error,
            "`u8` is no text; use `mapped = Make for function(u8)`",
        );
    }

    #[test]
    fn self_friend_is_rejected() {
        let input = "domain = {\"a\"}, friend = Make for Name";
        let error = expansion_error(input);

        assert_eq!(
            error,
            "a type always admits its own values; remove this friend",
        );
    }
}

#[cfg(test)]
mod functions {
    use crate::typ::text::cfg::Cfg;

    fn error(input: &str) -> String {
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
        return parsed.unwrap_err().to_string();
    }

    #[test]
    fn unqualified_function_is_no_text_domain() {
        assert_eq!(
            error("domain = is_slug(_)"),
            "a text `domain` is a set of literals, `{\"tcp\", \"udp\"}`, or \
            functions joined by `&`, `self::is_slug(_)`",
        );
    }

    #[test]
    fn functions_join_by_intersection_alone() {
        assert_eq!(
            error("domain = self::a(_) | self::b(_)"),
            "expected `&` between functions",
        );
    }

    #[test]
    fn function_argument_is_the_value_alone() {
        assert_eq!(
            error("domain = self::a(_, 1)"),
            "a function takes the value and nothing else: `self::a(_)`",
        );
    }

    #[test]
    fn named_error_rejects_two_functions_of_one_name() {
        let input = "domain = self::is_short(_) & other::is_short(_), \
            error = NameError";
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_quote! { struct Name(String); };
        let expansion = crate::typ::text::maker::ekran(config.unwrap(), item);
        assert!(expansion.is_err(), "{input}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "the error has a variant named after each function, and \
            `IsShort` would be there twice; rename the function",
        );
    }

    /// `_1` would become the variant `1`, and `self_` the variant `Self`.
    #[test]
    fn named_error_keeps_a_function_name_that_makes_no_variant() {
        let input = "domain = self::_1(_) & self::self_(_), \
            error = NameError";
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_quote! { struct Name(String); };
        let expansion = crate::typ::text::maker::ekran(config.unwrap(), item);
        assert!(expansion.is_ok(), "{input}: {:?}", expansion.err());

        let expansion = expansion.unwrap().to_string();
        assert!(expansion.contains("NameError :: _1"), "{expansion}");
        assert!(expansion.contains("NameError :: self_"), "{expansion}");
    }

    #[test]
    fn message_rejects_a_backtick_at_the_key() {
        let input = r#"domain = self::a(_), message = "not a `name`""#;
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
        let error = parsed.unwrap_err();
        assert_eq!(
            error.to_string(),
            "failure messages never contain a quote or a backtick; remove '`'",
        );
        assert_eq!(
            error.span().start().column,
            input.find(r#""not"#).unwrap(),
            "{input}",
        );
    }
}
