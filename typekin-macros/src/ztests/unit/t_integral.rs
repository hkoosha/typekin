#[cfg(test)]
mod tests {
    use proc_macro2::{
        Delimiter,
        TokenTree,
    };
    use quote::format_ident;
    use syn::parse::Parser as _;

    use crate::integral::cfg::Cfg;
    use crate::integral::maker::{
        StoragePlan,
        ekran,
        ekran_with,
    };
    use crate::integral::profile::{
        Arithmetic,
        ProfileKind,
        RhsKind,
    };
    use crate::zmachinery::zz_lib::{
        Konst,
        Konsts,
    };
    use crate::zmachinery::zz_values::{
        Int,
        N,
        Op,
        Width,
    };

    fn item_expansion(
        input: &str,
        source: &str,
    ) -> proc_macro2::TokenStream {
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(config), item.unwrap());
        assert!(expansion.is_ok(), "{input}: {source}");
        return expansion.unwrap();
    }

    /// `unsafe { … }` blocks anywhere in `tokens`.
    fn unsafe_blocks(tokens: proc_macro2::TokenStream) -> usize {
        let tokens = tokens.into_iter().collect::<Vec<_>>();
        let mut count = 0;
        for (index, token) in tokens.iter().enumerate() {
            match token {
                TokenTree::Group(group) => {
                    count += unsafe_blocks(group.stream())
                }
                TokenTree::Ident(ident) if ident == "unsafe" => {
                    let block = matches!(
                        tokens.get(index + 1),
                        Some(TokenTree::Group(next))
                            if next.delimiter() == Delimiter::Brace
                    );
                    count += usize::from(block);
                }
                _ => {}
            }
        }
        return count;
    }

    fn expansion_of(input: &str) -> String {
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let expansion = ekran_with(
            format_ident!("Point"),
            format_ident!("u32"),
            Box::new(config.unwrap()),
            StoragePlan::primitive(N::U032),
            &syn::Visibility::Inherited,
        );
        assert!(expansion.is_ok(), "{input}");
        return expansion.unwrap().scoped.to_string();
    }

    fn profile_config(
        profile: ProfileKind,
        input: &str,
    ) -> syn::Result<Cfg> {
        let parser = |input: syn::parse::ParseStream| {
            return Cfg::parse_with_profile(input, profile);
        };

        return parser.parse_str(input);
    }

    fn parse_test_config(input: &str) -> Cfg {
        let result = syn::parse_str::<Cfg>(input);
        assert!(result.is_ok(), "{input}");
        return result.unwrap();
    }

    fn item_error(
        input: &str,
        source: &str,
    ) -> String {
        return item_failure(input, source).to_string();
    }

    #[test]
    fn rejects_allowed_unsafe_code_beside_lax() {
        let input = "enforcement = lax, unsafe_code = allow";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "unsafe_code = allow rests on checks that run in every build; \
            enforcement = lax runs them only with debug assertions",
        );
        assert_eq!(
            error.span().start().column,
            input.find("allow").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_unsafe_code_in_a_facet() {
        let input = "facet = int { unsafe_code = deny }";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`unsafe_code` is wrapper-wide and cannot be configured inside a \
            facet",
        );
    }

    #[test]
    fn fixed_profile_parser_rejects_profile_override() {
        let input = "konst = none, profile = wrapping";
        let this = profile_config(ProfileKind::Delta, input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "profile is selected by this macro");
        assert_eq!(error.span().start().line, 1, "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("profile").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn circular_profile_parser_treats_precedes_as_unknown() {
        let input = "precedes = true";
        let this = profile_config(ProfileKind::Circular, input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "unknown attribute");
    }

    #[test]
    fn nominal_facet_is_rejected() {
        let input = "facet = nominal { friend = raw(Source) -> Math }";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a nominal facet has no operators to select",
        );
    }

    #[test]
    fn nominal_profile_rejects_a_float_field() {
        let source = "struct Ratio(f64);";
        let tokens = source.parse::<proc_macro2::TokenStream>();
        assert!(tokens.is_ok(), "{source}");
        let this = crate::profile_kind(ProfileKind::Nominal, &tokens.unwrap());
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the nominal profile requires an integer value field",
        );
    }

    #[test]
    fn counter_facet_is_rejected() {
        let input = "facet = counter";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a counter facet has no operators to select",
        );
    }

    #[test]
    fn counter_profile_rejects_a_float_field() {
        let source = "struct Ratio(f64);";
        let tokens = source.parse::<proc_macro2::TokenStream>();
        assert!(tokens.is_ok(), "{source}");
        let this = crate::profile_kind(ProfileKind::Counter, &tokens.unwrap());
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the counter profile requires an integer value field",
        );
    }

    #[test]
    fn limit_facet_is_rejected() {
        let input = "facet = limit";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a limit facet has no operators to select",
        );
    }

    #[test]
    fn limit_profile_rejects_a_float_field() {
        let source = "struct Ratio(f64);";
        let tokens = source.parse::<proc_macro2::TokenStream>();
        assert!(tokens.is_ok(), "{source}");
        let this = crate::profile_kind(ProfileKind::Limit, &tokens.unwrap());
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the limit profile requires an integer value field",
        );
    }

    #[test]
    fn first_rejects_a_callback_at_the_callback() {
        let input = "profile = counter, valid = is_odd";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Odd(u8);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`FIRST` needs the lowest valid value at expansion time, but \
            `valid = is_odd` is opaque; add `without = first`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("is_odd").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn first_rejects_an_opaque_domain_at_the_domain() {
        let input =
            "with = first, without = domain_consts, domain = count_ones in {3}";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Three(u16);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`FIRST` needs the lowest valid value at expansion time, but \
            the domain uses `count_ones`; add `without = first`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("count_ones").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn domain_consts_reject_a_callback_at_the_flag() {
        let input = "domain = 1..=9, valid = is_odd, with = domain_consts";
        let error = item_failure(input, "struct Odd(u8);");

        assert_eq!(
            error.to_string(),
            "`MIN` and `MAX` need the smallest and the largest valid value \
            at expansion time, but `valid = is_odd` is opaque; replace \
            `with = domain_consts` by `without = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("domain_consts").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn domain_consts_reject_an_opaque_domain_at_the_flag() {
        let input = "with = domain_consts, domain = count_ones in {3}";
        let error = item_failure(input, "struct Three(u16);");

        assert_eq!(
            error.to_string(),
            "`MIN` and `MAX` need the smallest and the largest valid value \
            at expansion time, but the domain uses `count_ones`; replace \
            `with = domain_consts` by `without = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("domain_consts").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn domain_consts_reject_a_type_without_a_domain() {
        let input = "with = domain_consts";
        let error = item_failure(input, "struct Plain(u8);");

        assert_eq!(
            error.to_string(),
            "`domain_consts` publishes the domain, but there is none; add a \
            `domain` or remove `with = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("domain_consts").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn domain_consts_reject_a_callback_by_default() {
        let input = "domain = 1..=9, valid = is_odd";
        let error = item_failure(input, "struct Odd(u8);");

        assert_eq!(
            error.to_string(),
            "`MIN` and `MAX` need the smallest and the largest valid value \
            at expansion time, but `valid = is_odd` is opaque; add \
            `without = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("is_odd").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn domain_consts_reject_an_opaque_domain_by_default() {
        let input = "domain = count_ones in {3}";
        let error = item_failure(input, "struct Three(u16);");

        assert_eq!(
            error.to_string(),
            "`MIN` and `MAX` need the smallest and the largest valid value \
            at expansion time, but the domain uses `count_ones`; add \
            `without = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("count_ones").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn domain_consts_opt_out_accepts_callbacks() {
        let input = "domain = 1..=9, valid = is_odd, without = domain_consts";
        let expansion = item_expansion(input, "struct Odd(u8);").to_string();

        assert!(!expansion.contains("pub const DOMAIN"), "{expansion}");
        assert!(!expansion.contains("pub const MIN"), "{expansion}");
    }

    #[test]
    fn domain_consts_max_follows_each_pointer_width() {
        let input = "domain = 1..=4_294_967_296, without = non_zero";
        let expansion = item_expansion(input, "struct Big(usize);").to_string();
        let narrow = "# [cfg (any (target_pointer_width = \"16\" , \
            target_pointer_width = \"32\"))] # [doc = \" The largest valid \
            value.\"] pub const MAX : Self = Self (usize :: MAX) ;";
        let wide = "# [cfg (target_pointer_width = \"64\")] # [doc = \" The \
            largest valid value.\"] pub const MAX : Self = Self \
            (4294967296) ;";

        assert!(expansion.contains(narrow), "{expansion}");
        assert!(expansion.contains(wide), "{expansion}");
    }

    #[test]
    fn rejects_next_in_circular_profile() {
        let input = "
            profile = circular {},
            with = fn_next
        ";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "fn_next steps through a linear order, which circular profiles \
            lack",
        );
    }

    #[test]
    fn rejects_checked_next_in_circular_profile() {
        let input = "
            profile = circular {},
            with = fn_checked_next
        ";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "fn_checked_next steps through a linear order, which circular \
            profiles lack",
        );
    }

    #[test]
    fn rejects_first_for_floats() {
        let input = "with = first";
        let this = Cfg::parse_float.parse_str(input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "first requires an integer type");
    }

    #[test]
    fn rejects_enum_storage_for_floats() {
        let input = "domain = 0.0..=1.0, storage = enum";
        let this = Cfg::parse_float.parse_str(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "storage = enum requires an integer type"
        );
    }

    #[test]
    fn core_ascii_rejects_a_type_other_than_u8() {
        let input = "konst = none, with = core_ascii";
        let source = "struct Wide(u16);";
        let error = item_error(input, source);

        assert_eq!(error, "core_ascii requires a u8 type");
    }

    #[test]
    fn non_zero_storage_rejects_a_custom_or_panic_constructor() {
        let input = "
            konst = none,
            domain = 1..,
            without = fn_or_panic,
        ";
        let config = syn::parse_str::<Cfg>(input);
        assert!(config.is_ok(), "{input}");
        let maker = ekran_with(
            format_ident!("Point"),
            format_ident!("u32"),
            Box::new(config.unwrap()),
            StoragePlan::new(N::U032, true, false),
            &syn::Visibility::Inherited,
        );
        assert!(maker.is_err(), "{input}");
        let error = maker.err().unwrap();

        assert_eq!(
            error.to_string(),
            "nonzero storage does not support a custom or_panic constructor",
        );
    }

    #[test]
    fn rewritten_storage_requires_a_private_field() {
        let input = "domain = 1..";
        let source = "struct Code(pub u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "integral storage can only rewrite a private tuple field",
        );
    }

    #[test]
    fn enum_storage_rejects_as_ref() {
        let input = "domain = ..=100, storage = enum, with = as_ref_";
        let source = "struct Percent(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref_ cannot borrow the raw value of enum storage; use \
            `storage = default` to keep the primitive",
        );
    }

    #[test]
    fn default_enum_storage_rejects_an_explicit_as_ref() {
        let input = "domain = ..=100, with = as_ref_";
        let source = "struct Percent(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref_ cannot borrow the raw value of enum storage; use \
            `storage = default` to keep the primitive",
        );
    }

    #[test]
    fn requested_enum_storage_needs_a_domain() {
        let input = "storage = enum";
        let source = "struct Percent(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "enum storage needs a domain with one hull at every pointer width",
        );
    }

    #[test]
    fn requested_enum_storage_needs_a_private_field() {
        let input = "domain = ..=100, storage = enum";
        let source = "struct Percent(pub u8);";
        let error = item_error(input, source);

        assert_eq!(error, "enum storage needs a private value field");
    }

    #[test]
    fn requested_enum_storage_needs_a_small_hull() {
        let input = "domain = ..=5000, storage = enum";
        let source = "struct Large(u16);";
        let error = item_error(input, source);

        assert_eq!(error, "enum storage needs a hull of at most 4096 values");
    }

    #[test]
    fn storage_rejects_an_unknown_kind() {
        let input = "storage = compact";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "expected `default`, `enum`, `narrow`, `niche`, or `pattern`",
        );
    }

    #[test]
    fn storage_is_given_once() {
        let input = "domain = ..=100, storage = enum, storage = narrow";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "duplicated arg");
    }

    #[test]
    fn facet_rejects_wrapper_wide_storage_at_the_key() {
        let input = "konst = none, facet = int { storage = enum }";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`storage` is wrapper-wide and cannot be configured inside a facet",
        );
    }

    #[test]
    fn narrow_storage_needs_a_narrower_primitive() {
        let input = "domain = ..=60_000, storage = narrow";
        let source = "struct Meters(u16);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "narrow storage needs a hull that fits a narrower primitive",
        );
    }

    #[test]
    fn narrow_storage_needs_a_domain() {
        let input = "storage = narrow";
        let source = "struct Meters(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "narrow storage needs a domain with one hull at every pointer \
            width",
        );
    }

    #[test]
    fn narrow_storage_rejects_as_ref() {
        let input = "domain = ..=100, storage = narrow, with = as_ref_";
        let source = "struct Percent(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref_ cannot borrow the raw value of narrow storage; use \
            `storage = default` to keep the primitive",
        );
    }

    #[test]
    fn niche_storage_rejects_a_domain_without_zero() {
        let input = "domain = 1..=100, storage = niche";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "niche storage needs a domain that admits 0; this one excludes \
            0, so `NonZero` storage already gives `Option` its niche; remove \
            `storage = niche`",
        );
    }

    #[test]
    fn niche_storage_rejects_a_required_non_zero() {
        let input = "domain = ..=100, with = non_zero, storage = niche";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "niche storage needs a domain that admits 0; this one excludes \
            0, so `NonZero` storage already gives `Option` its niche; remove \
            `storage = niche`",
        );
    }

    #[test]
    fn niche_storage_needs_a_domain() {
        let input = "storage = niche";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "niche storage needs a domain that excludes a value at every \
            pointer width",
        );
    }

    #[test]
    fn niche_storage_rejects_a_domain_without_zero_beside_suppressed_non_zero()
    {
        let input = "domain = 1..=100, without = non_zero, storage = niche";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "niche storage needs a domain that admits 0 at every pointer \
            width",
        );
    }

    #[test]
    fn niche_storage_needs_a_private_field() {
        let input = "domain = ..=100, storage = niche";
        let source = "struct Code(pub u32);";
        let error = item_error(input, source);

        assert_eq!(error, "niche storage needs a private value field");
    }

    #[test]
    fn niche_storage_rejects_wrapping_storage() {
        let input = "profile = wrapping {}, domain = ..=100, storage = niche";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "niche storage needs a field outside `Wrapping` storage",
        );
    }

    #[test]
    fn niche_storage_rejects_a_hand_written_field_access() {
        let input = "domain = ..=100, storage = niche, \
            get_raw = Self::raw_field, hide_in = none";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(error, "niche storage needs generated field access only");
    }

    #[test]
    fn niche_storage_rejects_as_ref() {
        let input = "domain = ..=100, storage = niche, with = as_ref_";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref_ cannot borrow the raw value of niche storage; use \
            `storage = default` to keep the primitive",
        );
    }

    #[test]
    fn niche_storage_encodes_per_pointer_width() {
        let input = "domain = !{65_535, 4_294_967_295}, storage = niche";
        let source = "struct Slot(usize);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "# [cfg (target_pointer_width = \"64\")] let coded = raw . \
                wrapping_sub (65535) ;"
            ),
            "{expansion}",
        );
        assert!(
            expansion.contains(
                "# [cfg (target_pointer_width = \"32\")] let coded = ! raw ;"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn pattern_storage_needs_allowed_unsafe_code() {
        let input = "domain = ..=100, storage = pattern, unsafe_code = deny";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(error, "pattern storage needs `unsafe_code = allow`");
    }

    #[test]
    fn pattern_storage_rejects_lax() {
        let input = "domain = ..=100, storage = pattern, enforcement = lax";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "pattern storage needs `unsafe_code = allow`, which \
            `enforcement = lax` rules out",
        );
    }

    #[test]
    fn pattern_storage_needs_a_domain() {
        let input = "storage = pattern";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "pattern storage needs a domain with one hull at every pointer \
            width",
        );
    }

    #[test]
    fn pattern_storage_needs_a_private_field() {
        let input = "domain = ..=100, storage = pattern";
        let source = "struct Code(pub u32);";
        let error = item_error(input, source);

        assert_eq!(error, "pattern storage needs a private value field");
    }

    #[test]
    fn pattern_storage_needs_a_domain_narrower_than_the_raw_type() {
        let input = "domain = !{5}, storage = pattern";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "pattern storage needs a domain narrower than the raw type",
        );
    }

    #[test]
    fn pattern_storage_rejects_as_ref() {
        let input = "domain = ..=100, storage = pattern, with = as_ref_";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref_ cannot borrow the raw value of pattern storage; use \
            `storage = default` to keep the primitive",
        );
    }

    #[test]
    fn pattern_storage_writes_clone_and_comparisons_by_hand() {
        let input = "domain = ..=100, storage = pattern";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(!expansion.contains("derive"), "{expansion}");
        assert!(
            expansion.contains("impl :: core :: clone :: Clone for Code"),
            "{expansion}",
        );
    }

    #[test]
    fn wrapping_storage_requires_a_private_field() {
        let input = "profile = wrapping {}";
        let source = "struct Code(pub u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "integral storage can only rewrite a private tuple field",
        );
    }

    #[test]
    fn denied_non_zero_storage_rejects_an_explicit_as_ref() {
        let input = "domain = 1.., with = as_ref_, unsafe_code = deny";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref_ cannot borrow the raw value of NonZero storage under \
            `unsafe_code = deny`; use `unsafe_code = allow` to borrow it by a \
            pointer cast, or `without = non_zero` to store the primitive",
        );
    }

    #[test]
    fn non_zero_storage_calls_no_unsafe_code_when_denied() {
        let input = "domain = 1.., unsafe_code = deny";
        let source = "struct Code(u8);";
        let expansion = item_expansion(input, source);

        assert_eq!(unsafe_blocks(expansion), 0, "{input}");
    }

    #[test]
    fn wrapping_storage_calls_no_unsafe_code() {
        let input = "profile = wrapping {}, with = range";
        let source = "struct Code(u8);";
        let expansion = item_expansion(input, source);

        assert_eq!(unsafe_blocks(expansion), 0, "{input}");
    }

    #[test]
    fn float_field_points_to_the_float_macro() {
        let input = "";
        let source = "struct Meters(f64);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "integral value field must be a concrete primitive integer; \
            use #[typekin::float] for f32/f64",
        );
    }

    #[test]
    fn validating_helpers_are_not_const_without_konst() {
        let input = "konst = none, domain = 2..";
        let expansion = expansion_of(input);

        assert!(expansion.contains("fn _or_panic"), "{input}: {expansion}");
        assert!(
            !expansion.contains("const fn _or_panic"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn validating_helpers_are_const_under_nightly_konst() {
        let input = "konst = nightly, domain = 2..";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("const fn _or_panic"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn unvalidated_helpers_stay_const_without_konst() {
        let input = "konst = none";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("const fn _or_panic"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn safe_friends_declare_no_unsafe_capability() {
        let input = "friend = source_bits(Source) -> Make";
        let expansion = expansion_of(input);

        assert!(!expansion.contains("unsafe trait"), "{input}: {expansion}");
    }

    #[test]
    fn rejects_multiple_single_explicit_friends() {
        let input = "
            konst = none,
            friend = convert(Source) -> Make,
            convert(Other) -> Make
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_multiple_single_implicit_friends() {
        let input = "
            konst = none,
            friend = _(Source) -> Bit,
            _(Other) -> Bit
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_missing_single_friend() {
        let input = "
            konst = none,
            friend =
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_missing_single_friend_before_validation() {
        let input = "
            konst = none,
            friend =,
            valid = is_valid
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_conversion_without_source() {
        let input = "
            konst = none,
            friend = convert() -> Make
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_conversion_without_capabilities() {
        let input = "
            konst = none,
            friend = convert(Source) ->
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_non_identifier_friend_capability() {
        let input = "
            konst = none,
            friend = convert(Source) -> [Make, 1]
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_unknown_friend_capability() {
        let input = "
            konst = none,
            friend = _(Source) -> Unknown
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn unknown_root_friend_capability_reports_its_span() {
        let input = "konst = none, friend = convert(Source) -> Unknown";
        let result = syn::parse_str::<Cfg>(input);
        assert!(result.is_err(), "{input}");
        let error = result.unwrap_err();

        assert_eq!(error.to_string(), "unknown capability", "{input}");
        assert_eq!(error.span().start().line, 1, "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("Unknown").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn unknown_facet_friend_capability_reports_its_span() {
        let input =
            "konst = none, facet = int { friend = convert(Source) -> Unknown }";
        let result = syn::parse_str::<Cfg>(input);
        assert!(result.is_err(), "{input}");
        let error = result.unwrap_err();

        assert_eq!(error.to_string(), "unknown capability", "{input}");
        assert_eq!(error.span().start().line, 1, "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("Unknown").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_unknown_attribute_after_implicit_friend() {
        let input = "
            konst = none,
            friend = _(Source) -> [Bit],
            unknown = true
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_duplicate_friends_after_implicit_friend() {
        let input = "
            konst = none,
            friend = _(Source) -> Bit,
            friend = []
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_boolean_konst_true() {
        let input = "
            konst = true
        ";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("boolean konst values are no longer accepted");
        assert_eq!(
            error.to_string(),
            "expected `none`, `stable`, or `nightly`",
        );
    }

    #[test]
    fn rejects_text_only_konst_flag() {
        let result = syn::parse_str::<Cfg>("with = [konst_text_access]");
        let error = result.unwrap_err();

        assert_eq!(error.to_string(), "unknown flag");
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
        let input = "with = fn_count_ones";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`fn_count_ones` only removes the generated `count_ones`; write \
            `without = fn_count_ones`",
            "{input}",
        );
        assert_eq!(
            error.span().start().column,
            input.find("fn_count_ones").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn removing_an_ungenerated_function_reports_its_flag() {
        let input = "konst = none, without = [fn_count_ones, fn_floor]";
        let source = "struct Count(u32);";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(config), item.unwrap());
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
    fn function_removal_rejects_an_unknown_function() {
        let input = "without = fn_not_a_function";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "unknown flag", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("fn_not_a_function").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn facet_rejects_function_removals() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = convert(Source) -> Math,
                    without = fn_abs,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "function removals are wrapper-wide and cannot be configured \
            inside a facet",
        );
    }

    #[test]
    fn conflicting_profile_const_flags_report_the_second_setting() {
        let input = "profile = int { with = konst_add, without = konst_add }";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "flag specified in both `with` and `without`",
            "{input}",
        );
        assert_eq!(
            error.span().start().column,
            input.rfind("konst_add").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn later_profile_const_flags_disable_earlier_ones() {
        let input = "
            konst = none,
            profile = [
                int { with = [konst_add, konst_sub] },
                int { without = [konst_add, konst_sub] },
            ],
            with = konst_add
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_ok(), "{input}");
        let config = parsed.unwrap();

        assert!(!config.konst_for(&[Konsts::Sub]), "{input}");
    }

    #[test]
    fn facet_const_flag_reports_its_identifier() {
        let input = "facet = int { with = konst_add }";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "constness is wrapper-wide and cannot be configured inside a facet",
            "{input}",
        );
        assert_eq!(
            error.span().start().column,
            input.find("konst_add").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn konst_flags_leave_unselected_operations_non_const() {
        let input = "konst = none";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let disabled = this.unwrap();
        assert!(
            !disabled.konst_for(&[
                Konsts::Add,
                Konsts::Math
            ]),
            "{input}"
        );

        let input = "konst = none, with = [konst_add]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let enabled = this.unwrap();
        assert!(
            !enabled.konst_for(&[
                Konsts::Sub,
                Konsts::Math
            ]),
            "{input}"
        );

        let input = "konst = none, with = [konst_math], without = [konst_add]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let operation_override = this.unwrap();
        assert!(
            !operation_override.konst_for(&[
                Konsts::Add,
                Konsts::Math
            ]),
            "{input}"
        );

        let input = "konst = nightly, without = [konst_add]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let disabled = this.unwrap();
        assert!(
            !disabled.konst_for(&[
                Konsts::Add,
                Konsts::Math
            ]),
            "{input}"
        );

        let input = "konst = nightly, without = [konst_map]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let map = this.unwrap();
        assert!(!map.konst_for(&[Konsts::Map]), "{input}");
    }

    #[test]
    fn default_konst_is_stable() {
        let input = "";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let cfg = this.unwrap();
        assert_eq!(cfg.wide.konst, Konst::Stable);
        assert!(!cfg.konst_for(&[
            Konsts::Add,
            Konsts::Math
        ]));
        assert!(!cfg.konst_for(&[Konsts::Friendship]));
        assert!(!cfg.konst_friendship());

        let input = "without = [konst_try_make]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let cfg = this.unwrap();
        assert!(!cfg.konst_for(&[Konsts::TryMake]), "{input}");

        let input = "with = [konst_add]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let cfg = this.unwrap();
        assert!(cfg.konst_friendship(), "{input}");
    }

    #[test]
    fn bare_profiles_require_separators() {
        let input = "profile = [circular point]";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(error.span().start().column, input.find("point").unwrap(),);
    }

    #[test]
    fn bare_facet_resolves_its_profile() {
        let input = "
            konst = none,
            facet = [circular],
            without = math_add
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let config = this.unwrap();

        assert_eq!(
            config.facets[0].profile.arithmetic(),
            Arithmetic::PrimitiveWrapping,
        );
    }

    #[test]
    fn bare_facets_require_separators() {
        let input = "facet = [circular point]";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(error.span().start().column, input.find("point").unwrap(),);
    }

    #[test]
    fn point_profile_preserves_circular_ordering_restriction() {
        let input = "
            profile = [circular {}, point {}],
            with = ord
        ";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert!(error.to_string().contains("linear ordering"), "{input}");
    }

    #[test]
    fn wrapping_arithmetic_uses_wrapper_ops_at_runtime() {
        let input = "konst = none, profile = wrapping";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("Wrapping (lhs) + :: core :: num :: Wrapping"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn const_wrapping_arithmetic_uses_wrapping_methods() {
        let input = "konst = nightly, profile = wrapping";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("lhs . wrapping_add (rhs)"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn facet_friend_capabilities_do_not_include_make() {
        let input = "
            konst = none,
            facet = int {
                friend = convert(Source)
            }
        ";
        let result = syn::parse_str::<Cfg>(input);
        assert!(result.is_ok(), "{input}");
        let config = result.unwrap();
        let friend = config.facets[0].friends.iter().next().unwrap();
        let make = format_ident!("Make");

        assert!(!friend.capabilities.contains(&make), "{input}");
    }

    #[test]
    fn empty_facets_still_materialize_the_default_facet() {
        let input = "konst = none, facet = []";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let config = this.unwrap();

        assert!(config.facets_present());
        assert!(config.facets.is_empty());
        assert!(config.slots.of(Op::Add).iter().any(|slot| {
            return matches!(slot.rhs, RhsKind::Facet { ty: None, .. });
        }));
    }

    #[test]
    fn omitted_facets_do_not_materialize_facet_configuration() {
        let input = "konst = none";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let config = this.unwrap();

        assert!(!config.facets_present());
        assert!(config.facets.is_empty());
        assert!(!config.slots.of(Op::Add).iter().any(|slot| {
            return matches!(slot.rhs, RhsKind::Facet { .. });
        }));
    }

    #[test]
    fn single_facet_resolves_its_profile() {
        let input = "
            konst = none,
            facet = circular,
            without = math_add
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let config = this.unwrap();

        assert_eq!(
            config.facets[0].profile.arithmetic(),
            Arithmetic::PrimitiveWrapping,
        );
    }

    #[test]
    fn rejects_friend_flag() {
        let input = "konst = none, without = friend";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(this.unwrap_err().to_string(), "unknown flag", "{input}");
    }

    #[test]
    fn rejects_plural_friend_argument() {
        let input = "friends = self(u8) -> Make";
        let this = syn::parse_str::<Cfg>(input);

        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_plural_facet_argument() {
        let input = "facets = circular";
        let this = syn::parse_str::<Cfg>(input);

        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_duplicate_facet_fields() {
        let input = "
            facet = [
                int {
                    produce = Self,
                    produce = Self,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated arg", "{input}");
    }

    #[test]
    fn rejects_duplicate_explicit_facet_slots() {
        let input = "
            konst = none,
            facet = [
                circular {
                    friend = first(Offset) -> Math,
                },
                sequential {
                    friend = second(Offset) -> Math,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicate explicit facet slot",);
        assert_eq!(error.into_iter().count(), 2);
    }

    #[test]
    fn rejects_unsupported_facet_friend_capabilities() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = make(Source) -> Make,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "facet friends only support `Math` and `Bit` capabilities",
        );
    }

    #[test]
    fn rejects_wrapper_wide_flags_in_a_facet() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = convert(Source) -> Math,
                    with = display,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "attribute is wrapper-wide or has no operand slot and cannot be configured inside a facet",
        );
    }

    #[test]
    fn rejects_shift_assignment_in_a_facet() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = convert(Source) -> Math,
                    with = assign_shl,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "attribute is wrapper-wide or has no operand slot and cannot be configured inside a facet",
        );
    }

    #[test]
    fn rejects_facet_assignment_of_a_non_self_output() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = convert(Source) -> Math,
                    produce = into_other(_) -> Other,
                    with = assign_add,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "produce cannot generate assignment operators",
        );
    }

    #[test]
    fn rejects_facet_assignment_without_its_operator_slot() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = convert(Source) -> Math,
                    without = math_add,
                    with = assign_add,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`assign_add` needs a `math_add` slot to assign through",
        );
    }

    #[test]
    fn rejects_facet_xor_assignment_without_its_operator_slot() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = convert(Source) -> Bit,
                    without = math_xor,
                    with = assign_xor,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`assign_xor` needs a `math_xor` slot to assign through",
        );
    }

    #[test]
    fn rejects_an_unknown_panic_level() {
        let input = "panic_at = sometimes";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "expected `anything`, `arithmetic`, `overflow`, or `nothing`",
        );
    }

    #[test]
    fn rejects_assignment_when_operations_report_failure() {
        let input = "konst = none, panic_at = nothing, with = assign_add";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "assign_add cannot report failure; panic_at = nothing removes assignment operators",
        );
    }

    #[test]
    fn rejects_xor_assignment_when_operations_report_failure() {
        let input = "konst = none, panic_at = nothing, with = assign_xor";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "assign_xor cannot report failure; panic_at = nothing removes assignment operators",
        );
    }

    #[test]
    fn rejects_facet_assignment_when_operations_report_failure() {
        let input = "
            konst = none,
            panic_at = nothing,
            facet = [
                int {
                    friend = convert(Source) -> Math,
                    with = assign_add,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "assign_add cannot report failure; panic_at = nothing removes assignment operators",
        );
    }

    #[test]
    fn strict_beside_panic_at_nothing_expands_as_invariant() {
        let strict = "konst = none, panic_at = nothing, enforcement = strict";
        let invariant = "konst = none, panic_at = nothing";

        assert_eq!(expansion_of(strict), expansion_of(invariant), "{strict}");
    }

    #[test]
    fn rejects_an_unknown_enforcement_level() {
        let input = "enforcement = loose";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "expected `lax`, `invariant`, or `strict`",
        );
    }

    #[test]
    fn rejects_lax_when_operations_report_failure() {
        let input = "konst = none, panic_at = arithmetic, enforcement = lax";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "enforcement = lax guards checks that panic; panic_at = \
            arithmetic reports every validation failure, which leaves \
            nothing to guard",
        );
        assert_eq!(error.span().start().line, 1, "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("lax").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn facet_rejects_wrapper_wide_enforcement_at_the_key() {
        let input = "konst = none, facet = int { enforcement = strict }";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`enforcement` is wrapper-wide and cannot be configured inside a facet",
        );
        assert_eq!(error.span().start().line, 1, "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("enforcement").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_contradictory_facet_flags() {
        let input = "
            konst = none,
            facet = [
                int {
                    friend = convert(Source) -> Math,
                    with = math_add,
                    without = math_add,
                },
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "flag specified in both `with` and `without`",
        );
    }

    #[test]
    fn nested_integral_configuration_uses_profile_parser() {
        struct Nested(Cfg);

        impl syn::parse::Parse for Nested {
            fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
                let mut it = Cfg::parse_with_konst_unresolved(input)?;
                it.resolve()?;
                return Ok(Self(it));
            }
        }

        let input = "profile = circular { without = math_add }";
        let this = syn::parse_str::<Nested>(input);
        assert!(this.is_ok(), "{input}");
        let config = this.unwrap().0;

        assert!(config.profile.is_circular());
        assert!(config.profile.emits_precedes());
    }

    #[test]
    fn rejects_unknown_profile() {
        let input = "profile = affine {}";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("unknown profiles should be rejected");

        assert_eq!(error.to_string(), "unknown profile");
    }

    #[test]
    fn rejects_self_produce_conversion_source() {
        let input = "produce = Point::into_offset(Self) -> Offset";
        let error = syn::parse_str::<Cfg>(input).expect_err(
            "produce callbacks must take an underscore placeholder",
        );

        assert_eq!(
            error.to_string(),
            "type conversion requires a `_` argument",
        );
    }

    #[test]
    fn rejects_a_produce_path_without_a_callback() {
        let input = "produce = Offset";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "produce takes `Self`, the wrapper's primitive type, or \
            `conversion(_) -> Type`",
        );
    }

    #[test]
    fn rejects_a_raw_produce_of_another_primitive() {
        let input = "produce = u16";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Row(u32);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "produce = u16 names a primitive other than the wrapper's u32; \
            use a callback `conversion(_) -> u16` to convert",
        );
        assert_eq!(
            error.span().start().column,
            input.find("u16").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_raw_produce_of_another_primitive_in_a_facet() {
        let input = "facet = point { produce = i64 }";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Row(i32);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "produce = i64 names a primitive other than the wrapper's i32; \
            use a callback `conversion(_) -> i64` to convert",
        );
    }

    #[test]
    fn rejects_assignment_override_for_raw_produce() {
        let input = "
            produce = u8,
            with = [assign_sub]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "produce cannot generate assignment operators",
        );
    }

    #[test]
    fn rejects_linear_ordering_in_circular_profile() {
        let input = "
            profile = circular {},
            with = [ord]
        ";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("circular ordering must not be enabled");

        assert_eq!(
            error.to_string(),
            "circular profiles do not support linear ordering",
        );
    }

    #[test]
    fn rejects_ord_without_partial_ord() {
        let input = "without = partial_ord";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "`ord` needs `partial_ord`; remove both");
        assert_eq!(
            error.span().start().column,
            input.find("partial_ord").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_eq_without_partial_eq() {
        let input = "without = partial_eq";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "`eq` needs `partial_eq`; remove both");
        assert_eq!(
            error.span().start().column,
            input.find("partial_eq").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn reports_ord_without_partial_ord_at_the_request() {
        let input = "profile = nominal, with = ord";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "`ord` needs `partial_ord`; remove both");
        assert_eq!(
            error.span().start().column,
            input.rfind("ord").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_range_for_validated_integrals() {
        let input = "
            valid = is_valid,
            with = range
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "range requires an unvalidated integral type",
        );
    }

    #[test]
    fn rejects_range_for_circular_profiles() {
        let input = "
            profile = circular {},
            with = range
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "range is incompatible with circular profiles",
        );
    }

    #[test]
    fn rejects_range_where_overflow_is_reported() {
        let input = "panic_at = nothing, with = range";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "range cannot report failure; panic_at = nothing reports \
            overflow, which `Step::forward` cannot return",
        );
        assert_eq!(
            error.span().start().column,
            input.find("range").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_range_for_sequential_below_anything() {
        let input = "profile = sequential, panic_at = arithmetic, with = range";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "range cannot report failure; panic_at = arithmetic reports \
            overflow, which `Step::forward` cannot return",
        );
    }

    #[test]
    fn operation_helper_flags_are_unknown() {
        let input = "without = fn_math_add";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(this.unwrap_err().to_string(), "unknown flag", "{input}");
    }

    #[test]
    fn comparison_helper_flags_are_unknown() {
        let input = "without = fn_op_eq";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(this.unwrap_err().to_string(), "unknown flag", "{input}");
    }

    #[test]
    fn rejects_assignment_override_for_produce() {
        let input = "
            produce = Point::into_offset(_) -> Offset,
            with = [assign_add]
        ";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("produce cannot retain assignment operators");

        assert_eq!(
            error.to_string(),
            "produce cannot generate assignment operators",
        );
    }

    #[test]
    fn rejects_xor_assignment_override_for_produce() {
        let input = "
            produce = Point::into_offset(_) -> Offset,
            with = [assign_xor]
        ";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "produce cannot generate assignment operators",
        );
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
        let it = "konst = none, domain = 1.., error = errors::PortError";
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
    fn error_rejects_a_type_that_is_no_name() {
        let it = "konst = none, domain = 1.., error = &str";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`error` takes `()` or the name of the error type to generate",
        );
        assert_eq!(error.span().start().column, it.find('&').unwrap(), "{it}",);
    }

    #[test]
    fn error_rejects_a_type_that_rejects_nothing() {
        let input = "konst = none, error = PlainError";
        let source = "struct Plain(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`error = PlainError` needs something to reject: a `domain`, a \
            `valid` callback, or `panic_at` below `anything`",
        );
    }

    fn resolved_config(
        input: &str,
        subject: N,
    ) -> Cfg {
        let mut config = parse_test_config(input);
        let resolved = config
            .validation
            .resolve(subject.into(), crate::domain::float::MathProvider::Core);
        assert!(resolved.is_ok(), "{input}: {:?}", resolved.err());
        return config;
    }

    fn contains_at(
        config: &Cfg,
        value: Int,
        width: Width,
    ) -> bool {
        let resolved = config.validation.resolved();
        assert!(resolved.is_some(), "domain was resolved");
        return resolved.unwrap().contains(value, width);
    }

    fn resolve_error(
        input: &str,
        subject: N,
    ) -> String {
        let mut config = parse_test_config(input);
        let resolved = config
            .validation
            .resolve(subject.into(), crate::domain::float::MathProvider::Core);
        assert!(resolved.is_err(), "{input}");
        return resolved.unwrap_err().to_string();
    }

    #[test]
    fn pointer_domain_excludes_16_bit_minimum() {
        let input =
            "konst = none, domain = isize::MIN..-32_768 | -isize::MAX..";
        let config = resolved_config(input, N::ISIZ);
        let minimum = Int::Negative(32_768);

        assert!(!contains_at(&config, minimum, Width::W16), "{input}");
    }

    #[test]
    fn pointer_domain_excludes_32_bit_minimum() {
        let input = "konst = none, \
            domain = isize::MIN..-2_147_483_648 | -isize::MAX..";
        let config = resolved_config(input, N::ISIZ);
        let minimum = Int::Negative(2_147_483_648);

        assert!(!contains_at(&config, minimum, Width::W32), "{input}");
    }

    #[test]
    fn pointer_domain_includes_32_bit_minimum() {
        let input = "konst = none, \
            domain = -isize::MAX.. | -2_147_483_648..=-2_147_483_648";
        let config = resolved_config(input, N::ISIZ);
        let minimum = Int::Negative(2_147_483_648);

        assert!(contains_at(&config, minimum, Width::W32), "{input}");
    }

    #[test]
    fn rejects_bare_bound_constant() {
        let input = "konst = none, domain = MAX..4";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "need a constant; write u32::MAX with the operand's type"
        );
    }

    #[test]
    fn rejects_arithmetic_range_bound() {
        let input = "konst = none, domain = 1 + 1..4";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "need a constant; arithmetic is not supported"
        );
    }

    #[test]
    fn rejects_bare_literal_domain() {
        let input = "konst = none, domain = 1";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "a value alone is not a set; write it as {…}"
        );
    }

    #[test]
    fn rejects_plus_between_ranges() {
        let input = "konst = none, domain = 1..2 + 3..4";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "need a constant; arithmetic is not supported"
        );
    }

    #[test]
    fn rejects_range_list_in_roster() {
        let input = "konst = none, domain = {1..2, 3..4}";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "{…} lists single values; write ranges outside braces: {1} | 3..5"
        );
    }

    #[test]
    fn contradictory_domain_is_rejected() {
        let input = "konst = none, domain = ..0";
        let error = resolve_error(input, N::U032);

        assert_eq!(error, "domain admits no u32 value");
    }

    #[test]
    fn tautological_domain_is_rejected() {
        let input = "konst = none, domain = ..";
        let error = resolve_error(input, N::I032);

        assert_eq!(error, "domain admits every i32 value; remove the domain");
    }

    #[test]
    fn rejects_facet_local_non_zero() {
        let error = syn::parse_str::<Cfg>(
            "
                konst = none,
                facet = [
                    int {
                        with = non_zero,
                    },
                ]
            ",
        )
        .expect_err("facets cannot choose physical storage");

        assert_eq!(
            error.to_string(),
            "`non_zero` is wrapper-wide and cannot be configured inside a facet",
        );
    }

    #[test]
    fn defaults_missing_konst_to_stable() {
        let input = "friend = [Foo(u8) -> Bit]";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}");
        let config = this.unwrap();

        assert_eq!(config.wide.konst, Konst::Stable, "{input}");
        assert!(!config.konst_for(&[Konsts::Math]), "{input}");
    }

    #[test]
    fn rejects_custom_friendship_trait_names() {
        let trait_name =
            syn::parse_str::<Cfg>("konst = none, trait_seal = OtherSeal")
                .expect_err("integral seal name is fixed");
        assert_eq!(trait_name.to_string(), "unknown attribute");

        let of_name = syn::parse_str::<Cfg>("konst = none, fn_of = custom_of")
            .expect_err("integral of name is fixed");
        assert_eq!(of_name.to_string(), "unknown attribute");
    }

    #[test]
    fn reports_unknown_attribute_at_its_key() {
        let input = "konst = none, trait_seal = OtherSeal";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "unknown attribute", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("trait_seal").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_duplicate_with_display_flags() {
        let input = "
            konst = none,
            with = [display, display]
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_unsupported_with_display_flag() {
        let input = "
            konst = none,
            with = [display, display_names]
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn rejects_with_impl_core_int_attribute() {
        let input = "
            konst = none,
            with_impl_core_int = [impl_core_int]
        ";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("generation options use `with = [...]`");
        assert_eq!(error.to_string(), "unknown attribute");
    }

    #[test]
    fn rejects_obsolete_bare_source_syntax() {
        let input = "Source";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_obsolete_bare_source_with_capability() {
        let input = "Source -> Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_obsolete_level_argument() {
        let input = "Source(level = [Full])";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn does_not_suggest_obsolete_conversion_and_cap_arguments() {
        let input = "Source(conv = convert, cap = Make)";
        let error =
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .expect_err("obsolete friend syntax must fail");
        assert!(
            !error.to_string().contains("were removed"),
            "{input}: {error}"
        );
        assert!(!error.to_string().contains("use `_ ->"), "{input}: {error}");
    }

    #[test]
    fn does_not_suggest_obsolete_implicit_cap_arguments() {
        let input = "_(cap = Make)";
        let error =
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .expect_err("obsolete friend syntax must fail");
        assert!(
            !error.to_string().contains("were removed"),
            "{input}: {error}"
        );
        assert!(!error.to_string().contains("use `_ ->"), "{input}: {error}");
    }

    #[test]
    fn rejects_friend_without_arrow() {
        let input = "convert(Source) Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_friend_without_capabilities() {
        let input = "convert(Source) ->";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_implicit_friend_without_capabilities() {
        let input = "_(Source) ->";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_bare_implicit_friend() {
        let input = "_";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_conversion_without_source_argument() {
        let input = "convert() -> Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_conversion_with_multiple_source_arguments() {
        let input = "convert(Source, Other) -> Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_conversion_with_underscore_source() {
        let input = "convert(_) -> Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_conversion_with_reference_source() {
        let input = "convert(&Source) -> Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_conversion_with_parenthesized_source() {
        let input = "convert((Source)) -> Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_implicit_conversion_without_source() {
        let input = "_() -> Make";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_string_capability() {
        let input = "convert(Source) -> \"Make\"";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_non_identifier_capability() {
        let input = "convert(Source) -> [Make, 1]";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_capability_list_without_comma() {
        let input = "convert(Source) -> [Make Math]";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_capability_list_with_extra_comma() {
        let input = "convert(Source) -> [Make,, Math]";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_nested_capability() {
        let input = "convert(Source) -> Make::Nested";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_capability_with_extra_tokens() {
        let input = "convert(Source) -> Make extra";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_comma_separated_capabilities() {
        let input = "convert(Source) -> Make, Math";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    #[test]
    fn rejects_capability_as_conversion_target() {
        let input = "_ -> Foo(Source)";
        assert!(
            syn::parse_str::<crate::zmachinery::zz_friend::Friend>(input)
                .is_err(),
            "{input}"
        );
    }

    /// What stands before the `fn` of the function named `name`, back to
    /// the item before it: its attributes, visibility and qualifiers.
    fn head_of<'a>(
        expansion: &'a str,
        name: &str,
    ) -> &'a str {
        let function = format!("fn {name} (");
        let at = expansion.find(&function);
        assert!(at.is_some(), "{function}: {expansion}");
        let at = at.unwrap();
        let start = expansion[..at].rfind('}').map_or(0, |it| it + 1);
        return &expansion[start..at];
    }

    #[test]
    fn must_use_follows_what_an_inherent_function_returns() {
        let input = "konst = none, domain = 2..";
        let expansion = expansion_of(input);
        let forward = head_of(&expansion, "count_ones");
        let helper = head_of(&expansion, "_or_panic");
        let result = head_of(&expansion, "try_make");

        assert!(forward.contains("# [must_use]"), "{input}: {forward}");
        assert!(helper.contains("# [must_use]"), "{input}: {helper}");
        assert!(!result.contains("# [must_use]"), "{input}: {result}");
    }

    #[test]
    fn track_caller_follows_what_a_body_can_do() {
        let input = "konst = none";
        let expansion = expansion_of(input);
        let overflowing = head_of(&expansion, "shl");
        let bitwise = head_of(&expansion, "not");
        let unvalidated = head_of(&expansion, "_result_or_panic");

        assert!(
            overflowing.contains("# [track_caller]"),
            "{input}: {overflowing}"
        );
        assert!(!bitwise.contains("# [track_caller]"), "{input}: {bitwise}");
        assert!(
            !unvalidated.contains("# [track_caller]"),
            "{input}: {unvalidated}"
        );
    }

    #[test]
    fn track_caller_leaves_constructors_whose_storage_refuses_into_err() {
        let source = "struct Count(u32);";
        let input = "konst = none, unsafe_code = deny, domain = 1..";
        let non_zero = item_expansion(input, source).to_string();
        let fallible = "konst = none, unsafe_code = deny, domain = 1.., \
            panic_at = nothing";
        let reporting = item_expansion(fallible, source).to_string();
        let enumerated = "konst = none, domain = 1..=10";
        let enum_storage = item_expansion(enumerated, source).to_string();

        let try_make = head_of(&non_zero, "try_make");
        let or_panic = head_of(&non_zero, "_or_panic");
        let or_err = head_of(&reporting, "_or_err");
        let enum_try_make = head_of(&enum_storage, "try_make");

        assert!(
            !try_make.contains("# [track_caller]"),
            "{input}: {try_make}"
        );
        assert!(or_panic.contains("# [track_caller]"), "{input}: {or_panic}");
        assert!(!or_err.contains("# [track_caller]"), "{fallible}: {or_err}");
        assert!(
            !enum_try_make.contains("# [track_caller]"),
            "{enumerated}: {enum_try_make}"
        );
    }

    /// The error of expanding `source` under `input`, span included.
    fn item_failure(
        input: &str,
        source: &str,
    ) -> syn::Error {
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(config), item.unwrap());
        assert!(expansion.is_err(), "{input}: {source}");
        return expansion.unwrap_err();
    }

    #[test]
    fn default_rejects_a_validation_callback_at_the_derive() {
        let input = "valid = is_small";
        let source = "#[derive(Default)] struct Small(u8);";
        let error = item_failure(input, source);

        assert_eq!(
            error.to_string(),
            "`Default` cannot be derived with a `valid` callback; use \
            `with = default_or_panic` for a `Default` that panics when \
            validation rejects 0, or implement `Default` by hand",
        );
        assert_eq!(
            error.span().start().column,
            source.find("Default").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn default_rejects_a_domain_without_zero() {
        let input = "domain = 1..";
        let source = "#[derive(Default)] struct Positive(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`Default` builds 0, which the domain does not admit; admit 0 or \
            remove `Default`",
        );
    }

    #[test]
    fn default_rejects_non_zero_storage() {
        let input = "with = non_zero";
        let source = "#[derive(Default)] struct Positive(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`Default` builds 0, which the domain does not admit; admit 0 or \
            remove `Default`",
        );
    }

    #[test]
    fn default_or_panic_rejects_a_derived_default_at_the_derive() {
        let input = "valid = is_small, with = default_or_panic";
        let source = "#[derive(Default)] struct Small(u8);";
        let error = item_failure(input, source);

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
    fn default_or_panic_rejects_a_type_without_callbacks() {
        let input = "domain = ..=9, with = default_or_panic";
        let source = "struct Digit(u8);";
        let error = item_failure(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` is for `valid` callbacks; the domain admits \
            0, so use `#[derive(Default)]`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("default_or_panic").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn default_or_panic_rejects_a_domain_without_zero() {
        let input = "domain = 1.., valid = is_small, with = default_or_panic";
        let source = "struct Small(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`default_or_panic` would always panic: the domain does not \
            admit 0",
        );
    }

    #[test]
    fn default_or_panic_rejects_a_panic_free_level() {
        let input = "konst = none, panic_at = overflow, valid = is_small, \
            with = default_or_panic";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "default_or_panic panics when validation rejects the default, \
            which panic_at = overflow rules out",
        );
    }

    #[test]
    fn default_is_const_only_by_konst_default() {
        let source = "#[derive(Default)] struct Count(u8);";
        let stable = item_expansion("konst = stable", source).to_string();
        let konst =
            item_expansion("konst = stable, with = konst_default", source)
                .to_string();
        let impl_default = "impl :: core :: default :: Default for Count";

        assert!(stable.contains(impl_default), "{stable}");
        assert!(
            !stable.contains("const impl :: core :: default"),
            "{stable}"
        );
        assert!(konst.contains(&format!("const {impl_default}")), "{konst}");
    }

    /// `failure` lies at `flag` in `input`.
    fn assert_fails_at(
        failure: &syn::Error,
        input: &str,
        flag: &str,
    ) {
        assert_eq!(
            failure.span().start().column,
            input.find(flag).unwrap(),
            "{input}",
        );
    }

    #[test]
    fn friend_seal_is_needed_by_the_wrappers_own_friendship() {
        let input = "without = friend_seal";
        let failure = item_failure(input, "struct Count(u32);");

        assert_eq!(
            failure.to_string(),
            "`friend_seal` removes the friend protocol's seal impl for the \
            wrapper, which the wrapper's own `Make` friendship needs",
        );
        assert_fails_at(&failure, input, "friend_seal");
    }

    #[test]
    fn friendzone_seal_is_needed_by_the_protocol_traits() {
        let input = "without = friendzone_seal";
        let failure = item_failure(input, "struct Count(u32);");

        assert_eq!(
            failure.to_string(),
            "`friendzone_seal` removes the friend protocol's seal, which the \
            `Make` trait needs",
        );
        assert_fails_at(&failure, input, "friendzone_seal");
    }

    #[test]
    fn friendzone_friend_make_is_needed_by_of() {
        let input = "without = [self_friend_make, friendzone_friend_make]";
        let failure = item_failure(input, "struct Count(u32);");

        assert_eq!(
            failure.to_string(),
            "`friendzone_friend_make` removes the friend protocol's `Make` \
            trait, which `fn_conv_of` needs",
        );
        assert_fails_at(&failure, input, "friendzone_friend_make");
    }

    #[test]
    fn friendzone_friend_math_ops_is_needed_by_friend_operands() {
        let input = "
            without = [self_friend_math_ops, friendzone_friend_math_ops]
        ";
        let failure = item_failure(input, "struct Count(u32);");

        assert_eq!(
            failure.to_string(),
            "`friendzone_friend_math_ops` removes the friend protocol's \
            `Math` trait, which `math_add` needs",
        );
    }

    #[test]
    fn friendzone_friend_rel_is_needed_by_a_rel_friend() {
        let input = "without = friendzone_friend_rel";
        let failure = item_failure(input, "struct Count(u32);");

        assert_eq!(
            failure.to_string(),
            "`friendzone_friend_rel` removes the friend protocol's `Rel` \
            trait, which the `Rel` friend `u32` needs",
        );
        assert_fails_at(&failure, input, "friendzone_friend_rel");
    }

    #[test]
    fn saturating_rejects_holes_at_the_domain() {
        let input = "profile = saturating, domain = 1..=10 | 20..=30";
        let failure = item_failure(input, "struct Level(u8);");

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps into the domain, but the domain is not one \
            interval",
        );
        assert_fails_at(&failure, input, "1..=10");
    }

    #[test]
    fn saturating_rejects_multiples_at_the_domain() {
        let input = "profile = saturating, domain = mul(5)";
        let failure = item_failure(input, "struct Level(u8);");

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps into the domain, but the domain is not one \
            interval",
        );
        assert_fails_at(&failure, input, "mul");
    }

    #[test]
    fn saturating_rejects_a_lens_at_the_domain() {
        let input = "profile = saturating, domain = count_ones in {3}";
        let failure = item_failure(input, "struct Level(u16);");

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps into the domain, but the domain uses \
            `count_ones`",
        );
        assert_fails_at(&failure, input, "count_ones");
    }

    #[test]
    fn saturating_rejects_a_callback_at_the_callback() {
        let input = "profile = saturating, domain = 1..=100, valid = is_odd";
        let failure = item_failure(input, "struct Level(u8);");

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps into the domain, but `valid = is_odd` is \
            opaque",
        );
        assert_fails_at(&failure, input, "is_odd");
    }

    #[test]
    fn saturating_rejects_a_refine_with_holes_at_the_refine() {
        let input =
            "profile = saturating, domain = 0..=100, refine = 1..=10 | 20..=30";
        let failure = item_failure(input, "struct Level(u8);");

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps into the domain, but the domain is not one \
            interval",
        );
        assert_fails_at(&failure, input, "1..=10");
    }

    #[test]
    fn saturating_rejects_an_explicit_remainder() {
        let input = "with = math_rem";
        let failure =
            profile_config(ProfileKind::Saturating, input).unwrap_err();

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps results into the domain, which means \
            nothing for a remainder; remove `with = math_rem`",
        );
        assert_fails_at(&failure, input, "math_rem");
    }

    #[test]
    fn saturating_rejects_an_explicit_bitwise_operator() {
        let input = "profile = saturating, with = assign_xor";
        let failure = syn::parse_str::<Cfg>(input).unwrap_err();

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps results into the domain, which means \
            nothing for a bit pattern; remove `with = assign_xor`",
        );
        assert_fails_at(&failure, input, "assign_xor");
    }

    #[test]
    fn saturating_facet_rejects_an_explicit_remainder() {
        let input = "facet = saturating { with = math_rem }";
        let failure = syn::parse_str::<Cfg>(input).unwrap_err();

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps results into the domain, which means \
            nothing for a remainder; remove `with = math_rem`",
        );
        assert_fails_at(&failure, input, "math_rem");
    }

    #[test]
    fn saturating_profile_rejects_a_float_field() {
        let source = "struct Ratio(f64);";
        let tokens = source.parse::<proc_macro2::TokenStream>();
        assert!(tokens.is_ok(), "{source}");
        let this =
            crate::profile_kind(ProfileKind::Saturating, &tokens.unwrap());
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the saturating profile requires an integer value field",
        );
    }

    #[test]
    fn float_rejects_the_saturating_profile() {
        let failure = syn::parse::Parser::parse_str(
            Cfg::parse_float,
            "profile = saturating",
        )
        .unwrap_err();

        assert_eq!(
            failure.to_string(),
            "float types support only the int and point profiles",
        );
    }
}

#[cfg(test)]
mod wording {
    use crate::integral::cfg::Cfg;

    /// The error of parsing `input`, which must fail at `at`.
    fn error_at(
        input: &str,
        at: &str,
    ) -> String {
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
        let error = parsed.unwrap_err();
        assert_eq!(
            error.span().start().column,
            input.find(at).unwrap(),
            "{input}",
        );
        return error.to_string();
    }

    #[test]
    fn noun_rejects_a_quote_at_the_key() {
        let input = r#"domain = 1..=10, noun = "retry 'limit'""#;
        let error = error_at(input, r#""retry"#);
        assert_eq!(
            error,
            "failure messages never contain a quote or a backtick; remove '\\''",
        );
    }

    #[test]
    fn noun_rejects_a_double_quote_at_the_key() {
        let input = r#"domain = 1..=10, noun = "retry \"limit\"""#;
        let error = error_at(input, r#""retry"#);
        assert_eq!(
            error,
            "failure messages never contain a quote or a backtick; remove '\"'",
        );
    }

    #[test]
    fn message_rejects_a_backtick_at_the_key() {
        let input = r#"domain = 1..=10, message = "use `1..=10`""#;
        let error = error_at(input, r#""use"#);
        assert_eq!(
            error,
            "failure messages never contain a quote or a backtick; remove '`'",
        );
    }

    #[test]
    fn noun_rejects_an_empty_string() {
        let input = r#"domain = 1..=10, noun = """#;
        let error = error_at(input, r#""""#);
        assert_eq!(error, "failure message words cannot be empty");
    }

    #[test]
    fn message_rejects_a_blank_string() {
        let input = r#"domain = 1..=10, message = "  ""#;
        let error = error_at(input, r#""  ""#);
        assert_eq!(error, "failure message words cannot be empty");
    }

    #[test]
    fn noun_takes_a_string_literal() {
        let input = "domain = 1..=10, noun = retry_limit";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
    }

    #[test]
    fn facet_rejects_the_noun_at_the_key() {
        let input = r#"konst = none, facet = int { noun = "limit" }"#;
        let error = error_at(input, "noun");
        assert_eq!(
            error,
            "`noun` is wrapper-wide and cannot be configured inside a facet",
        );
    }

    #[test]
    fn facet_rejects_the_message_at_the_key() {
        let input = r#"konst = none, facet = int { message = "bad" }"#;
        let error = error_at(input, "message");
        assert_eq!(
            error,
            "`message` is wrapper-wide and cannot be configured inside a facet",
        );
    }

    #[test]
    fn duplicated_noun_is_rejected() {
        let input = r#"noun = "a", noun = "b""#;
        let error = error_at(input, r#"noun = "b""#);
        assert_eq!(error, "duplicated arg");
    }

    #[test]
    fn rejects_a_reason_callback() {
        let input = "valid = is_even -> Reason";
        let error = error_at(input, "->");
        assert_eq!(
            error,
            "only `text` callbacks name a reason (`check -> Reason`); \
            integral `valid` callbacks return `bool`",
        );
    }
}

#[cfg(test)]
mod item_attributes {
    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;

    /// The error of expanding `source`, which must fail at `at`.
    fn error_at(
        source: &str,
        at: &str,
    ) -> String {
        let config = syn::parse_str::<Cfg>("konst = none");
        assert!(config.is_ok(), "{source}");
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(config.unwrap()), item.unwrap());
        let error = expansion.unwrap_err();
        assert_eq!(
            error.span().start().column,
            source.find(at).unwrap(),
            "{source}",
        );
        return error.to_string();
    }

    #[test]
    fn rejects_an_attribute_typekin_does_not_handle() {
        let source = "#[serde(transparent)] struct Port(u16);";
        let error = error_at(source, "#[serde");
        assert_eq!(
            error, "typekin types do not support `#[serde]`",
            "{source}",
        );
    }

    #[test]
    fn rejects_a_derive_of_another_trait() {
        let source = "#[derive(serde::Serialize)] struct Port(u16);";
        let error = error_at(source, "serde");
        assert_eq!(
            error, "typekin types do not support `#[derive(serde::Serialize)]`",
            "{source}",
        );
    }

    #[test]
    fn rejects_a_derive_of_what_typekin_generates() {
        let source = "#[derive(core::fmt::Debug)] struct Port(u16);";
        let error = error_at(source, "core");
        assert_eq!(
            error,
            "typekin generates `Debug`; `without = debug` lets the item \
            derive it",
            "{source}",
        );
    }

    #[test]
    fn rejects_a_repr_beside_its_own() {
        let source = "#[repr(C)] struct Port(u16);";
        let error = error_at(source, "#[repr");
        assert_eq!(
            error,
            "typekin writes `#[repr(transparent)]`; `without = repr` lets \
            the item write its own `#[repr]`",
            "{source}",
        );
    }

    #[test]
    fn rejects_a_field_attribute_typekin_does_not_handle() {
        let source = "struct Port(#[serde(skip)] u16);";
        let error = error_at(source, "#[serde");
        assert_eq!(
            error, "typekin types do not support `#[serde]`",
            "{source}",
        );
    }
}
