#[cfg(test)]
mod tests {
    use crate::text::maker::{
        Cfg,
        ekran,
    };
    use crate::zmachinery::zz_lib::Konsts;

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
    fn rejects_unknown_enforcement() {
        let input = "enforcement = loose";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
    }

    #[test]
    fn rejects_unsafe_code_at_the_key() {
        let input = "unsafe_code = deny";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "`text` does not support `unsafe_code`");
        assert_eq!(
            error.span().start().column,
            input.find("unsafe_code").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn default_rejects_a_validation_callback_at_the_derive() {
        let input = "valid = is_slug";
        let source = "#[derive(Clone, Default)] struct Slug(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`Default` cannot be derived with a `valid` callback; use \
            `with = default_or_panic` for a `Default` that panics when \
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
        let input = "valid = is_slug, with = default_or_panic";
        let source = "#[derive(Default)] struct Slug(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`with = default_or_panic` generates `Default`; remove \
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
        let input = "with = default_or_panic";
        let source = "struct Note(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` is for `valid` callbacks and `parsed`; the \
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
        let input = r#"domain = {"", "draft"}, with = default_or_panic"#;
        let source = "struct Tag(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` is for `valid` callbacks and `parsed`; the \
            validation admits \"\", so use `#[derive(Default)]`",
        );
    }

