#[cfg(test)]
mod configuration {
    use crate::duration::Cfg;

    /// The error of parsing `input`, at the column of `at` in it.
    fn parse_error(
        input: &str,
        at: &str,
    ) -> String {
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();
        assert_eq!(
            error.span().start().column,
            input.find(at).unwrap(),
            "{input}",
        );
        return error.to_string();
    }

    #[test]
    fn requires_a_unit() {
        let input = "domain = 1..=9";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();
        assert_eq!(
            error.to_string(),
            "`duration` needs `unit = ...`: expected `nanos`, `micros`, \
            `millis`, `secs`, `mins`, or `hours`",
        );
    }

    #[test]
    fn rejects_an_unknown_unit() {
        let input = "unit = days";
        let error = parse_error(input, "days");
        assert_eq!(
            error,
            "expected `nanos`, `micros`, `millis`, `secs`, `mins`, or `hours`",
        );
    }

    #[test]
    fn rejects_a_duplicated_unit() {
        let input = "unit = secs, unit = mins";
        let error = parse_error(input, "unit = mins");
        assert_eq!(error, "duplicated arg");
    }

    #[test]
    fn names_an_unsupported_key() {
        let input = "unit = secs, valid = is_short";
        let error = parse_error(input, "valid");
        assert_eq!(error, "`duration` does not support `valid`");
    }

    #[test]
    fn names_an_unsupported_wrapper_wide_key() {
        let input = "unit = secs, panic_at = nothing";
        let error = parse_error(input, "panic_at");
        assert_eq!(error, "`duration` does not support `panic_at`");
    }

    #[test]
    fn rejects_an_unknown_key() {
        let input = "unit = secs, scale = 2";
        let error = parse_error(input, "scale");
        assert_eq!(error, "unknown attribute");
    }

    #[test]
    fn rejects_an_integral_flag() {
        let input = "unit = secs, with = core_int";
        let error = parse_error(input, "core_int");
        assert_eq!(error, "unknown flag");
    }

    #[test]
    fn rejects_a_konst_flag() {
        let input = "unit = secs, with = konst_value";
        let error = parse_error(input, "konst_value");
        assert_eq!(error, "unknown flag");
    }

    #[test]
    fn rejects_a_friend_without_capabilities() {
        let input = "unit = secs, friend = _(Duration) -> []";
        let error = parse_error(input, "Duration");
        assert_eq!(
            error,
            "a duration friend without capabilities generates nothing; \
            declare `-> Make`, `-> Rel`, or both",
        );
    }

    #[test]
    fn rejects_a_math_friend() {
        let input = "unit = secs, friend = _(Duration) -> Math";
        let error = parse_error(input, "Math");
        assert_eq!(
            error,
            "unknown duration capability; duration friends are `Make` or \
            `Rel`",
        );
    }

    #[test]
    fn rejects_a_typekin_friend() {
        let input = "unit = secs, friend = typekin _(Secs) -> Make";
        let error = parse_error(input, "typekin");
        assert_eq!(error, "`typekin` friends need an integer or text target");
    }

    #[test]
    fn rejects_itself_as_a_friend() {
        let input = "unit = secs, friend = _(Self) -> Rel";
        let error = parse_error(input, "Self");
        assert_eq!(
            error,
            "a duration always compares with itself and builds from itself; \
            remove the friend",
        );
    }
}

#[cfg(test)]
mod expansion {
    use crate::duration::{
        Cfg,
        ekran,
    };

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

    const SHAPE: &str =
        "expected a tuple struct with exactly one `core::time::Duration` field";

    #[test]
    fn rejects_a_field_of_another_type() {
        let source = "struct Timeout(u64);";
        let error = expansion_error("unit = secs", source);
        assert_eq!(error.to_string(), SHAPE);
        assert_eq!(error.span().start().column, source.find("u64").unwrap());
    }

    #[test]
    fn rejects_a_duration_of_another_crate() {
        let source = "struct Timeout(chrono::Duration);";
        let error = expansion_error("unit = secs", source);
        assert_eq!(error.to_string(), SHAPE);
    }

    #[test]
    fn rejects_two_fields() {
        let source = "struct Timeout(Duration, Duration);";
        let error = expansion_error("unit = secs", source);
        assert_eq!(error.to_string(), SHAPE);
    }

    #[test]
    fn rejects_named_fields() {
        let source = "struct Timeout { value: Duration }";
        let error = expansion_error("unit = secs", source);
        assert_eq!(error.to_string(), SHAPE);
    }

