#[cfg(test)]
mod tests {
    use crate::typ::text::cfg::Cfg;
    use crate::typ::text::maker::ekran;

    /// The error of parsing `input`.
    fn parse_error(input: &str) -> syn::Error {
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_err(), "{input}");
        return config.err().unwrap();
    }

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

    /// The column of the `nth` occurrence of `needle` in `input`.
    fn column(
        input: &str,
        needle: &str,
        nth: usize,
    ) -> usize {
        return input.match_indices(needle).nth(nth).unwrap().0;
    }

    #[test]
    fn rejects_an_unknown_class() {
        let input = "chars = [ascii_letters]";
        let error = parse_error(input);

        assert!(
            error
                .to_string()
                .starts_with("expected `ascii`, `ascii_alphabetic`"),
            "{error}",
        );
        assert_eq!(
            error.span().start().column,
            column(input, "ascii_letters", 0)
        );
    }

    #[test]
    fn rejects_an_empty_chars_list() {
        let input = "chars = []";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`chars` lists at least one character or class",
        );
    }

    #[test]
    fn rejects_an_empty_forbid_list() {
        let input = "forbid = []";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`forbid` lists at least one character or class",
        );
    }

    #[test]
    fn rejects_a_duplicated_character_at_the_second() {
        let input = "chars = ['a', 'a']";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "duplicated `'a'`");
        assert_eq!(error.span().start().column, column(input, "'a'", 1));
    }

    #[test]
    fn rejects_a_duplicated_class() {
        let input = "forbid = [ascii_digit, ascii_digit]";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "duplicated `ascii_digit`");
    }

    #[test]
    fn rejects_a_character_already_in_a_class() {
        let input = "chars = [ascii_lowercase, 'a']";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "`'a'` is already in `ascii_lowercase`");
        assert_eq!(error.span().start().column, column(input, "'a'", 0));
    }

    #[test]
    fn rejects_a_character_before_the_first_class_holding_it() {
        let input = "chars = ['a', ascii_alphanumeric, ascii_lowercase]";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`'a'` is already in `ascii_alphanumeric`",
        );
        assert_eq!(error.span().start().column, column(input, "'a'", 0));
    }

    #[test]
    fn rejects_a_class_inside_another() {
        let input = "chars = [ascii_digit, ascii_alphanumeric]";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`ascii_digit` is already in `ascii_alphanumeric`",
        );
    }

    #[test]
    fn rejects_allow_without_forbid() {
        let input = "allow = '\\t'";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`allow` lists exceptions to `forbid`; add `forbid` or remove \
            `allow`",
        );
    }

    #[test]
    fn rejects_allow_of_a_character_forbid_does_not_list() {
        let input = "forbid = ascii_control, allow = ['\\t', 'x']";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`'x'` is not in `forbid`; `allow` lists exceptions to it",
        );
        assert_eq!(error.span().start().column, column(input, "'x'", 0));
    }

    #[test]
    fn rejects_forbid_of_a_character_chars_does_not_allow() {
        let input = "chars = ascii_digit, forbid = 'a'";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`'a'` is not in `chars`; `forbid` would reject nothing",
        );
    }

    #[test]
    fn rejects_forbid_that_allow_cancels() {
        let input = "forbid = 'a', allow = 'a'";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`forbid` rejects nothing the other constraints admit; remove it",
        );
        assert_eq!(error.span().start().column, column(input, "'a'", 0));
    }

    #[test]
    fn rejects_case_that_rejects_nothing() {
        let input = "chars = ascii_digit, case = lower";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`case = lower` rejects nothing the other constraints admit; \
            remove it",
        );
        assert_eq!(error.span().start().column, column(input, "lower", 0));
    }

    #[test]
    fn rejects_an_unknown_case() {
        let input = "case = title";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "expected `lower` or `upper`");
    }

    #[test]
    fn rejects_constraints_that_admit_no_character() {
        let input = "chars = ['a', 'B'], forbid = ascii_alphabetic";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "the character constraints admit no character, only the empty \
            text",
        );
    }

    #[test]
    fn rejects_a_forbid_member_wholly_in_allow() {
        let input = "forbid = ['a', 'b'], allow = 'a'";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`'a'` is in `allow`; `forbid` would reject nothing",
        );
        assert_eq!(error.span().start().column, column(input, "'a'", 0));
    }

    #[test]
    fn rejects_a_forbid_member_allowed_wherever_chars_admits_it() {
        let input = "chars = ['a', '1'], forbid = [ascii_alphabetic, \
            ascii_digit], allow = 'a'";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`ascii_alphabetic` is in `allow` wherever `chars` admits it; \
            `forbid` would reject nothing",
        );
        assert_eq!(
            error.span().start().column,
            column(input, "ascii_alphabetic", 0),
        );
    }

    #[test]
    fn rejects_a_chars_member_that_forbid_removes() {
        let input = "chars = [ascii_lowercase, 'A'], forbid = 'A'";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`'A'` is rejected by `forbid`; `chars` would admit nothing by it",
        );
        assert_eq!(error.span().start().column, column(input, "'A'", 0));
    }

    #[test]
    fn rejects_a_chars_member_that_case_removes() {
        let input = "chars = [ascii_digit, 'A'], case = lower";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`'A'` is rejected by `case = lower`; `chars` would admit nothing \
            by it",
        );
        assert_eq!(error.span().start().column, column(input, "'A'", 0));
    }

    #[test]
    fn rejects_a_chars_member_that_forbid_and_case_remove_together() {
        let input = "chars = [ascii_digit, ascii_alphabetic], \
            forbid = ascii_lowercase, case = lower";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`ascii_alphabetic` is rejected by `forbid` and `case = lower` \
            together; `chars` would admit nothing by it",
        );
        assert_eq!(
            error.span().start().column,
            column(input, "ascii_alphabetic", 0),
        );
    }

    #[test]
    fn keeps_a_chars_member_that_forbid_removes_only_in_part() {
        let input = "chars = [ascii_digit, ascii_alphabetic], forbid = 'x'";
        let config = syn::parse_str::<Cfg>(input);

        assert!(config.is_ok(), "{input}");
    }

    #[test]
    fn rejects_an_empty_length_range() {
        let input = "len = 5..5";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "`len = 5..5` admits no length");
    }

    #[test]
    fn rejects_an_inverted_length_range() {
        let input = "len = 5..=3";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "`len = 5..=3` admits no length");
    }

    #[test]
    fn rejects_an_exclusive_range_ending_at_zero() {
        let input = "len = ..0";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "`len = ..0` admits no length");
    }

    #[test]
    fn rejects_a_length_range_from_zero() {
        let input = "len = 0..";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`len = 0..` admits every length; remove it",
        );
    }

    #[test]
    fn rejects_an_unbounded_length_range() {
        let input = "len = ..";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`len = ..` admits every length; remove it",
        );
    }

    #[test]
    fn rejects_a_length_set_expression() {
        let input = "len = 1..3 | 5..";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`len` is one range of byte lengths, such as `1..=64` or `..256`",
        );
    }

    #[test]
    fn rejects_a_negative_length() {
        let input = "len = -1..3";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "a `len` bound is a non-negative integer literal",
        );
    }

    #[test]
    fn rejects_a_bound_of_another_type() {
        let input = "len = 1u8..3";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "a `len` bound is a non-negative integer literal",
        );
    }

    #[test]
    fn accepts_a_usize_bound() {
        let input = "len = 1usize..=3";
        let config = syn::parse_str::<Cfg>(input);

        assert!(config.is_ok(), "{input}");
    }

    #[test]
    fn rejects_a_duplicated_len() {
        let input = "len = 1.., len = ..9";
        let error = parse_error(input);

        assert_eq!(error.to_string(), "duplicated arg");
    }

    #[test]
    fn rejects_len_after_domain() {
        let input = r#"domain = {"a"}, len = 1.."#;
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "this `domain` lists every value; it cannot be combined with `len`, \
            `chars`, `forbid`, `allow`, `case`, or `parsed`",
        );
        assert_eq!(error.span().start().column, column(input, "1..", 0));
    }

    #[test]
    fn rejects_domain_after_parsed() {
        let input = r#"parsed = u8, domain = {"1"}"#;
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "this `domain` lists every value; it cannot be combined with `len`, \
            `chars`, `forbid`, `allow`, `case`, or `parsed`",
        );
        assert_eq!(error.span().start().column, column(input, "{", 0));
    }

    #[test]
    fn rejects_parsed_of_a_reference() {
        let input = "parsed = &str";
        let error = parse_error(input);

        assert_eq!(
            error.to_string(),
            "`parsed` takes the path of a `FromStr` type",
        );
    }

    #[test]
    fn default_rejects_len_without_the_empty_text() {
        let input = "len = 1..";
        let source = "#[derive(Default)] struct Name(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`Default` builds \"\", which `len` does not admit; remove \
            `Default`",
        );
        assert_eq!(error.span().start().column, column(source, "Default", 0));
    }

    #[test]
    fn default_rejects_parsed() {
        let input = "parsed = u8";
        let source = "#[derive(Default)] struct Count(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`Default` cannot be derived with `parsed`; use \
            `with = default_or_panic` for a `Default` that panics when \"\" \
            does not parse, or implement `Default` by hand",
        );
    }

    #[test]
    fn default_or_panic_rejects_len_without_the_empty_text() {
        let input = "len = 1.., parsed = u8, with = default_or_panic";
        let source = "struct Count(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` would always panic: `len` does not admit \"\"",
        );
    }

    #[test]
    fn default_or_panic_rejects_declarative_constraints_alone() {
        let input = "chars = ascii_digit, with = default_or_panic";
        let source = "struct Digits(String);";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` is for functions in the `domain` and for `parsed`; the \
            validation admits \"\", so use `#[derive(Default)]`",
        );
    }
}
