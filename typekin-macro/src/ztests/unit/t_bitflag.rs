#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;
    use syn::ItemEnum;

    use crate::machinery::lib::Konsts;
    use crate::typ::bitflag::cfg::Cfg;
    use crate::typ::bitflag::maker::ekran;

    fn expand(source: &str) -> syn::Result<TokenStream> {
        let configuration = syn::parse_str::<Cfg>(
            "without = external, konst = false, repr = u8",
        )?;
        let item = syn::parse_str::<ItemEnum>(source)?;
        return ekran(Box::new(configuration), item);
    }

    #[test]
    fn attrs_friends_and_konst() {
        let it = "
            mapped = Bit for crate::convert(crate::source::Source),
            konst = true
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
    }

    #[test]
    fn rejects_disabling_the_facet_only_for_the_value_type() {
        let input = "repr = u8, integral = [without = external]";
        let error = syn::parse_str::<Cfg>(input).unwrap_err();
        assert_eq!(
            error.to_string(),
            "`external` belongs on the bitflag root, not in integral = [..]",
        );
        assert_eq!(
            error.span().start().column,
            input.find("external").unwrap()
        );
    }

    #[test]
    fn root_friend_rejects_a_malformed_entry() {
        for entry in [
            "",
            "Bit + 1 for Source",
            "Bit for Source, Bit for Other",
        ] {
            let it = format!("friend = {entry}");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
        }
    }

    #[test]
    fn integral_friend_rejects_a_malformed_entry() {
        for entry in [
            "",
            "Inspector for Source",
            "Math for Source, Math for Other",
        ] {
            let it = format!("integral = [friend = {entry}]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
        }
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
                domain = self::is_valid(_)
            ]
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_ord_without_partial_ord_in_integral() {
        let it = "integral = [with = ord, without = partial_ord]";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "`ord` needs `partial_ord`; remove both");
    }

    #[test]
    fn rejects_unknown_root_capability_at_its_span() {
        let it = "mapped = Inspector for convert(Source)";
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
    fn rejects_a_root_value_capability_beside_bit_at_its_span() {
        let it = "mapped = Bit + Make for convert(Source)";
        assert_root_capability_rejected(it, "Make");
    }

    #[test]
    fn rejects_root_value_capabilities_at_their_span() {
        for capability in [
            "Make",
            "Math",
            "Rel",
        ] {
            let it = format!("friend = {capability} for u8");
            assert_root_capability_rejected(&it, capability);
        }
    }

    #[test]
    fn rejects_a_root_friend_without_capabilities() {
        let it = "mapped = convert(Source)";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a bitflag root friend needs its capability: write `Bit for Type`",
        );
        assert_eq!(
            error.span().start().column,
            it.find("Source").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_a_repeated_root_friend() {
        let it = "friend = Bit for Source, mapped = Bit for convert(Source)";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "declared under both `friend` and `mapped`; keep one"
        );
        assert_eq!(
            error.span().start().column,
            it.rfind("Source").unwrap(),
            "{it}",
        );
    }

    #[test]
    fn rejects_unknown_attr() {
        let it = "
            friend = Bit for Source,
            unknown = true
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
    }

    #[test]
    fn rejects_duplicated_friends() {
        let it = "
            friend = Bit for Source,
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
    fn value_copy_flags_are_unknown() {
        for flag in [
            "clone",
            "copy",
        ] {
            let input = format!("integral = [without = {flag}]");
            let parsed = syn::parse_str::<Cfg>(&input);
            assert!(parsed.is_err(), "{input}");
            let error = parsed.unwrap_err();

            assert_eq!(error.to_string(), "unknown flag", "{input}");
            assert_eq!(
                error.span().start().column,
                input.find(flag).unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn rejects_narrow_storage_in_nested_integral_configuration() {
        let it = "integral = [domain = ..=3, overlay = narrow_storage]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "bitflag value types keep the enum's representation; remove \
            `narrow_storage`",
        );
    }

    #[test]
    fn rejects_pattern_storage_in_nested_integral_configuration() {
        let it = "integral = [domain = ..=3, overlay = pattern_storage]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "bitflag value types derive `Clone` and `PartialEq`, which a \
            pattern-type field does not support; remove `pattern_storage`",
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
    fn rejects_konst_in_nested_integral_configuration() {
        let it = "integral = [konst = false]";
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
    fn rejects_an_integral_overlay_beyond_storage_at_its_name() {
        for overlay in [
            "[int {}, circular {}]",
            "[niche_storage, int]",
            "int",
        ] {
            let it = format!("integral = [domain = ..=3, overlay = {overlay}]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                "bitflag integral configuration only supports storage overlays",
                "{it}",
            );
            assert_eq!(
                error.span().start().column,
                it.rfind("int").unwrap(),
                "{it}",
            );
        }
    }

    #[test]
    fn rejects_the_unsafe_overlay_in_integral_at_its_name() {
        let it = "integral = [domain = ..=3, overlay = unsafe]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`unsafe` belongs on the bitflag root, not in integral = [..]",
        );
        assert_eq!(error.span().start().column, it.find("unsafe").unwrap());
    }

    #[test]
    fn root_rejects_an_overlay_other_than_a_plain_unsafe() {
        for (overlay, at, expected) in [
            (
                "sequential",
                "sequential",
                "only the `unsafe` overlay is supported here, not `sequential`",
            ),
            ("[unsafe, unsafe]", "unsafe", "duplicated overlay"),
            (
                "unsafe { with = hash }",
                "hash",
                "`with` and `without` belong on the type itself here, not in \
                the `unsafe` overlay",
            ),
        ] {
            let it = format!("repr = u8, overlay = {overlay}");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), expected, "{it}");
            assert_eq!(
                error.span().start().column,
                it.rfind(at).unwrap(),
                "{it}",
            );
        }
    }

    #[test]
    fn accepts_integral_storage_overlays() {
        for overlay in [
            "enum_storage",
            "niche_storage",
            "plain_storage",
        ] {
            let it = format!("integral = [domain = ..=3, overlay = {overlay}]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_ok(), "{it}: {:?}", this.err());
        }
    }

    #[test]
    fn rejects_non_zero_in_integral() {
        let error = syn::parse_str::<Cfg>("integral = [with = non_zero]")
            .expect_err("bitflag values require a zero identity");

        assert_eq!(
            error.to_string(),
            "`with = non_zero` is not supported; exclude zero in the \
            `domain` instead",
        );
    }

    #[test]
    fn rejects_integral_domain_that_excludes_zero() {
        let input = "konst = false, repr = u8, integral = [domain = 1..]";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "bitflag integral domain must include zero",
        );
    }

    #[test]
    fn rejects_negative_pointer_domain_in_integral() {
        let input = "
            konst = false,
            repr = isize,
            integral = [
                domain = isize::MIN..-2_147_483_648 | -isize::MAX..0
            ]
        ";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "bitflag integral domain must include zero",
        );
    }

    #[test]
    fn rejects_integral_domain_that_excludes_zero_at_its_repr_s_width() {
        let input = "
            konst = false,
            repr = u8,
            integral = [domain = count_zeros !in {8}]
        ";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "bitflag integral domain must include zero",
        );
    }

    #[test]
    fn konst_false_turns_constness_off() {
        let it = "
            konst = false
        ";
        let config =
            syn::parse_str::<Cfg>(it).expect("a root `konst` should parse");
        assert_eq!(config.int.wide.konst, crate::machinery::lib::Konst::None);
    }

    #[test]
    fn rejects_a_repr_attribute_on_the_enum() {
        let source = "#[repr(u8)] pub enum Flag { Read = 1 }";
        let this = expand(source);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "typekin writes the item's `#[repr]`",
            "{source}",
        );
        assert_eq!(error.span().start().column, 0, "{source}");
    }

    #[test]
    fn requires_the_repr_key() {
        let input = "konst = false";
        let source = "pub enum Flag { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "bitflag requires `repr = <integer type>`",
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
        let input = "konst = false, repr = u8, integral = [error = PermError]";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`error = PermError` needs something to reject: a `domain` or the `checked` overlay",
        );
    }

    #[test]
    fn rejects_an_enum_without_variants() {
        let input = "konst = false, repr = u8";
        let source = "enum Perm {}";
        let error = expansion_error(input, source);

        assert_eq!(error.to_string(), "a bitflag needs at least one variant");
        assert_eq!(
            error.span().start().column,
            source.find("Perm").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn rejects_a_variant_named_like_the_core_bits_bits() {
        let input = "konst = false, repr = u8";
        let source = "enum Perm { Read = 1, BITS = 2 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`core_bits` generates `PermValue::BITS`, the name of this \
            variant's constant; rename the variant or write \
            `without = core_bits` in integral = [..]",
        );
        assert_eq!(
            error.span().start().column,
            source.find("BITS").unwrap(),
            "{source}",
        );
    }

    #[test]
    fn raw_identifier_does_not_hide_a_bits_collision() {
        let source = "enum Perm { r#BITS = 1 }";
        let input = "konst = false, repr = u8, with = external";
        let error = expansion_error(input, source);

        assert!(error.to_string().contains("`PermValue::BITS`"));
        assert_eq!(error.span().start().column, source.find("r#BITS").unwrap());
    }

    #[test]
    fn rejects_bits_without_the_facet_without_constness() {
        let input = "repr = u8, without = external, konst = false";
        let source = "enum Perm { BITS = 1 }";
        let error = expansion_error(input, source);

        assert!(error.to_string().contains("`PermValue::BITS`"));
        assert_eq!(error.span().start().column, source.find("BITS").unwrap());
    }

    #[test]
    fn rejects_a_core_group_other_than_core_bits() {
        let input = "konst = false, repr = u8, integral = [with = core_math]";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "bitflag value types have no `core_math`; a set of flags keeps \
            only `core_bits`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("core_math").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn value_type_of_the_whole_type_never_takes_enum_storage() {
        let input =
            "konst = false, repr = u8, integral = [overlay = enum_storage]";
        let source = "enum Perm { Read = 1, Write = 2 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "enum storage needs a domain with one hull at every pointer width",
        );
    }

    #[test]
    fn root_constness_reaches_the_nested_validation() {
        for (konst, expected) in [
            (false, false),
            (true, true),
        ] {
            let it = format!("konst = {konst}");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_ok(), "{it}");
            let config = this.unwrap();

            assert_eq!(
                config.int.wide.konst.enables(&[Konsts::TryMake]),
                expected,
                "{it}"
            );
        }
    }

    #[test]
    fn rejects_friendship_trait_configuration() {
        let it = "
            with = [trait_seal],
            integral = [konst = false]
        ";

        let error = syn::parse_str::<Cfg>(it).unwrap_err();

        assert_eq!(error.to_string(), "unknown flag");
    }

    #[test]
    fn accept_flag_friend_and_integral_friend() {
        let it = "
            mapped = Bit for convert(Source),
            integral = [
                mapped = Math for Foo(Other)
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
    fn with_and_without_reject_an_unknown_flag() {
        for key in [
            "with",
            "without",
        ] {
            let it = format!("{key} = [display_names]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
        }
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

    #[cfg(all(test, not(feature = "nightly")))]
    mod nightly_off {
        use super::*;

        #[test]
        fn friends_and_operators_are_not_const() {
            let it = "konst = true";
            let this = syn::parse_str::<Cfg>(it);
            assert!(this.is_ok(), "{it}");
            let config = this.unwrap();

            assert!(!config.int.konst_for(&[Konsts::Friendship]), "{it}");
            assert!(!config.int.konst_for(&[Konsts::Math]), "{it}");
        }
    }

    #[cfg(all(test, feature = "nightly"))]
    mod nightly_on {
        use super::*;

        #[test]
        fn friends_and_operators_are_const() {
            let it = "konst = true";
            let this = syn::parse_str::<Cfg>(it);
            assert!(this.is_ok(), "{it}");
            let config = this.unwrap();

            assert!(config.int.konst_for(&[Konsts::Friendship]), "{it}");
            assert!(config.int.konst_for(&[Konsts::Math]), "{it}");
        }
    }
}

#[cfg(test)]
mod wording {
    use crate::typ::bitflag::cfg::Cfg;

    #[test]
    fn nested_integral_rejects_the_wording() {
        for key in [
            "message",
            "noun",
        ] {
            let it = format!("integral = [{key} = \"access\"]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");

            assert_eq!(
                this.unwrap_err().to_string(),
                format!(
                    "{key} belongs on the bitflag root, not in integral = [..]"
                ),
                "{it}",
            );
        }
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