    #[test]
    fn rejects_a_visible_field() {
        let source = "struct Timeout(pub Duration);";
        let error = expansion_error("unit = secs", source);
        assert_eq!(
            error.to_string(),
            "the field of a duration must be private: a visible field could \
            hold a duration the domain rejects",
        );
        assert_eq!(error.span().start().column, source.find("pub").unwrap());
    }

    #[test]
    fn rejects_generics() {
        let source =
            "struct Timeout<T>(Duration, core::marker::PhantomData<T>);";
        let error = expansion_error("unit = secs", source);
        assert_eq!(
            error.to_string(),
            "duration does not support generic structs"
        );
    }

    #[test]
    fn rejects_a_derived_default_at_the_derive() {
        let source = "#[derive(Debug, Default)] struct Timeout(Duration);";
        let error = expansion_error("unit = secs", source);
        assert_eq!(
            error.to_string(),
            "a derived `Default` builds a zero `Duration` without validation; \
            `duration` generates no `Default`",
        );
        assert_eq!(
            error.span().start().column,
            source.find("Default").unwrap(),
        );
    }

    #[test]
    fn rejects_the_type_itself_as_a_friend() {
        let input = "unit = secs, friend = _(Timeout) -> Rel";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "a duration always compares with itself and builds from itself; \
            remove the friend",
        );
    }

    #[test]
    fn rejects_minutes_beyond_a_duration() {
        let input = "unit = mins, domain = 1..";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "the domain admits more mins than a Duration holds, \
            307445734561825860; bound it with `..=307445734561825860`",
        );
        assert_eq!(error.span().start().column, input.find("1..").unwrap());
    }

    #[test]
    fn rejects_hours_beyond_a_duration() {
        let input = "unit = hours, domain = 1..=5124095576030432";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "the domain admits more hours than a Duration holds, \
            5124095576030431; bound it with `..=5124095576030431`",
        );
    }

    #[test]
    fn rejects_hours_of_an_unbounded_domain() {
        let input = "unit = hours, domain = count_ones in {3}";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "a Duration holds at most 5124095576030431 hours, and typekin \
            cannot bound this domain: the domain of Timeout uses count_ones, \
            which is opaque to subdomain proofs",
        );
    }

    #[test]
    fn rejects_a_domain_admitting_every_count() {
        let input = "unit = secs, domain = 0..";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "domain admits every u64 value; remove the domain",
        );
    }

    #[test]
    fn lit_macro_needs_konst() {
        let input = "unit = secs, domain = 1.., konst = none, with = lit_macro";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "`lit_macro` needs a const `try_from_count`; remove `konst = \
            none` or add `without = lit_macro`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("lit_macro").unwrap(),
        );
    }

    #[test]
    fn lit_name_needs_the_literal_macro() {
        let input = "unit = secs, lit_name = wait";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(error.to_string(), "`lit_name` needs the literal macro");
        assert_eq!(error.span().start().column, input.find("wait").unwrap());
    }

    #[test]
    fn domain_consts_need_a_domain_at_the_flag() {
        let input = "unit = secs, with = domain_consts";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "`domain_consts` publishes the domain, but there is none; add a \
            `domain` or remove `with = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("domain_consts").unwrap(),
        );
    }

    #[test]
    fn domain_consts_do_not_publish_the_implicit_bound() {
        let input = "unit = mins, with = domain_consts";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "`domain_consts` publishes the domain, but there is none; add a \
            `domain` or remove `with = domain_consts`",
        );
    }

    #[test]
    fn domain_consts_reject_an_opaque_domain_at_the_domain() {
        let input = "unit = millis, domain = count_ones in {3}";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "`MIN` and `MAX` need the smallest and the largest valid value at \
            expansion time, but the domain uses `count_ones`; add \
            `without = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("count_ones").unwrap(),
        );
    }

    #[test]
    fn domain_consts_reject_an_opaque_domain_at_the_flag() {
        let input =
            "unit = millis, domain = count_ones in {3}, with = domain_consts";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "`MIN` and `MAX` need the smallest and the largest valid value at \
            expansion time, but the domain uses `count_ones`; replace \
            `with = domain_consts` by `without = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("domain_consts").unwrap(),
        );
    }

    #[test]
    fn from_count_clamped_rejects_a_holed_domain_at_the_flag() {
        let input = "unit = secs, domain = 1..=10 | 20..=30, \
            with = fn_from_count_clamped";
        let error = expansion_error(input, "struct Timeout(Duration);");
        assert_eq!(
            error.to_string(),
            "`from_count_clamped` clamps into a domain that is one interval, \
            but the domain is not one interval; remove \
            `with = fn_from_count_clamped`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("fn_from_count_clamped").unwrap(),
        );
    }
}
