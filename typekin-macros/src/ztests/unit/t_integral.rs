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
        ekran,
        ekran_with,
    };
    use crate::integral::profile::ProfileKind;
    use crate::integral::storage::StoragePlan;
    use crate::zmachinery::zz_lib::{
        Konst,
        Konsts,
    };
    use crate::zmachinery::zz_values::{
        Int,
        N,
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
    fn counter_rejects_a_callback_at_the_callback() {
        let input = "profile = counter, valid = is_odd";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Odd(u8);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`counter` needs the lowest valid value (`FIRST`) at expansion \
            time, but `valid = is_odd` is opaque",
        );
        assert_eq!(
            error.span().start().column,
            input.find("is_odd").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn counter_rejects_an_opaque_domain_at_the_domain() {
        let input = "profile = counter, without = domain_consts, \
            domain = count_ones in {3}";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Three(u16);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`counter` needs the lowest valid value (`FIRST`) at expansion \
            time, but the domain uses `count_ones`",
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
            value.\"] pub const MAX : Self = Self (:: core :: primitive :: \
            usize :: MAX) ;";
        let wide = "# [cfg (target_pointer_width = \"64\")] # [doc = \" The \
            largest valid value.\"] pub const MAX : Self = Self \
            (4294967296) ;";

        assert!(expansion.contains(narrow), "{expansion}");
        assert!(expansion.contains(wide), "{expansion}");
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
    fn inferred_non_zero_storage_requires_a_private_field() {
        let input = "domain = 1..=5";
        let source = "pub struct A(pub u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "the domain excludes zero, so the value is stored as `NonZero`, \
            which needs a private tuple field; make the field private, or \
            keep the primitive with `without = non_zero`",
        );
    }

    #[test]
    fn requested_non_zero_storage_requires_a_private_field() {
        let input = "with = non_zero";
        let source = "struct Code(pub u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`with = non_zero` stores the value as `NonZero`, which needs a \
            private tuple field",
        );
    }

    #[test]
    fn enum_storage_rejects_as_ref() {
        let input = "domain = ..=100, storage = enum, with = as_ref";
        let source = "struct Percent(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref cannot borrow the raw value of enum storage; use \
            `storage = default` to keep the primitive",
        );
    }

    #[test]
    fn default_enum_storage_rejects_an_explicit_as_ref() {
        let input = "domain = ..=100, with = as_ref";
        let source = "struct Percent(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref cannot borrow the raw value of enum storage; use \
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
        let input = "domain = ..=100, storage = narrow, with = as_ref";
        let source = "struct Percent(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref cannot borrow the raw value of narrow storage; use \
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
    fn niche_storage_rejects_as_ref() {
        let input = "domain = ..=100, storage = niche, with = as_ref";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref cannot borrow the raw value of niche storage; use \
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
                "# [cfg (target_pointer_width = \"64\")] let __coded = __raw \
                . wrapping_sub (65535) ;"
            ),
            "{expansion}",
        );
        assert!(
            expansion.contains(
                "# [cfg (target_pointer_width = \"32\")] let __coded = ! \
                __raw ;"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn pattern_storage_needs_with_nightly() {
        let input = "domain = ..=100, storage = pattern";
        let source = "struct Code(u32);";
        let error = item_failure(input, source);

        assert_eq!(
            error.to_string(),
            "pattern storage is a nightly feature; add `with = nightly`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("pattern").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn pattern_storage_needs_allowed_unsafe_code() {
        let input = "
            domain = ..=100,
            storage = pattern,
            unsafe_code = deny,
            with = nightly
        ";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(error, "pattern storage needs `unsafe_code = allow`");
    }

    #[test]
    fn pattern_storage_needs_a_domain() {
        let input = "storage = pattern, with = nightly";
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
        let input = "domain = ..=100, storage = pattern, with = nightly";
        let source = "struct Code(pub u32);";
        let error = item_error(input, source);

        assert_eq!(error, "pattern storage needs a private value field");
    }

    #[test]
    fn pattern_storage_needs_a_domain_narrower_than_the_raw_type() {
        let input = "domain = !{5}, storage = pattern, with = nightly";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "pattern storage needs a domain narrower than the raw type",
        );
    }

    #[test]
    fn pattern_storage_rejects_as_ref() {
        let input = "
            domain = ..=100,
            storage = pattern,
            with = [as_ref, nightly]
        ";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref cannot borrow the raw value of pattern storage; use \
            `storage = default` to keep the primitive",
        );
    }

    #[test]
    fn pattern_storage_writes_clone_and_comparisons_by_hand() {
        let input = "domain = ..=100, storage = pattern, with = nightly";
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
            "the `wrapping` profile stores the value in `Wrapping`, which \
            needs a private tuple field",
        );
    }

    #[test]
    fn denied_non_zero_storage_rejects_an_explicit_as_ref() {
        let input = "domain = 1.., with = as_ref, unsafe_code = deny";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "as_ref cannot borrow the raw value of NonZero storage under \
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
    fn default_non_zero_storage_borrows_by_a_pointer_cast() {
        let input = "domain = 1.., with = as_ref";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains(":: ptr :: from_ref"), "{expansion}");
    }

    #[test]
    fn default_enum_storage_builds_by_transmute() {
        let input = "domain = ..=100";
        let source = "struct Code(u8);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains(":: mem :: transmute"), "{expansion}");
    }

    #[test]
    fn default_reads_assume_the_hull() {
        let input = "domain = ..=1000";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains("assert_unchecked"), "{expansion}");
    }

    #[test]
    fn wrapping_storage_calls_no_unsafe_code() {
        let input = "profile = [wrapping {}, step], with = nightly";
        let source = "struct Code(u8);";
        let expansion = item_expansion(input, source);

        assert_eq!(unsafe_blocks(expansion), 0, "{input}");
    }

    #[test]
    fn layout_doc_states_enum_storage() {
        let input = "domain = ..=100";
        let source = "struct Code(u8);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains("# Layout"), "{expansion}");
        assert!(
            expansion.contains(
                "Stored as a `#[repr(u8)]` enum over `0..=100`: only the bit \
                patterns of `0..=100` are valid."
            ),
            "{expansion}",
        );
        assert!(
            expansion.contains("`storage = default` keeps the primitive."),
            "{expansion}",
        );
    }

    #[test]
    fn layout_doc_states_non_zero_storage() {
        let input = "domain = 1..";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "Stored as `NonZeroU32`: the bit pattern 0 is invalid, and \
                every read assumes `1..=4294967295` (`unsafe_code = allow`)."
            ),
            "{expansion}",
        );
        assert!(
            expansion.contains(
                "`without = non_zero` keeps the primitive; `unsafe_code = \
                deny` drops the read assumption."
            ),
            "{expansion}",
        );
    }

    #[test]
    fn layout_doc_states_the_niche_encoding() {
        let input = "domain = ..=250, storage = niche";
        let source = "struct Code(u8);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "Stored as `NonZeroU8`: it holds `!raw`, not the value, so the \
                bit pattern 0 is invalid, and every read assumes `0..=250`"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn layout_doc_states_the_niche_encoding_per_pointer_width() {
        let input = "domain = !{65535}, storage = niche";
        let source = "struct Code(usize);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "it holds `!raw` on 16-bit targets, \
                `raw.wrapping_sub(65535)` on 32-bit targets, \
                `raw.wrapping_sub(65535)` on 64-bit targets, not the value"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn layout_doc_states_the_assumed_hull() {
        let input = "domain = ..=1000";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "Stored as `u32`, but every read assumes `0..=1000` \
                (`unsafe_code = allow`)"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn layout_doc_is_absent_on_safe_primitive_storage() {
        let input = "domain = ..=1000, unsafe_code = deny";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(!expansion.contains("# Layout"), "{expansion}");
    }

    #[test]
    fn domain_doc_states_the_domain_and_its_panics() {
        let input = "domain = 1..=100";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains("# Domain"), "{expansion}");
        assert!(
            expansion.contains(
                "Valid values: `1..=100`. An operation whose result would \
                leave the domain panics"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn domain_doc_states_that_checked_types_do_not_panic() {
        let input = "konst = none, profile = checked, domain = 1..=100";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "Under the `checked` profile no generated operation panics"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn domain_doc_names_the_callbacks() {
        let input = "domain = 1.., valid = is_even, without = domain_consts";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains("Valid values: `1..`, accepted by `is_even`."),
            "{expansion}",
        );
    }

    #[test]
    fn domain_doc_names_the_published_domain_beside_refine() {
        let input = "domain = ..=100, refine = 1..=50";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "Valid values: `1..=50` (the published domain is `..=100`)."
            ),
            "{expansion}",
        );
    }

    #[test]
    fn domain_doc_is_absent_without_validation() {
        let input = "";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(!expansion.contains("# Domain"), "{expansion}");
    }

    #[test]
    fn type_docs_follow_the_items_own_documentation() {
        let input = "domain = 1..";
        let source = "/// Written by hand.\nstruct Code(u32);";
        let expansion = item_expansion(input, source).to_string();
        let own = expansion.find("Written by hand.");
        let generated = expansion.find("# Domain");

        assert!(own.is_some() && generated.is_some(), "{expansion}");
        assert!(own < generated, "{expansion}");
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
            "expected `none`, `read`, `stable`, or `nightly`",
        );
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
    }

    #[test]
    fn bare_profiles_require_separators() {
        let input = "profile = [circular point]";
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
            expansion.contains("Wrapping (__lhs) + :: core :: num :: Wrapping"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn const_wrapping_arithmetic_uses_wrapping_methods() {
        let input = "konst = nightly, profile = wrapping";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("__lhs . wrapping_add (__rhs)"),
            "{input}: {expansion}"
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
    fn panic_at_is_an_unknown_attribute() {
        let input = "konst = none, panic_at = nothing";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "unknown attribute", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("panic_at").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_assignment_when_operations_report_failure() {
        let input = "konst = none, profile = checked, with = assign";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "assign cannot report failure; the `checked` profile removes assignment operators",
        );
    }

    #[test]
    fn enforcement_is_an_unknown_attribute() {
        let input = "konst = none, enforcement = strict";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "unknown attribute", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("enforcement").unwrap(),
            "{input}",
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

        let input = "profile = circular { with = core_int }";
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
    fn rejects_assignment_override_for_raw_produce() {
        let input = "
            produce = u8,
            with = [assign]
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
        let input = "with = ord, without = partial_ord";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "`ord` needs `partial_ord`; remove both");
        assert_eq!(
            error.span().start().column,
            input.find("ord").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_eq_without_partial_eq() {
        let input = "with = eq, without = partial_eq";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "`eq` needs `partial_eq`; remove both");
        assert_eq!(
            error.span().start().column,
            input.find("eq").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_ord_without_eq() {
        let input = "with = ord, without = eq";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "`ord` needs `eq`; remove both");
        assert_eq!(
            error.span().start().column,
            input.find("ord").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_counter_profile_that_a_circular_one_clears() {
        let input = "profile = [counter, circular]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the counter API steps through a linear order, which circular \
            profiles lack; remove this profile or the circular one",
        );
        assert_eq!(
            error.span().start().column,
            input.find("counter").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_repeated_profile() {
        let input = "profile = [checked, sequential, checked]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated profile");
        assert_eq!(
            error.span().start().column,
            input.rfind("checked").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_repeated_friend() {
        let input = "friend = [_(Source) -> Within, _(Source) -> Rescale]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated friend");
        assert_eq!(
            error.span().start().column,
            input.rfind("Source").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_friend_without_capabilities() {
        let input = "friend = convert(Source) -> []";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a friend without capabilities generates nothing; declare `-> \
            Make` or another capability, or remove the friend",
        );
        assert_eq!(
            error.span().start().column,
            input.find("Source").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_self_produce_of_another_type() {
        let input = "produce = Self(_) -> u8";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`Self(_)` outputs the wrapper, so its target is `Self`; name a \
            conversion for another type: `conversion(_) -> Type`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("u8").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_bit_access_on_a_signed_type() {
        let input = "with = bit_access";
        let source = "struct Signed(i16);";
        let error = item_failure(input, source);

        assert_eq!(
            error.to_string(),
            "bit_access splits an unsigned value into parts; i16 is signed",
        );
        assert_eq!(
            error.span().start().column,
            input.find("bit_access").unwrap(),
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
    fn step_profile_needs_with_nightly() {
        let input = "profile = step";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the `step` profile implements the nightly `Step`; add \
            `with = nightly`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("step").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn step_profile_rejects_circular_profiles() {
        let input = "profile = [circular, step], with = nightly";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the `step` profile needs linear values; circular profiles wrap \
            around",
        );
        assert_eq!(
            error.span().start().column,
            input.find("step").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn step_profile_rejects_a_callback_at_the_callback() {
        let input = "profile = step, with = nightly, valid = is_even";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the `step` profile steps through the domain, which a `valid` \
            callback leaves unknown",
        );
        assert_eq!(
            error.span().start().column,
            input.find("is_even").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn step_profile_rejects_a_domain_with_a_hole() {
        let input = "profile = step, with = nightly, domain = ..10 | 20..";
        let source = "struct Code(u8);";
        let error = item_failure(input, source);

        assert_eq!(
            error.to_string(),
            "the `step` profile steps through a domain that is one interval \
            at every pointer width, but the domain is not one interval",
        );
    }

    #[test]
    fn step_profile_rejects_checked_overflow() {
        let input = "profile = [step, checked], with = nightly";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the `step` profile cannot report failure; the `checked` profile \
            reports a step past the domain or the type, which \
            `Step::forward` cannot return",
        );
        assert_eq!(
            error.span().start().column,
            input.find("step").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn step_profile_rejects_a_checked_wrapping_domain() {
        let input = "profile = [wrapping, step, checked], with = nightly, \
            domain = 1..=100";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert!(
            this.unwrap_err()
                .to_string()
                .starts_with("the `step` profile cannot report failure"),
            "{input}",
        );
    }

    #[test]
    fn step_profile_accepts_checked_wrapping_without_a_domain() {
        let input = "profile = [wrapping, step, checked], with = nightly";
        let this = syn::parse_str::<Cfg>(input);

        assert!(this.is_ok(), "{input}");
    }

    #[test]
    fn range_is_an_unknown_flag() {
        let input = "with = range";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(this.unwrap_err().to_string(), "unknown flag", "{input}");
    }

    #[test]
    fn operation_helper_flags_are_unknown() {
        let input = "without = fn_math_add";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(this.unwrap_err().to_string(), "unknown flag", "{input}");
    }

    #[test]
    fn preset_flags_are_unknown() {
        let input = "with = math_add";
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
            with = [assign]
        ";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("produce cannot retain assignment operators");

        assert_eq!(
            error.to_string(),
            "produce cannot generate assignment operators",
        );
    }

    #[test]
    fn rejects_assign_without_a_binary_operator() {
        let input = "profile = nominal, with = assign";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Code(u32);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "assign adds an assignment beside each binary operator with a \
            `Self` output, and this configuration generates none",
        );
        assert_eq!(
            error.span().start().column,
            input.find("assign").unwrap(),
            "{input}",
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
            `valid` callback, or the `checked` profile",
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
            profile = checked";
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

    #[test]
    fn primitive_left_rejects_a_primitive_without_rel_at_the_flag() {
        let input = "profile = sequential, with = primitive_left";
        let error = item_failure(input, "struct Ticket(u16);");

        assert_eq!(
            error.to_string(),
            "primitive_left needs `u16` to compare with the wrapper; declare \
            `_(u16) -> Rel`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("primitive_left").unwrap(),
            "{input}",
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
    fn default_or_panic_rejects_the_checked_profile() {
        let input = "konst = none, profile = checked, valid = is_small, \
            with = default_or_panic";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "default_or_panic panics when validation rejects the default, \
            which the `checked` profile rules out",
        );
    }

    #[test]
    fn default_is_const_only_under_nightly_konst() {
        let source = "#[derive(Default)] struct Count(u8);";
        let stable = item_expansion("konst = stable", source).to_string();
        let konst = item_expansion("konst = nightly", source).to_string();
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
            "float types support only the int, point, and checked profiles",
        );
    }

    #[test]
    fn float_rejects_the_step_profile_at_its_name() {
        let input = "profile = step, with = nightly";
        let failure =
            syn::parse::Parser::parse_str(Cfg::parse_float, input).unwrap_err();

        assert_eq!(
            failure.to_string(),
            "float types support only the int, point, and checked profiles",
        );
        assert_eq!(
            failure.span().start().column,
            input.find("step").unwrap(),
            "{input}",
        );
    }
}

/// The storage a profile selects: the value field's type, which a consumer
/// cannot name, read from the unhidden expansion.
#[cfg(test)]
mod storage_type {
    use quote::ToTokens as _;
    use syn::{
        Fields,
        Item,
        ItemStruct,
    };

    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;
    use crate::zmachinery::zz_hide::HideIn;

    fn storage_of(
        config: &str,
        source: &str,
    ) -> String {
        let cfg = syn::parse_str::<Cfg>(config);
        assert!(cfg.is_ok(), "{config}");
        let mut cfg = cfg.unwrap();
        cfg.hide_in = HideIn::Off;
        let item = syn::parse_str::<ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let item = item.unwrap();
        let name = item.ident.clone();
        let expansion = ekran(Box::new(cfg), item);
        assert!(expansion.is_ok(), "{config}: {source}");
        let file = syn::parse2::<syn::File>(expansion.unwrap());
        assert!(file.is_ok(), "{config}: {source}");
        let file = file.unwrap();
        let target = file.items.iter().find_map(|item| {
            return match item {
                Item::Struct(item) if item.ident == name => Some(item),
                _ => None,
            };
        });
        assert!(target.is_some(), "{config}: {source}");
        let Fields::Unnamed(fields) = &target.unwrap().fields
        else {
            panic!("{config}: {source}: the value field is not a tuple field");
        };
        return fields.unnamed[0].ty.to_token_stream().to_string();
    }

    #[test]
    fn wrapping_profile_selects_wrapping_storage() {
        let config = "konst = none, profile = wrapping {}";
        let storage = storage_of(config, "struct Sequence(u8);");

        assert_eq!(
            storage,
            ":: core :: num :: Wrapping < :: core :: primitive :: u8 >",
            "{config}"
        );
    }

    #[test]
    fn wrapping_non_zero_storage_wraps_the_non_zero_type() {
        let config = "konst = none, profile = wrapping {}, with = non_zero";
        let storage = storage_of(config, "struct Sequence(u8);");

        assert_eq!(
            storage,
            ":: core :: num :: Wrapping < :: core :: num :: NonZeroU8 >",
            "{config}"
        );
    }

    #[test]
    fn wrapping_point_keeps_wrapping_storage() {
        let config = "konst = none, profile = [wrapping, point], produce = u8";
        let storage = storage_of(config, "struct Point(u8);");

        assert_eq!(
            storage,
            ":: core :: num :: Wrapping < :: core :: primitive :: u8 >",
            "{config}"
        );
    }

    #[test]
    fn last_wrapping_profile_selects_wrapping_storage() {
        let config = "konst = none, profile = [circular {}, wrapping {}]";
        let storage = storage_of(config, "struct Sequence(u8);");

        assert_eq!(
            storage,
            ":: core :: num :: Wrapping < :: core :: primitive :: u8 >",
            "{config}"
        );
    }

    #[test]
    fn later_circular_profile_restores_primitive_storage() {
        let config = "konst = none, profile = [wrapping {}, circular {}]";
        let storage = storage_of(config, "struct Sequence(u8);");

        assert_eq!(storage, "u8", "{config}");
    }

    #[test]
    fn generic_wrapping_storage_wraps_the_non_zero_type() {
        let config = "konst = none, domain = 2..=100, profile = wrapping {}";
        let storage = storage_of(config, "struct Checked<T>(u32);");

        assert_eq!(
            storage,
            ":: core :: num :: Wrapping < :: core :: num :: NonZeroU32 >",
            "{config}"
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
    fn rejects_an_item_repr() {
        let source = "#[repr(transparent)] struct Port(u16);";
        let error = error_at(source, "#[repr");
        assert_eq!(error, "typekin writes the item's `#[repr]`", "{source}");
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

/// Primitive friends without a conversion cast with `as`: only `Make` may
/// narrow, and only where it can report the values that do not fit.
#[cfg(test)]
mod primitive_friends {
    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;

    fn error(
        config: &str,
        source: &str,
    ) -> String {
        let config = syn::parse_str::<Cfg>(config);
        assert!(config.is_ok(), "{source}");
        let item = syn::parse_str::<syn::ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(config.unwrap()), item.unwrap());
        assert!(expansion.is_err(), "{source}");
        return expansion.unwrap_err().to_string();
    }

    #[test]
    fn rejects_a_lossy_relation_friend() {
        let config = "domain = ..=10, friend = _(u16) -> [Rel, Math]";
        let error = error(config, "struct A(u8);");

        assert_eq!(
            error,
            "u16 -> u8 is lossy; primitive `Rel` friends must convert exactly",
            "{config}",
        );
    }

    #[test]
    fn rejects_a_friend_lossy_at_one_pointer_width() {
        let config = "friend = _(u64) -> Math";
        let error = error(config, "struct A(usize);");

        assert_eq!(
            error,
            "u64 -> usize is lossy at 16-bit pointer width; primitive `Math` \
            friends must convert exactly",
            "{config}",
        );
    }

    #[test]
    fn rejects_a_narrowing_friend_without_an_invalid_variant() {
        let config =
            "profile = checked, error = AError, friend = _(u64) -> Make";
        let error = error(config, "struct A(u8);");

        assert_eq!(
            error,
            "`u64` may not fit `u8`, and without validation `error = AError` \
            has no `Invalid` variant to report it",
            "{config}",
        );
    }
}
