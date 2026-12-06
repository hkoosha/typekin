#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;
    use syn::ItemEnum;

    use crate::bitflag::{
        BitFlag,
        Cfg,
        ekran,
    };
    use crate::zmachinery::zz_lib::Konsts;

    fn expand(source: &str) -> syn::Result<TokenStream> {
        let configuration = syn::parse_str::<Cfg>("konst = none, repr = u8")?;
        let item = syn::parse_str::<ItemEnum>(source)?;
        return ekran(Box::new(configuration), item);
    }

    #[test]
    fn attrs_friends_and_konst() {
        let it = "
            friend = crate::convert(crate::source::Source) -> Bit,
            konst = stable
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
    }

    #[test]
    fn rejects_dangling_friend() {
        let it = "
            friend = convert(Source) -> Bit,
            convert(Other) -> Bit
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_dangling_friend_in_integral() {
        let it = "
            integral = [
                friend = _(Source) -> Math,
                _(Other) -> Math
            ]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_incomplete_friend() {
        let it = "
            friend =
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_incomplete_friend_in_integral() {
        let it = "
            integral = [friend =]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_incomplete_friend_combined() {
        let it = "
            friend =,
            integral = []
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_incomplete_friend_in_integral_combined() {
        let it = "
            integral = [
                friend =,
                valid = is_valid
            ]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_invalid_cap() {
        let it = "
            friend = convert(Source) -> [Bit, 1]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_ord_without_partial_ord_in_integral() {
        let it = "integral = [without = partial_ord]";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "`ord` needs `partial_ord`; remove both");
    }

    #[test]
    fn rejects_unknown_root_capability_at_its_span() {
        let it = "friend = convert(Source) -> Inspector";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "unknown capability", "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("Inspector").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn domain_consts_reject_a_variant_of_the_same_name() {
        let it = "repr = u8, integral = [domain = ..=3, with = domain_consts]";
        let source = "enum Level { Low = 1, MAX = 2 }";
        let configuration = syn::parse_str::<Cfg>(it);
        assert!(configuration.is_ok(), "{it}");
        let item = syn::parse_str::<ItemEnum>(source);
        assert!(item.is_ok(), "{source}");
        let this = ekran(Box::new(configuration.unwrap()), item.unwrap());
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`with = domain_consts` generates `LevelValue::MAX`, the name of \
            this variant's constant; rename the variant or remove \
            `with = domain_consts`",
        );
        assert_eq!(
            error.span().start().column,
            source.find("MAX").unwrap(),
            "{source}",
        );
    }

    const ROOT_VALUE_CAPABILITY: &str = "bitflag root friends only support `Bit`; declare value capabilities in `integral = [friend = ...]`";

    fn assert_root_capability_rejected(
        it: &str,
        capability: &str,
    ) {
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), ROOT_VALUE_CAPABILITY, "{it}");
        assert_eq!(
            error.span().start().column,
            it.find(capability).unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_root_make_capability_at_its_span() {
        let it = "friend = convert(Source) -> [Bit, Make]";
        assert_root_capability_rejected(it, "Make");
    }

    #[test]
    fn rejects_root_math_capability_at_its_span() {
        let it = "friend = convert(Source) -> Math";
        assert_root_capability_rejected(it, "Math");
    }

    #[test]
    fn rejects_root_cmp_capability_at_its_span() {
        let it = "friend = convert(Source) -> Cmp";
        assert_root_capability_rejected(it, "Cmp");
    }

    #[test]
    fn rejects_invalid_cap_in_integral() {
        let it = "
            integral = [friend = _(Source) -> Inspector]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_unknown_attr() {
        let it = "
            friend = _(Source) -> Bit,
            unknown = true
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_unknown_attr_in_integral_combined() {
        let it = "
            integral = [
                friend = _(Source) -> [Math, Bit],
                unknown = true
            ]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_duplicated_friends() {
        let it = "
            friend = _(Source) -> Bit,
            friend = []
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_unknown_attr_in_integral() {
        let it = "
            integral = [unknown = true]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_unsafe_code_in_nested_integral_configuration() {
        let it = "integral = [unsafe_code = deny]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "unsafe_code belongs on the bitflag root, not in integral = [..]",
        );
    }

    #[test]
    fn rejects_allowed_unsafe_code_beside_lax() {
        let it = "enforcement = lax, unsafe_code = allow";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "unsafe_code = allow rests on checks that run in every build; \
            enforcement = lax runs them only with debug assertions",
        );
    }

    #[test]
    fn rejects_narrow_storage_in_nested_integral_configuration() {
        let it = "integral = [domain = ..=3, storage = narrow]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "bitflag value types keep the enum's representation; remove \
            `storage = narrow`",
        );
    }

    #[test]
    fn rejects_pattern_storage_in_nested_integral_configuration() {
        let it = "integral = [domain = ..=3, storage = pattern]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "bitflag value types derive `Clone` and `PartialEq`, which a \
            pattern-type field does not support; remove `storage = pattern`",
        );
    }

    #[test]
    fn rejects_neg_in_nested_integral_configuration() {
        let it = "integral = [with = math_neg]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "bitflag value types have no `math_neg`; the complement of a set \
            of flags is `!`",
        );
    }

    #[test]
    fn rejects_tree_in_nested_integral_configuration() {
        let it = "integral = [tree = Direction { In }]";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "bitflag integral configuration does not support tree",
        );
        assert_eq!(error.span().start().line, 1, "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("tree").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_panic_at_in_nested_integral_configuration() {
        let it = "integral = [panic_at = nothing]";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "panic_at belongs on integral types, not in integral = [..]",
        );
        assert_eq!(error.span().start().line, 1, "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("panic_at").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_enforcement_in_nested_integral_configuration() {
        let it = "integral = [enforcement = strict]";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "enforcement belongs on the bitflag root, not in integral = [..]",
        );
        assert_eq!(error.span().start().line, 1, "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("enforcement").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_konst_in_nested_integral_configuration() {
        let it = "integral = [konst = stable]";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "constness is specified in multiple places",
        );
        assert_eq!(error.span().start().line, 1, "{it}");
        assert_eq!(
            error.span().start().column,
            it.find("konst").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_produce_in_integral() {
        let it = "
            integral = [
                produce = FlagValue::into_output(_) -> Output
            ]
        ";
        let error = syn::parse_str::<Cfg>(it)
            .expect_err("bitflag values cannot have a custom produced type");

        assert_eq!(
            error.to_string(),
            "bitflag integral configuration does not support produce",
        );
    }

    #[test]
    fn rejects_raw_produce_in_integral() {
        let it = "
            integral = [
                produce = u8
            ]
        ";
        let parsed = syn::parse_str::<Cfg>(it);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "bitflag integral configuration does not support produce",
        );
        assert_eq!(
            error.span().start().column,
            it.lines().nth(2).unwrap().find("u8").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_non_default_profile_in_integral() {
        let it = "
            integral = [
                profile = [
                    int {},
                    circular {},
                ]
            ]
        ";
        let error = syn::parse_str::<Cfg>(it)
            .expect_err("bitflag values cannot use restricted profiles");

        assert_eq!(
            error.to_string(),
            "bitflag integral configuration only supports the default profile",
        );
    }

    #[test]
    fn rejects_facets_in_integral() {
        let input = "
            integral = [
                facet = []
            ]
        ";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("bitflag values cannot use integral facets");

        assert_eq!(
            error.to_string(),
            "bitflag integral configuration does not support facets",
        );
    }

    #[test]
    fn rejects_non_zero_in_integral() {
        let error = syn::parse_str::<Cfg>("integral = [with = non_zero]")
            .expect_err("bitflag values require a zero identity");

        assert_eq!(
            error.to_string(),
            "bitflag integral configuration does not support `non_zero`",
        );
    }

    #[test]
    fn rejects_integral_domain_that_excludes_zero() {
        let error = syn::parse_str::<Cfg>("integral = [domain = 1..]")
            .expect_err("bitflag domains must contain zero");

        assert_eq!(
            error.to_string(),
            "bitflag integral domain must include zero",
        );
    }

    #[test]
    fn rejects_negative_pointer_domain_in_integral() {
        let input = "
            konst = none,
            integral = [
                domain = isize::MIN..-2_147_483_648 | -isize::MAX..0
            ]
        ";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "bitflag integral domain must include zero",
        );
    }

    #[test]
    fn stable_konst_leaves_math_non_const() {
        let it = "konst = stable";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
        let config = this.unwrap();

        assert!(!config.int.konst_for(&[Konsts::Math]), "{it}");
    }

    #[test]
    fn accepts_konst_none() {
        let it = "
            konst = none
        ";
        let config = syn::parse_str::<Cfg>(it)
            .expect("top-level none konst should parse");
        assert_eq!(
            config.int.wide.konst,
            crate::zmachinery::zz_lib::Konst::None
        );
    }

    #[test]
    fn repr_defaults_to_transparent_value() {
        let it = "";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
        let config = this.unwrap();

        assert!(config.bit.has(BitFlag::Repr), "{it}");
    }

    #[test]
    fn with_repr_keeps_transparent_value() {
        let it = "with = repr";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
        let config = this.unwrap();

        assert!(config.bit.has(BitFlag::Repr), "{it}");
    }

    #[test]
    fn without_repr_drops_transparent_value() {
        let it = "without = repr";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
        let config = this.unwrap();

        assert!(!config.bit.has(BitFlag::Repr), "{it}");
    }

    #[test]
    fn rejects_a_repr_attribute_on_the_enum() {
        let source = "#[repr(u8)] pub enum Flag { Read = 1 }";
        let this = expand(source);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "bitflag sets the enum's representation from its arguments; \
            write `repr = TYPE` there instead of `#[repr(..)]`",
            "{source}",
        );
        assert_eq!(error.span().start().column, 0, "{source}");
    }

    #[test]
    fn requires_the_repr_key() {
        let input = "konst = none";
        let source = "pub enum Flag { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "bitflag requires `repr = <numeric type>`",
            "{input}",
        );
    }

    #[test]
    fn rejects_an_unknown_serde_mode() {
        let it = "serde = compact";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "expected `auto`, `name`, or `value`",
            "{it}",
        );
        assert_eq!(
            error.span().start().column,
            it.find("compact").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_nested_serde_beside_the_root_serde() {
        let it = "serde = auto, integral = [with = serde]";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the bitflag root's `serde = ...` already serializes the value \
            type; remove `serde` from integral = [..]",
            "{it}",
        );
        assert_eq!(
            error.span().start().column,
            it.rfind("serde").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_nested_serde_before_the_root_serde() {
        let it = "integral = [with = serde], serde = value";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the bitflag root's `serde = ...` already serializes the value \
            type; remove `serde` from integral = [..]",
            "{it}",
        );
        assert_eq!(
            error.span().start().column,
            it.find("serde").unwrap(),
            "{it}",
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
    fn conflicting_const_flags_report_the_second_setting() {
        let input = "with = konst_value, without = konst_value";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "flag specified in both `with` and `without`",
            "{input}",
        );
        assert_eq!(
            error.span().start().column,
            input.rfind("konst_value").unwrap(),
            "{input}",
        );
    }

    /// The error of expanding `source` under `input`.
    fn expansion_error(
        input: &str,
        source: &str,
    ) -> syn::Error {
        let configuration = syn::parse_str::<Cfg>(input);
        assert!(configuration.is_ok(), "{input}");
        let item = syn::parse_str::<ItemEnum>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(Box::new(configuration.unwrap()), item.unwrap());
        assert!(expansion.is_err(), "{input}: {source}");
        return expansion.unwrap_err();
    }

    #[test]
    fn error_rejects_a_value_type_without_validation() {
        let input = "konst = none, repr = u8, integral = [error = PermError]";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`error = PermError` needs something to reject: a `domain`, a \
            `valid` callback, or `panic_at` below `anything`",
        );
    }

    #[test]
    fn error_rejects_a_value_type_without_integral_impls() {
        let input = "
            konst = none,
            repr = u8,
            without = impl_value,
            integral = [domain = ..=3, error = PermError]
        ";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`error` configures the value type's integral impls, which \
            `without = impl_value` removes",
        );
        assert_eq!(
            error.span().start().column,
            input.lines().nth(4).unwrap().find("PermError").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn value_type_of_the_whole_type_never_takes_enum_storage() {
        let input = "konst = none, repr = u8, integral = [storage = enum]";
        let source = "enum Perm { Read = 1, Write = 2 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "enum storage needs a domain with one hull at every pointer width",
        );
    }

    #[test]
    fn rejects_incompatible_konst() {
        let input = "konst = none, with = konst_value, integral = [without = konst_value]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "this value is not compatible with own konst config of bitflag",
            "{input}",
        );
        assert_eq!(
            error.span().start().column,
            input.rfind("konst_value").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_text_only_konst_flag() {
        let result = syn::parse_str::<Cfg>("with = [konst_text_access]");
        let error = result.unwrap_err();

        assert_eq!(error.to_string(), "unknown flag");
    }

    #[test]
    fn default_konst_is_stable() {
        let it = "friend = [Foo(u8) -> Bit]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
        let config = this.unwrap();

        assert_eq!(
            config.int.wide.konst,
            crate::zmachinery::zz_lib::Konst::Stable,
            "{it}"
        );
        assert!(!config.int.konst_for(&[Konsts::Math]), "{it}");
    }

    #[test]
    fn rejects_friendship_trait_configuration() {
        let it = "
            with = [trait_seal],
            integral = [konst = none]
        ";

        let error = syn::parse_str::<Cfg>(it).unwrap_err();

        assert_eq!(error.to_string(), "unknown flag");
    }

    #[test]
    fn accept_flag_friend_and_integral_friend() {
        let it = "
            friend = [
                convert(Source) -> Bit
            ],
            integral = [
                friend = [Foo(Other) -> Math]
            ]
        ";

        let config = syn::parse_str::<Cfg>(it);
        assert!(config.is_ok(), "{it}");
        let config = config.unwrap();

        let friend = config.friends.iter().next().unwrap();

        assert!(friend.capabilities.contains(&syn::parse_quote!(Bit)));
        assert!(friend.conv.as_ref().unwrap().is_ident("convert"));
        assert!(friend.ty.path().is_ident("Source"));
    }

    #[test]
    fn rejects_duplicated_with_attr() {
        let it = "
            with = [display, display]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_with_unsupported_attr() {
        let it = "
            with = [display, display_names]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_without_unsupported_attr() {
        let it = "
            konst = none,
            without = [display_names]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_conflicting_with_and_without_attributes() {
        let it = "
            with = [display],
            without = [display]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_generic_enum_at_its_parameters() {
        let source = "pub enum Flag<T> { Read = 1 }";
        let this = expand(source);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "bitflag does not support generic enums",
            "{source}",
        );
        assert_eq!(
            error.span().start().column,
            source.find("T>").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn rejects_generic_enum_at_its_where_clause() {
        let source = "pub enum Flag where u8: Copy { Read = 1 }";
        let this = expand(source);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "bitflag does not support generic enums",
            "{source}",
        );
        assert_eq!(
            error.span().start().column,
            source.find("where").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn iterator_functions_carry_no_must_use() {
        let source = "pub enum Flag { Read = 1 }";
        let this = expand(source);
        assert!(this.is_ok(), "{source}");
        let expansion = this.unwrap().to_string();
        let head_of = |function: &str| {
            let at = expansion.find(function).unwrap_or(0);
            let start = expansion[..at].rfind('}').map_or(0, |it| it + 1);
            return &expansion[start..at];
        };
        let iterator = head_of("fn iter_known_flags (");
        let option = head_of("fn from_bits (");

        assert!(
            iterator.contains("# [inline (always)]"),
            "{source}: {iterator}"
        );
        assert!(!iterator.contains("# [must_use]"), "{source}: {iterator}");
        assert!(option.contains("# [must_use]"), "{source}: {option}");
    }
}

#[cfg(test)]
mod typekin_friends {
    use crate::bitflag::Cfg;

    #[test]
    fn root_via_friend_is_rejected() {
        let it = "friend = _(Source) via Mask -> Bit";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "bitflag root friends do not construct; declare a `via` friend \
            in `integral = [friend = ...]`",
            "{it}",
        );
    }

    #[test]
    fn root_typekin_friend_is_rejected() {
        let it = "friend = typekin _(Source) -> Bit";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "bitflag root friends do not construct; declare a `typekin` \
            friend in `integral = [friend = ...]`",
            "{it}",
        );
    }
}

#[cfg(test)]
mod wording {
    use crate::bitflag::Cfg;

    #[test]
    fn nested_integral_rejects_the_noun() {
        let it = r#"integral = [noun = "access"]"#;
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        assert_eq!(
            this.unwrap_err().to_string(),
            "noun belongs on the bitflag root, not in integral = [..]",
        );
    }

    #[test]
    fn nested_integral_rejects_the_message() {
        let it = r#"integral = [message = "bad access"]"#;
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        assert_eq!(
            this.unwrap_err().to_string(),
            "message belongs on the bitflag root, not in integral = [..]",
        );
    }

    #[test]
    fn root_rejects_a_quote_in_the_noun() {
        let it = r#"noun = "user's access""#;
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        assert_eq!(
            this.unwrap_err().to_string(),
            "failure messages never contain a quote or a backtick; remove '\\''",
        );
    }
}