    #[test]
    fn default_or_panic_rejects_a_domain_without_the_empty_text() {
        let input = r#"domain = {"draft"}, with = default_or_panic"#;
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
    fn rejects_multiple_single_explicit_friends() {
        let input = "
            friend = convert(Source) -> Make,
            convert(Other) -> Make
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_multiple_single_implicit_friends() {
        let input = "
            friend = _(Source) -> Rel,
            _(Other) -> Rel
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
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
            valid = is_slug
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_conversion_without_source() {
        let input = "
            friend = convert() -> Make
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_conversion_without_capabilities() {
        let input = "
            friend = convert(Source) ->
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_friend_without_capabilities_at_its_source() {
        let input = "friend = convert(Source)";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a text friend without capabilities generates nothing; declare \
            `conversion(Type) -> Make`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("Source").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_non_identifier_friend_capability() {
        let input = "
            friend = convert(Source) -> [Make, 1]
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_unknown_attribute_after_implicit_friend() {
        let input = "
            friend = typekin _(Source) -> [Make],
            unknown = true
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_duplicate_friends_after_implicit_friend() {
        let input = "
            friend = typekin _(Source) -> Make,
            friend = []
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_duplicate_error_configuration() {
        let error =
            syn::parse_str::<Cfg>("konst = none, error = (), error = ()")
                .expect_err("error configuration may occur only once");

        assert_eq!(error.to_string(), "duplicated arg");
    }

    #[test]
    fn error_rejects_a_path() {
        let it = "konst = none, valid = is_slug, error = errors::SlugError";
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
        let input = "konst = none, error = NameError";
        let source = "struct Name(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`error = NameError` needs something to reject: a `domain`, \
            `len`, `chars`, `forbid`, `case`, `parsed`, or a `valid` callback",
        );
        assert_eq!(
            error.span().start().column,
            input.find("NameError").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_duplicate_literal_membership() {
        let input = r#"domain = {"draft", "draft"}"#;
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_equivalent_duplicate_literal_membership() {
        let input = r#"domain = {"é", "\u{e9}"}"#;
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn defaults_owned_text_konst_to_stable() {
        let input = "valid = is_slug";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_ok(), "{input}");
        let config = parsed.unwrap();

        assert_eq!(
            config.konst,
            crate::zmachinery::zz_lib::Konst::Stable,
            "{input}"
        );
        assert!(!config.konst_for(&[Konsts::Text]), "{input}");
    }

    #[test]
    fn stable_konst_keeps_owned_text_operations_non_const() {
        let input = "konst = stable";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_ok(), "{input}");
        let config = parsed.unwrap();

        assert!(!config.konst_for(&[Konsts::Text]), "{input}");
    }

    #[test]
    fn rejects_boolean_konst_modes() {
        let error = syn::parse_str::<Cfg>("konst = false")
            .expect_err("boolean konst values are no longer accepted");
        assert_eq!(
            error.to_string(),
            "expected `none`, `stable`, or `nightly`",
        );
    }

    #[test]
    fn rejects_integral_only_const_flag() {
        let result = syn::parse_str::<Cfg>("with = konst_add");
        let error = result.unwrap_err();

        assert_eq!(error.to_string(), "unknown flag");
    }

    #[test]
    fn specific_const_disables_take_precedence_over_text_families() {
        let input = "
            konst = none,
            with = konst_text,
            without = [konst_text_access, konst_from]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_ok(), "{input}");
        let config = parsed.unwrap();

        assert!(
            !config.konst_for(&[
                Konsts::TextAccess,
                Konsts::Text
            ]),
            "{input}",
        );
        assert!(
            !config.konst_for(&[
                Konsts::From,
                Konsts::Text
            ]),
            "{input}",
        );
        assert!(
            config.konst_for(&[
                Konsts::Friendship,
                Konsts::Text
            ]),
            "{input}"
        );
    }

    #[test]
    fn conflicting_const_flags_report_the_second_setting() {
        let input = "without = konst_text_access, with = konst_text_access";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "flag specified in both `with` and `without`",
            "{input}",
        );
        assert_eq!(
            error.span().start().column,
            input.rfind("konst_text_access").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn unknown_flag_precedes_a_later_duplicate() {
        let input = "with = [not_a_flag, display, display]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "unknown flag", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("not_a_flag").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn function_removal_rejects_with() {
        let input = "with = fn_len";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`fn_len` only removes the generated `len`; write `without = \
            fn_len`",
            "{input}",
        );
    }

    #[test]
    fn removing_an_ungenerated_function_reports_its_flag() {
        let input = "without = [fn_len, fn_floor]";
        let source = "struct Name(String);";
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion =
            crate::text::maker::ekran(config.unwrap(), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`fn_floor` removes nothing: no generated function `floor`",
            "{input}",
        );
        assert_eq!(
            error.span().start().column,
            input.find("fn_floor").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_callbacks_and_literal_membership() {
        let input = r#"konst = none, valid = is_slug, domain = {"draft"}"#;
        assert!(
            syn::parse_str::<Cfg>(input)
                .expect_err("validation modes must be exclusive")
                .to_string()
                .contains("`valid` and `domain` cannot be used together"),
            "{input}",
        );
    }

    #[test]
    fn rejects_literal_membership_and_callbacks() {
        let input = r#"konst = none, domain = {"draft"}, valid = is_slug"#;
        assert!(
            syn::parse_str::<Cfg>(input)
                .expect_err("validation modes must be exclusive")
                .to_string()
                .contains("`valid` and `domain` cannot be used together"),
            "{input}",
        );
    }

    #[test]
    fn rejects_unbraced_literal_membership() {
        let input = r#"domain = "draft""#;
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_expression_literal_membership() {
        let input = r#"domain = {concat!("dra", "ft")}"#;
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_non_string_literal_membership() {
        let input = r#"domain = {"draft", 1}"#;
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_string_validation_callback() {
        let input = r#"valid = "is_slug""#;
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_non_path_validation_callback_in_list() {
        let input = r#"valid = [is_slug, "is_not_reserved"]"#;
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_closure_validation_callback() {
        let input = "valid = |value| true";
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_implicit_make_friend() {
        let input = "friend = [_(Source) -> Make]";
        syn::parse_str::<Cfg>(input)
            .expect_err("Make friends must provide an owning conversion");
    }

    #[test]
    fn rejects_unknown_attribute() {
        let input = "unknown = true";
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_deref_mut_flag() {
        let input = "with = [deref_mut]";
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn rejects_rel_friend() {
        let input = "friend = [_(Self) -> [Rel]]";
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
        let input = "friend = convert(Self) -> [Make, Rel]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "text always compares with itself; remove the `Rel` friend",
            "{input}",
        );
    }

    #[test]
    fn rejects_math_friend_capability() {
        let input = "friend = [convert(Source) -> Math]";
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }

    #[test]
    fn duplicate_flags_report_the_repeated_identifier() {
        let input = "with = [display, display, not_a_flag]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated flags", "{input}");
        assert_eq!(
            error.span().start().column,
            input.rfind("display").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_duplicate_make_friends_for_source() {
        let input =
            "friend = [first(Source) -> [Make], second(Source) -> Make]";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated text friend", "{input}");
        assert_eq!(
            error.span().start().column,
            input.rfind("Source").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_untyped_make_friend() {
        let input = "friend = [_ -> Make]";
        assert!(syn::parse_str::<Cfg>(input).is_err(), "{input}");
    }
}

#[cfg(test)]
mod owners {
    use crate::text::maker::{
        Cfg,
        ekran,
    };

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
        let input = "with = from_str";
        let (message, column) = owner_error(input, "struct Tag(&'static str);");
        assert_eq!(
            message,
            "`&'static str` text cannot implement `FromStr`: the input does \
            not live for `'static`",
        );
        assert_eq!(column, input.find("from_str").unwrap(), "{input}");
    }

    #[test]
    fn arc_str_rejects_const_reads() {
        let input = "with = konst_text_access";
        let (message, column) = owner_error(input, "struct Tag(Arc<str>);");
        assert_eq!(
            message,
            "`Arc<str>` text cannot have `konst_text_access`: reading an \
            `Arc<str>` is not const",
        );
        assert_eq!(column, input.find("konst_text_access").unwrap(), "{input}");
    }

    #[test]
    fn box_str_rejects_const_ingress() {
        let input = "with = konst_text";
        let (message, _) = owner_error(input, "struct Tag(Box<str>);");
        assert_eq!(
            message,
            "`Box<str>` text cannot have `konst_text`: a `Box<str>` has no \
            const destructor",
        );
    }

    #[test]
    fn box_str_rejects_const_default() {
        let input = "with = konst_default";
        let (message, _) = owner_error(input, "struct Tag(Box<str>);");
        assert_eq!(
            message,
            "`Box<str>` text cannot have `konst_default`: a `Box<str>` has \
            no const destructor",
        );
    }

    #[test]
    fn string_rejects_stable_const_try_make() {
        let input = "with = konst_try_make";
        let (message, _) = owner_error(input, "struct Tag(String);");
        assert_eq!(
            message,
            "`String` text cannot have `konst_try_make`: a `String` has no \
            const destructor on stable; its `try_make` is const by \
            `konst_text`",
        );
    }

    #[test]
    fn static_str_rejects_parsed_beside_const_try_make() {
        let input = "parsed = u16";
        let (message, column) =
            owner_error(input, "struct Port(&'static str);");
        assert_eq!(
            message,
            "`parsed` calls `FromStr`, which is not const, and a `&'static \
            str` text's `try_make` is const by `konst_try_make`; add \
            `without = konst_try_make`",
        );
        assert_eq!(column, input.find("u16").unwrap(), "{input}");
    }

    #[test]
    fn static_str_accepts_parsed_without_const_try_make() {
        let input = "parsed = u16, without = konst_try_make";
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let source = "struct Port(&'static str);";
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(config.unwrap(), item.unwrap());
        assert!(expansion.is_ok(), "{input}");
    }
}

#[cfg(test)]
mod typekin_friends {
    use crate::text::maker::{
        Cfg,
        ekran,
    };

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
    fn via_friend_is_rejected() {
        let input = "friend = typekin _(Source) via Color -> Make";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`via` friends need an integer target",
            "{input}",
        );
    }

    #[test]
    fn explicit_conversion_is_rejected() {
        let input = "friend = typekin conv(Source) -> Make";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "a `typekin` friend converts through the source's raw value; \
            write `_(Source)`",
            "{input}",
        );
    }

    #[test]
    fn friend_without_make_is_rejected() {
        let input = "friend = typekin _(Self) -> Rel";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`typekin` changes how `Make` constructs; give the friend \
            `Make`, `Math` or `Bit`",
            "{input}",
        );
    }

    #[test]
    fn self_friend_is_rejected() {
        let input = "domain = {\"a\"}, friend = typekin _(Name) -> Make";
        let error = expansion_error(input);

        assert_eq!(
            error,
            "a type always admits its own values; remove `typekin`",
        );
    }
}

#[cfg(test)]
mod reasons {
    use crate::text::maker::Cfg;

    #[test]
    fn reason_callbacks_name_the_same_reason_type() {
        let input = "valid = [a -> Reason, b -> Other]";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
        let error = parsed.unwrap_err();
        assert_eq!(
            error.to_string(),
            "every reason callback of a text type names the same reason \
            type, which its error carries; the first names `Reason`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("Other").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn reason_callbacks_may_share_the_reason_type() {
        let input = "valid = [a -> Reason, b, c -> Reason]";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_ok(), "{input}");
    }

    #[test]
    fn message_rejects_a_backtick_at_the_key() {
        let input = r#"valid = a, message = "not a `name`""#;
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

#[cfg(test)]
mod literal_macro {
    use crate::text::maker::{
        Cfg,
        ekran,
    };

    /// The error of expanding `struct Tag(String);` under `input`.
    fn expansion_error(input: &str) -> syn::Error {
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let item = syn::parse_str::<syn::ItemStruct>("struct Tag(String);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(config.unwrap(), item.unwrap());
        assert!(expansion.is_err(), "{input}");
        return expansion.unwrap_err();
    }

    #[test]
    fn parsed_rejects_lit_macro_at_the_flag() {
        let input = "parsed = u8, with = lit_macro";
        let error = expansion_error(input);

        assert_eq!(
            error.to_string(),
            "`lit_macro` checks the literal in a `const`, and `parsed` calls \
            `FromStr`, which is not const; remove `with = lit_macro`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("lit_macro").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn konst_none_rejects_lit_macro_at_the_flag() {
        let input = "len = 1.., konst = none, with = lit_macro";
        let error = expansion_error(input);

        assert_eq!(
            error.to_string(),
            "`lit_macro` needs a const literal check (`konst_text_access`); \
            remove `konst = none` or add `without = lit_macro`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("lit_macro").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn lit_name_needs_the_macro_beside_a_callback() {
        let input = "valid = is_tag, lit_name = tag_lit";
        let error = expansion_error(input);

        assert_eq!(error.to_string(), "`lit_name` needs the literal macro");
        assert_eq!(
            error.span().start().column,
            input.find("tag_lit").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn lit_path_needs_the_macro_without_lit_macro() {
        let input = "len = 1.., without = lit_macro, lit_path = crate::Tag";
        let error = expansion_error(input);

        assert_eq!(error.to_string(), "`lit_path` needs the literal macro");
    }
}
