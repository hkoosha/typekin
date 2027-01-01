#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;
    use syn::ItemEnum;

    use crate::machinery::lib::Konsts;
    use crate::typ::bitflag::cfg::Cfg;
    use crate::typ::bitflag::maker::ekran;

    fn expand(source: &str) -> syn::Result<TokenStream> {
        let configuration =
            syn::parse_str::<Cfg>("without = konst, repr = u8")?;
        let item = syn::parse_str::<ItemEnum>(source)?;
        return ekran(Box::new(configuration), item);
    }

    #[test]
    fn attrs_friends_and_konst() {
        let it = "
            mapped = Bit for crate::convert(crate::source::Source),
            overlay = konst
        ";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_ok(), "{it}");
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
    fn rejects_a_root_conversion_with_a_return_type() {
        let it = "mapped = Bit for convert(Source) -> u64";
        let this = syn::parse_str::<Cfg>(it);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "a bitflag root friend declares no return type; the function \
            returns the primitive",
        );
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
    fn value_copy_parts_are_unknown() {
        for flag in [
            "clone",
            "copy",
        ] {
            let input = format!("integral = [without = {flag}]");
            let parsed = syn::parse_str::<Cfg>(&input);
            assert!(parsed.is_err(), "{input}");
            let error = parsed.unwrap_err();

            assert_eq!(error.to_string(), "unknown part", "{input}");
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
    fn rejects_root_parts_in_nested_integral_configuration() {
        for (it, part) in [
            ("integral = [overlay = konst]", "konst"),
            ("integral = [without = konst]", "konst"),
            ("integral = [overlay = error]", "error"),
            ("integral = [without = error]", "error"),
        ] {
            let this = syn::parse_str::<Cfg>(it);
            assert!(this.is_err(), "{it}");
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                format!(
                    "`{part}` belongs on the bitflag root, not in \
                    integral = [..]"
                ),
                "{it}",
            );
            assert_eq!(error.span().start().line, 1, "{it}");
            assert_eq!(
                error.span().start().column,
                it.find(part).unwrap(),
                "{it}",
            );
        }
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
            "[int, circular]",
            "[niche_storage, int]",
            "int",
        ] {
            let it = format!("integral = [domain = ..=3, overlay = {overlay}]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                "bitflag integral configuration only supports storage overlays \
                and features",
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
    fn root_rejects_an_unknown_overlay_at_its_name() {
        for name in [
            "sequential",
            "enum_storage",
            "checked",
            "serde",
            "make_value",
            "ordering",
        ] {
            let it = format!("repr = u8, overlay = [unsafe, {name}]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), "unknown overlay", "{it}");
            assert_eq!(
                error.span().start().column,
                it.find(name).unwrap(),
                "{it}",
            );
        }
    }

    #[test]
    fn root_takes_its_own_features_and_parts() {
        for it in [
            "overlay = [unsafe, debug, display, error, hash, konst]",
            "without = [debug, display, hash, konst, make_value]",
            "overlay = Display, without = Hash",
        ] {
            let this = syn::parse_str::<Cfg>(it);
            assert!(this.is_ok(), "{it}: {:?}", this.err());
        }
    }

    #[test]
    fn accepts_integral_storage_overlays_and_features() {
        for overlay in [
            "enum_storage",
            "niche_storage",
            "plain_storage",
            "[display, enum_storage, from_str, core_methods]",
        ] {
            let it = format!("integral = [domain = ..=3, overlay = {overlay}]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_ok(), "{it}: {:?}", this.err());
        }
    }

    #[test]
    fn rejects_integral_domain_that_excludes_zero() {
        let input = "without = konst, repr = u8, integral = [domain = 1..]";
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
            without = konst,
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
            without = konst,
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
            without = konst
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
        let input = "without = konst";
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
        let it = "serde = auto, integral = [overlay = serde]";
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
        let it = "integral = [overlay = serde], serde = value";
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
    fn repeated_part_is_rejected_at_the_repetition() {
        let input = "without = [hash, debug, Hash]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated part", "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("Hash").unwrap(),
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
        let input = "without = konst, repr = u8, overlay = error";
        let source = "enum Perm { Read = 1 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "`error` needs something to reject: a `domain` or the `checked` overlay",
        );
    }

    #[test]
    fn rejects_an_enum_without_variants() {
        let input = "without = konst, repr = u8";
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
        let input = "without = konst, repr = u8";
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
        let input = "without = konst, repr = u8";
        let error = expansion_error(input, source);

        assert!(error.to_string().contains("`PermValue::BITS`"));
        assert_eq!(error.span().start().column, source.find("r#BITS").unwrap());
    }

    #[test]
    fn rejects_integral_features_of_a_number_at_their_name() {
        for (name, expected) in [
            (
                "core_overflow",
                "bitflag value types have no `core_overflow`; a set of flags \
                keeps only `core_bits`",
            ),
            (
                "core_ascii",
                "bitflag value types have no `core_ascii`; a set of flags \
                keeps only `core_bits`",
            ),
            ("sum_ops", "sum_ops requires a float type"),
        ] {
            let input = format!("integral = [overlay = {name}]");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), expected, "{input}");
            assert_eq!(
                error.span().start().column,
                input.find(name).unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn value_type_of_the_whole_type_never_takes_enum_storage() {
        let input =
            "without = konst, repr = u8, integral = [overlay = enum_storage]";
        let source = "enum Perm { Read = 1, Write = 2 }";
        let error = expansion_error(input, source);

        assert_eq!(
            error.to_string(),
            "enum storage needs a domain with one hull at every pointer width",
        );
    }

    #[test]
    fn root_constness_reaches_the_nested_validation() {
        for (it, expected) in [
            ("", true),
            ("overlay = konst", true),
            ("without = konst", false),
        ] {
            let this = syn::parse_str::<Cfg>(it);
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
            without = [trait_seal],
            integral = [without = konst]
        ";

        let error = syn::parse_str::<Cfg>(it).unwrap_err();

        assert_eq!(error.to_string(), "unknown part");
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
    fn overlay_and_without_reject_an_unknown_name() {
        for key in [
            "overlay",
            "without",
        ] {
            let it = format!("{key} = [display_names]");
            let this = syn::parse_str::<Cfg>(&it);
            assert!(this.is_err(), "{it}");
        }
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

    #[cfg(all(test, not(feature = "nightly")))]
    mod nightly_off {
        use super::*;

        #[test]
        fn friends_and_operators_are_not_const() {
            let it = "overlay = konst";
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
            let it = "overlay = konst";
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
    fn nested_integral_rejects_the_error_msg() {
        let it = "integral = [error_msg = \"access\"]";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`error_msg` belongs on the bitflag root, not in integral = [..]",
            "{it}",
        );
    }

    #[test]
    fn root_rejects_a_quote_in_the_message() {
        let it = r#"error_msg = "the user's access is wrong""#;
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");
        assert_eq!(
            this.unwrap_err().to_string(),
            "failure messages never contain a quote or a backtick; remove '\\''",
        );
    }
}
