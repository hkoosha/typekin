#[cfg(test)]
mod tests {
    use proc_macro2::{
        Delimiter,
        TokenTree,
    };
    use quote::format_ident;
    use syn::parse::Parser as _;

    use crate::machinery::lib::{
        Konst,
        Konsts,
        Named as _,
    };
    use crate::machinery::values::{
        Int,
        N,
        Width,
    };
    use crate::typ::numeric::cfg::Cfg;
    use crate::typ::numeric::maker::{
        ekran,
        ekran_with,
    };
    use crate::typ::numeric::overlay::{
        OverlayKind,
        overlay_kind,
    };
    use crate::typ::numeric::storage::StoragePlan;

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
        let mut config = config.unwrap();
        let expansion = config
            .resolve_domain(N::U032.into())
            .and_then(|()| {
                return ekran_with(
                    format_ident!("Point"),
                    Box::new(config),
                    StoragePlan::primitive(N::U032),
                );
            })
            .and_then(|it| it.ekran(&syn::Visibility::Inherited));
        assert!(expansion.is_ok(), "{input}");
        return expansion.unwrap().to_string();
    }

    fn overlay_config(
        overlay: OverlayKind,
        input: &str,
    ) -> syn::Result<Cfg> {
        let parser = |input: syn::parse::ParseStream| {
            return Cfg::parse_with_overlay(input, overlay);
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
    fn fixed_overlay_macro_rejects_another_overlay() {
        let input = "without = konst, overlay = [delta, unsafe, wrapping]";
        let this = overlay_config(OverlayKind::Delta, input);
        let error = this.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`delta` takes only the overlays `delta`, `unsafe`, and features"
        );
        assert_eq!(error.span().start().line, 1, "{input}");
        assert_eq!(
            error.span().start().column,
            input.find("wrapping").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn circular_overlay_parser_treats_precedes_as_unknown() {
        let input = "precedes = true";
        let this = overlay_config(OverlayKind::Circular, input);
        let error = this.unwrap_err();

        assert_eq!(error.to_string(), "unknown attribute");
    }

    #[test]
    fn integer_overlays_reject_a_float_field() {
        let source = "struct Ratio(f64);";
        for overlay in [
            OverlayKind::Circular,
            OverlayKind::Counter,
            OverlayKind::Limit,
            OverlayKind::Nominal,
            OverlayKind::Saturating,
        ] {
            let name = overlay.name();
            let tokens = source.parse::<proc_macro2::TokenStream>();
            assert!(tokens.is_ok(), "{source}");
            let this = overlay_kind(overlay, &tokens.unwrap());
            assert!(this.is_err(), "{name}");

            assert_eq!(
                this.unwrap_err().to_string(),
                format!("the {name} overlay requires an integer value field"),
            );
        }
    }

    #[test]
    fn counter_rejects_a_callback_at_the_callback() {
        let input = "overlay = counter, domain = self::is_odd(_)";
        let config = parse_test_config(input);
        let item = syn::parse_str::<syn::ItemStruct>("struct Odd(u8);");
        assert!(item.is_ok(), "{input}");
        let expansion = ekran(Box::new(config), item.unwrap());
        let error = expansion.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`counter` needs the lowest valid value (`FIRST`) at expansion \
            time, but the domain calls `self::is_odd`",
        );
        assert_eq!(
            error.span().start().column,
            input.find("self").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn counter_rejects_an_opaque_domain_at_the_domain() {
        let input = "overlay = counter, domain = count_ones in {3}";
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
    fn unknown_names_are_rejected_at_the_name() {
        for name in [
            "clone",
            "copy",
            "domain_consts",
            "fmt_binary",
            "math_add",
            "range",
        ] {
            for (key, expected) in [
                ("overlay", "unknown overlay"),
                ("without", "unknown part"),
            ] {
                let input = format!("{key} = {name}");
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
    }

    #[test]
    fn overlay_takes_no_part_that_only_without_knows() {
        for name in [
            "hash",
            "binary",
            "serialize",
            "add",
            "math_ops",
            "assign_ops",
            "proven",
            "non_zero",
            "map",
        ] {
            let input = format!("overlay = {name}");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");

            assert_eq!(this.unwrap_err().to_string(), "unknown overlay");
            let input = format!("without = {name}");
            assert!(syn::parse_str::<Cfg>(&input).is_ok(), "{input}");
        }
    }

    #[test]
    fn without_takes_no_overlay_that_is_no_feature() {
        for name in [
            "sequential",
            "nominal",
            "plain_storage",
            "checked",
            "step",
            "unsafe",
        ] {
            let input = format!("overlay = display, without = {name}");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), "unknown part", "{input}");
            assert_eq!(
                error.span().start().column,
                input.find(name).unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn an_overlay_takes_no_body() {
        for input in [
            "overlay = sequential {}",
            "overlay = [sequential { without = ord }]",
            "overlay = [display {}]",
        ] {
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");

            assert_eq!(
                this.unwrap_err().span().start().column,
                input.find('{').unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn core_ascii_rejects_a_type_other_than_u8() {
        let input = "without = konst, overlay = core_ascii";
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
    fn storage_that_changes_the_primitive_drops_as_ref() {
        for (storage, lends) in [
            ("enum_storage", false),
            ("narrow_storage", false),
            ("niche_storage", false),
            ("plain_storage", true),
        ] {
            let input =
                format!("domain = ..=100, overlay = [conversions, {storage}]");
            let source = "struct Percent(u32);";
            let expansion = item_expansion(&input, source).to_string();

            assert_eq!(
                expansion.contains(":: convert :: AsRef <"),
                lends,
                "{input}"
            );
            assert!(expansion.contains(":: convert :: From <"), "{input}");
        }
    }

    #[test]
    fn storage_of_a_hull_needs_a_domain() {
        for storage in [
            "enum",
            "narrow",
        ] {
            let input = format!("overlay = {storage}_storage");
            let error = item_error(&input, "struct Percent(u32);");

            assert_eq!(
                error,
                format!(
                    "{storage} storage needs a domain with one hull at every \
                    pointer width"
                ),
                "{input}",
            );
        }
    }

    #[test]
    fn storage_that_changes_the_primitive_needs_a_private_field() {
        for storage in [
            "enum",
            "narrow",
            "niche",
        ] {
            let input = format!("domain = ..=100, overlay = {storage}_storage");
            let error = item_error(&input, "struct Percent(pub u32);");

            assert_eq!(
                error,
                format!("{storage} storage needs a private value field"),
                "{input}",
            );
        }
    }

    #[test]
    fn requested_enum_storage_needs_a_small_hull() {
        let input = "domain = ..=256, overlay = enum_storage";
        let source = "struct Large(u16);";
        let error = item_error(input, source);

        assert_eq!(error, "enum storage needs a hull of at most 256 values");
    }

    #[test]
    fn narrow_storage_needs_a_narrower_primitive() {
        let input = "domain = ..=60_000, overlay = narrow_storage";
        let source = "struct Meters(u16);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "narrow storage needs a hull that fits a narrower primitive",
        );
    }

    #[test]
    fn niche_storage_rejects_a_domain_without_zero() {
        let input = "domain = 1..=100, overlay = niche_storage";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "niche storage needs a domain that admits 0; this one excludes \
            0, so `NonZero` storage already gives `Option` its niche; remove \
            `niche_storage`",
        );
    }

    #[test]
    fn niche_storage_needs_a_domain() {
        let input = "overlay = niche_storage";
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
        let input =
            "domain = 1..=100, without = non_zero, overlay = niche_storage";
        let source = "struct Code(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "niche storage needs a domain that admits 0 at every pointer \
            width",
        );
    }

    #[test]
    fn niche_storage_encodes_per_pointer_width() {
        let input =
            "domain = !{65_535, 4_294_967_295}, overlay = niche_storage";
        let source = "struct Slot(usize);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "# [cfg (target_pointer_width = \"64\")] let coded = raw \
                . wrapping_sub (65535) ;"
            ),
            "{expansion}",
        );
        assert!(
            expansion.contains(
                "# [cfg (target_pointer_width = \"32\")] let coded = ! \
                raw ;"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn layout_doc_states_non_zero_storage() {
        let input = "domain = 1..=1023";
        let source = "struct Port(u16);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "\"\\n\\ndomain = `1..=1023`, storage = `NonZeroU16`\""
            ),
            "{input}",
        );
    }

    #[test]
    fn layout_doc_states_the_niche_encoding() {
        let input = "domain = ..=250, overlay = niche_storage";
        let source = "struct Code(u8);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains("storage = `NonZeroU8` (`!raw`)\""),
            "{input}",
        );
    }

    #[test]
    fn layout_doc_states_the_niche_encoding_per_pointer_width() {
        let input = "domain = !{65535}, overlay = niche_storage";
        let source = "struct Code(usize);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "storage = `NonZeroUsize` (`!raw` on 16-bit targets, \
                `raw.wrapping_sub(65535)` on 32-bit targets, \
                `raw.wrapping_sub(65535)` on 64-bit targets)"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn layout_doc_names_the_primitive_without_read_assumptions() {
        let input = "domain = ..=1000";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains("domain = `..=1000`, storage = `u32`\""),
            "{input}",
        );
    }

    #[test]
    fn layout_doc_names_the_narrow_primitive() {
        let input = "domain = ..=1000, overlay = narrow_storage";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains("storage = `u16`\""), "{input}");
    }

    #[test]
    fn domain_doc_merges_overlapping_intervals_only_in_the_docs() {
        let input = "domain = 1..=700 | 500..=1023";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains("domain = `1..=1023`,"), "{input}");
        assert!(expansion.contains("\"1..=700 | 500..=1023\""), "{input}");
    }

    #[test]
    fn domain_doc_preserves_holes_under_checked() {
        let input = "overlay = checked, domain = 1..=1000 & !{5}";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(
            expansion.contains(
                "domain = `1..=1000 & !{5}`, storage = `NonZeroU32`\""
            ),
            "{input}",
        );
    }

    #[test]
    fn domain_doc_never_generalizes_a_single_pointer_width() {
        let input = "domain = 1..=65535";
        let source = "struct Code(usize);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains("domain = `1..=65535`,"), "{input}");
    }

    #[test]
    fn domain_doc_names_the_callbacks() {
        let input = "domain = 1.. & self::is_even(_)";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(expansion.contains("domain = `1..` ∩ `is_even`,"), "{input}",);
    }

    #[test]
    fn domain_doc_is_absent_without_validation() {
        let input = "";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(!expansion.contains("domain = `"), "{input}");
    }

    #[test]
    fn plain_facet_type_needs_no_generated_prose() {
        let input = "";
        let source = "struct Code(u32);";
        let expansion = item_expansion(input, source).to_string();

        assert!(!expansion.contains("# [doc ="), "{expansion}");
    }

    #[test]
    fn type_docs_follow_the_items_own_documentation() {
        let input = "domain = 1..";
        let source = "/// Written by hand.\nstruct Code(u32);";
        let expansion = item_expansion(input, source).to_string();
        let own = expansion.find("Written by hand.");
        let generated = expansion.find("domain = `1..`");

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
            use #[typekin::normalized_float] for f32/f64",
        );
    }

    #[test]
    fn validating_helpers_are_not_const_without_konst() {
        let input = "without = konst, domain = 2..";
        let expansion = expansion_of(input);

        assert!(expansion.contains("fn or_panic"), "{input}: {expansion}");
        assert!(
            !expansion.contains("const fn or_panic"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn unvalidated_helpers_stay_const_without_konst() {
        let input = "without = konst";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("const fn or_panic"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn safe_friends_declare_no_unsafe_capability() {
        let input = "mapped = Make for source_bits(Source)";
        let expansion = expansion_of(input);

        assert!(!expansion.contains("unsafe trait"), "{input}: {expansion}");
    }

    #[test]
    fn rejects_missing_single_friend_before_validation() {
        let input = "
            without = konst,
            friend =,
            domain = self::is_valid(_)
        ";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
    }

    #[test]
    fn unknown_root_friend_capability_reports_its_span() {
        let input = "without = konst, mapped = Unknown for convert(Source)";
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
    fn konst_turns_constness_on_or_off() {
        for (input, konst) in [
            ("", Konst::default()),
            ("overlay = konst", Konst::default()),
            ("without = konst", Konst::None),
            ("overlay = konst, without = konst", Konst::None),
        ] {
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_ok(), "{input}");

            assert_eq!(this.unwrap().wide.konst, konst, "{input}");
        }
    }

    #[test]
    fn repeated_keys_are_rejected_at_the_second() {
        for setting in [
            "friend = u8",
            "without = konst",
            "error_msg = \"a\"",
            "overlay = int",
        ] {
            let input = format!("{setting}, {setting}");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), "duplicated arg", "{input}");
            assert_eq!(
                error.span().start().column,
                input.rfind(setting).unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn repeated_names_are_rejected_at_the_repetition() {
        for (input, repeated, expected) in [
            (
                "overlay = [display, serde, Display]",
                "Display",
                "duplicated overlay",
            ),
            (
                "without = [lower_hex, add, LowerHex]",
                "LowerHex",
                "duplicated part",
            ),
        ] {
            let parsed = syn::parse_str::<Cfg>(input);
            let error = parsed.unwrap_err();

            assert_eq!(error.to_string(), expected, "{input}");
            assert_eq!(
                error.span().start().column,
                input.find(repeated).unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn a_group_and_its_part_are_no_repetition() {
        let input = "without = [number_format, binary]";

        assert!(syn::parse_str::<Cfg>(input).is_ok(), "{input}");
    }

    #[test]
    fn stable_constness_covers_validation_but_no_traits() {
        let level = Konst::Stable;

        assert!(level.enables(&[Konsts::TryMake]));
        assert!(!level.enables(&[
            Konsts::Add,
            Konsts::Math
        ]));
        assert!(!level.enables(&[Konsts::Friendship]));
        assert!(!level.enables(&[Konsts::Facet]));
    }

    #[test]
    fn bare_overlays_require_separators() {
        let input = "overlay = [circular point]";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert_eq!(error.span().start().column, input.find("point").unwrap(),);
    }

    #[test]
    fn point_overlay_preserves_circular_ordering_restriction() {
        let input = "overlay = [circular, point, ordering]";
        let this = syn::parse_str::<Cfg>(input);
        let error = this.unwrap_err();

        assert!(error.to_string().contains("linear ordering"), "{input}");
    }

    #[test]
    fn wrapping_overlay_selects_wrapping_arithmetic_at_runtime() {
        let input = "without = konst, overlay = wrapping";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("type Arith = :: typekin :: facet :: Wrapping"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn wrapping_overlay_selects_const_wrapping_arithmetic() {
        let input = "overlay = wrapping";
        let expansion = expansion_of(input);

        assert!(
            expansion.contains("type Arith = :: typekin :: facet :: Wrapping"),
            "{input}: {expansion}"
        );
    }

    #[test]
    fn unknown_attributes_are_rejected_at_the_key() {
        for key in [
            "enforcement",
            "fn_of",
            "friends",
            "hide_in",
            "panic_at",
            "trait_seal",
            "with_impl_core_int",
        ] {
            let input = format!("without = konst, {key} = nothing");
            let this = syn::parse_str::<Cfg>(&input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), "unknown attribute", "{input}");
            assert_eq!(
                error.span().start().column,
                input.find(key).unwrap(),
                "{input}",
            );
        }
    }

    #[test]
    fn nested_integral_configuration_uses_overlay_parser() {
        struct Nested(Cfg);

        impl syn::parse::Parse for Nested {
            fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
                let mut it = Cfg::parse_with_konst_unresolved(input)?;
                it.resolve()?;
                return Ok(Self(it));
            }
        }

        let input = "overlay = [circular, core_methods]";
        let this = syn::parse_str::<Nested>(input);
        assert!(this.is_ok(), "{input}");
        let config = this.unwrap().0;

        assert!(config.overlay.is_circular());
        assert!(config.overlay.emits_precedes());
    }

    #[test]
    fn rejects_unknown_overlay() {
        let input = "overlay = affine";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("unknown overlays should be rejected");

        assert_eq!(error.to_string(), "unknown overlay");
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
            "produce takes `Self`, its primitive type, or \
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
            "produce = u16 names a primitive other than the type's u32; \
            use a callback `conversion(_) -> u16` to convert",
        );
        assert_eq!(
            error.span().start().column,
            input.find("u16").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_ordering_beside_circular_at_its_name() {
        let input = "overlay = [circular, ordering]";
        let error = syn::parse_str::<Cfg>(input)
            .expect_err("circular ordering must not be enabled");

        assert_eq!(
            error.to_string(),
            "circular overlays do not support linear ordering",
        );
        assert_eq!(
            error.span().start().column,
            input.find("ordering").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_counter_with_circular_arithmetic_at_the_later_overlay() {
        let input = "overlay = [counter, circular]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "the counter API steps through a linear order, which circular \
            overlays lack; remove `counter` or the circular overlay",
        );
        assert_eq!(
            error.span().start().column,
            input.find("circular").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_repeated_overlay() {
        let input = "overlay = [checked, sequential, checked]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(error.to_string(), "duplicated overlay");
        assert_eq!(
            error.span().start().column,
            input.rfind("checked").unwrap(),
            "{input}",
        );
    }

    #[test]
    fn rejects_a_repeated_friend() {
        let input = "friend = [Within for Source, Rescale for Source]";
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
    fn rejects_a_self_produce_of_another_type() {
        let input = "produce = Self(_) -> u8";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "`Self(_)` outputs the type, so its target is `Self`; name a \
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
        let input = "overlay = bit_access";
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
    fn error_rejects_a_type_that_rejects_nothing() {
        let input = "without = konst, overlay = error";
        let source = "struct Plain(u32);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`error` needs something to reject: a `domain` or the `checked` overlay",
        );
    }

    fn resolved_config(
        input: &str,
        subject: N,
    ) -> Cfg {
        let mut config = parse_test_config(input);
        let resolved = config
            .validation
            .resolve(subject.into(), crate::domain::float::MathProvider::None);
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

    #[test]
    fn pointer_domain_excludes_16_bit_minimum() {
        let input =
            "without = konst, domain = isize::MIN..-32_768 | -isize::MAX..";
        let config = resolved_config(input, N::ISIZ);
        let minimum = Int::Negative(32_768);

        assert!(!contains_at(&config, minimum, Width::W16), "{input}");
    }

    #[test]
    fn pointer_domain_excludes_32_bit_minimum() {
        let input = "without = konst, \
            domain = isize::MIN..-2_147_483_648 | -isize::MAX..";
        let config = resolved_config(input, N::ISIZ);
        let minimum = Int::Negative(2_147_483_648);

        assert!(!contains_at(&config, minimum, Width::W32), "{input}");
    }

    #[test]
    fn pointer_domain_includes_32_bit_minimum() {
        let input = "without = konst, \
            domain = -isize::MAX.. | -2_147_483_648..=-2_147_483_648";
        let config = resolved_config(input, N::ISIZ);
        let minimum = Int::Negative(2_147_483_648);

        assert!(contains_at(&config, minimum, Width::W32), "{input}");
    }

    #[test]
    fn rejects_bare_bound_constant() {
        let input = "without = konst, domain = MAX..4";
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "need a constant; write u32::MAX with the operand's type"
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
        let input = "without = konst, domain = 2..";
        let expansion = expansion_of(input);
        let forward = head_of(&expansion, "count_ones");
        let helper = head_of(&expansion, "or_panic");
        let result = head_of(&expansion, "try_make");

        assert!(forward.contains("# [must_use]"), "{input}: {forward}");
        assert!(helper.contains("# [must_use]"), "{input}: {helper}");
        assert!(!result.contains("# [must_use]"), "{input}: {result}");
    }

    #[test]
    fn track_caller_follows_what_a_body_can_do() {
        let input = "without = konst";
        let expansion = expansion_of(input);
        let overflowing = head_of(&expansion, "shl");
        let bitwise = head_of(&expansion, "not");
        let unvalidated = head_of(&expansion, "or_panic");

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
    fn track_caller_leaves_the_constructor_of_enum_storage() {
        let input = "without = konst, domain = 1..=10, overlay = enum_storage";
        let expansion = item_expansion(input, "struct Count(u32);").to_string();
        let try_make = head_of(&expansion, "try_make");

        assert!(
            !try_make.contains("# [track_caller]"),
            "{input}: {try_make}"
        );
    }

    #[test]
    fn primitive_left_rejects_a_primitive_without_rel_at_the_flag() {
        let input = "overlay = [sequential, primitive_left]";
        let error = item_failure(input, "struct Ticket(u16);");

        assert_eq!(
            error.to_string(),
            "primitive_left needs `u16` to compare with the type; declare \
            `friend = Rel for u16`",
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
        let input = "domain = self::is_small(_)";
        let source = "#[derive(Default)] struct Small(u8);";
        let error = item_failure(input, source);

        assert_eq!(
            error.to_string(),
            "`Default` cannot be derived with a function in the domain; use \
            `overlay = default_or_panic` for a `Default` that panics when \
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
    fn default_or_panic_rejects_a_derived_default_at_the_derive() {
        let input = "domain = self::is_small(_), overlay = default_or_panic";
        let source = "#[derive(Default)] struct Small(u8);";
        let error = item_failure(input, source);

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
    fn default_or_panic_rejects_a_type_without_callbacks() {
        let input = "domain = ..=9, overlay = default_or_panic";
        let source = "struct Digit(u8);";
        let error = item_failure(input, source);

        assert_eq!(
            error.to_string(),
            "`default_or_panic` is for functions in the domain; it admits \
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
        let input =
            "domain = 1.. & self::is_small(_), overlay = default_or_panic";
        let source = "struct Small(u8);";
        let error = item_error(input, source);

        assert_eq!(
            error,
            "`default_or_panic` would always panic: the domain does not \
            admit 0",
        );
    }

    #[test]
    fn default_or_panic_rejects_the_checked_overlay() {
        let input = "without = konst, domain = self::is_small(_), \
            overlay = [checked, default_or_panic]";
        let parsed = syn::parse_str::<Cfg>(input);
        let error = parsed.unwrap_err();

        assert_eq!(
            error.to_string(),
            "default_or_panic panics when validation rejects the default, \
            which the `checked` overlay rules out",
        );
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
    fn saturating_rejects_more_than_one_interval_at_the_domain() {
        for domain in [
            "1..=10 | 20..=30",
            "mul(5)",
        ] {
            let input = format!("overlay = saturating, domain = {domain}");
            let failure = item_failure(&input, "struct Level(u8);");

            assert_eq!(
                failure.to_string(),
                "`saturating` clamps into the domain, but the domain is not one \
                interval",
                "{input}",
            );
            assert_fails_at(&failure, &input, domain);
        }
    }

    #[test]
    fn saturating_rejects_a_lens_at_the_domain() {
        let input = "overlay = saturating, domain = count_ones in {3}";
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
        let input = "overlay = saturating, domain = 1..=100 & self::is_odd(_)";
        let failure = item_failure(input, "struct Level(u8);");

        assert_eq!(
            failure.to_string(),
            "`saturating` clamps into the domain, but the domain calls `self::is_odd`",
        );
        assert_fails_at(&failure, input, "self");
    }

    /// Without the overlay `unsafe`, no generated code uses it.
    #[cfg(test)]
    mod unsafe_off {
        use super::*;

        #[test]
        fn non_zero_storage_calls_no_unsafe_code() {
            let input = "domain = 1..";
            let source = "struct Code(u8);";
            let expansion = item_expansion(input, source);

            assert_eq!(unsafe_blocks(expansion), 0, "{input}");
        }

        #[test]
        fn track_caller_leaves_constructors_whose_storage_refuses_into_err() {
            let source = "struct Count(u32);";
            let input = "without = konst, domain = 1..";
            let expansion = item_expansion(input, source).to_string();
            let try_make = head_of(&expansion, "try_make");
            let or_panic = head_of(&expansion, "or_panic");

            assert!(
                !try_make.contains("# [track_caller]"),
                "{input}: {try_make}"
            );
            assert!(
                or_panic.contains("# [track_caller]"),
                "{input}: {or_panic}"
            );
        }

        #[test]
        fn track_caller_leaves_a_constructor_that_reports_an_error() {
            let input = "without = konst, domain = 1.., overlay = checked";
            let expansion =
                item_expansion(input, "struct Count(u32);").to_string();
            let or_err = head_of(&expansion, "or_err");

            assert!(!or_err.contains("# [track_caller]"), "{input}: {or_err}");
        }
    }

    /// What the overlay `unsafe` changes.
    #[cfg(test)]
    mod unsafe_on {
        use super::*;

        #[test]
        fn enum_storage_builds_by_transmute() {
            let input = "domain = ..=100, overlay = unsafe";
            let source = "struct Code(u8);";
            let expansion = item_expansion(input, source).to_string();

            assert!(expansion.contains(":: mem :: transmute"), "{expansion}");
        }

        #[test]
        fn reads_assume_the_hull() {
            let input = "domain = ..=1000, overlay = unsafe";
            let source = "struct Code(u32);";
            let expansion = item_expansion(input, source).to_string();

            assert!(expansion.contains("assert_unchecked"), "{expansion}");
        }

        #[test]
        fn automatic_enum_storage_drops_as_ref() {
            let input = "domain = ..=100, overlay = [unsafe, conversions]";
            let source = "struct Percent(u8);";
            let expansion = item_expansion(input, source).to_string();

            assert!(!expansion.contains(":: convert :: AsRef"), "{expansion}");
        }

        #[test]
        fn layout_doc_states_enum_storage() {
            let input = "domain = ..=100, overlay = unsafe";
            let source = "struct Code(u8);";
            let expansion = item_expansion(input, source).to_string();

            assert!(
                expansion.contains("storage = `#[repr(u8)]` enum\""),
                "{input}"
            );
        }

        #[test]
        fn layout_doc_states_narrow_enum_storage() {
            let input = "domain = ..=200, overlay = [narrow_storage, unsafe]";
            let source = "struct Code(u32);";
            let expansion = item_expansion(input, source).to_string();

            assert!(
                expansion.contains("storage = `#[repr(u8)]` enum\""),
                "{input}",
            );
        }

        #[test]
        fn non_zero_storage_calls_unsafe_code() {
            let input = "domain = 1..=1000, overlay = unsafe";
            let source = "struct Count(u32);";
            let expansion = item_expansion(input, source);

            assert_ne!(unsafe_blocks(expansion), 0, "{input}");
        }
    }

    /// What needs the feature `nightly`, without it.
    #[cfg(all(test, not(feature = "nightly")))]
    mod nightly_off {
        use super::*;

        #[test]
        fn step_overlay_needs_the_nightly_feature() {
            let input = "overlay = step";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                "the `step` overlay implements the nightly `Step`; enable \
                typekin's `nightly` feature",
            );
            assert_eq!(
                error.span().start().column,
                input.find("step").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn pattern_storage_needs_the_nightly_feature() {
            let input = "domain = ..=100, overlay = [pattern_storage, unsafe]";
            let error = item_failure(input, "struct Code(u32);");

            assert_eq!(
                error.to_string(),
                "pattern storage needs typekin's `nightly` feature",
            );
            assert_fails_at(&error, input, "pattern_storage");
        }

        #[test]
        fn derived_default_is_not_const() {
            let input = "";
            let source = "#[derive(Default)] struct Count(u8);";
            let expansion = item_expansion(input, source).to_string();
            let header = "impl :: core :: default :: Default for Count";

            assert!(expansion.contains(header), "{expansion}");
            assert!(
                !expansion.contains(&format!("const {header}")),
                "{expansion}"
            );
        }
    }

    /// What the feature `nightly` permits.
    #[cfg(all(test, feature = "nightly"))]
    mod nightly_on {
        use super::*;

        const CIRCULAR_STEP: &str = "the `step` overlay needs linear values; \
            circular overlays wrap around";

        #[test]
        fn step_after_a_circular_overlay_is_rejected() {
            let input = "overlay = [circular, step]";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), CIRCULAR_STEP, "{input}");
            assert_fails_at(&error, input, "step");
        }

        #[test]
        fn circular_overlay_after_step_is_rejected() {
            let input = "overlay = [step, delta, point]";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(error.to_string(), CIRCULAR_STEP, "{input}");
            assert_fails_at(&error, input, "delta");
        }

        #[test]
        fn step_overlay_rejects_a_callback_at_the_callback() {
            let input = "overlay = step, domain = self::is_even(_)";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                "the `step` overlay steps through the domain, which a function leaves unknown",
            );
            assert_eq!(
                error.span().start().column,
                input.find("self").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn step_overlay_rejects_a_domain_with_a_hole() {
            let input = "overlay = step, domain = ..10 | 20..";
            let source = "struct Code(u8);";
            let error = item_failure(input, source);

            assert_eq!(
                error.to_string(),
                "the `step` overlay steps through a domain that is one interval \
                at every pointer width, but the domain is not one interval",
            );
        }

        #[test]
        fn step_overlay_rejects_checked_overflow() {
            let input = "overlay = [step, checked]";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");
            let error = this.unwrap_err();

            assert_eq!(
                error.to_string(),
                "the `step` overlay cannot report failure; the `checked` overlay \
                reports a step past the domain or the type, which \
                `Step::forward` cannot return",
            );
            assert_eq!(
                error.span().start().column,
                input.find("checked").unwrap(),
                "{input}",
            );
        }

        #[test]
        fn step_overlay_rejects_a_checked_wrapping_domain() {
            let input = "overlay = [wrapping, step, checked], \
                domain = 1..=100";
            let this = syn::parse_str::<Cfg>(input);
            assert!(this.is_err(), "{input}");

            assert!(
                this.unwrap_err()
                    .to_string()
                    .starts_with("the `step` overlay cannot report failure"),
                "{input}",
            );
        }

        #[test]
        fn step_overlay_accepts_checked_wrapping_without_a_domain() {
            let input = "overlay = [wrapping, step, checked]";
            let this = syn::parse_str::<Cfg>(input);

            assert!(this.is_ok(), "{input}");
        }

        #[test]
        fn derived_default_is_const() {
            let input = "";
            let source = "#[derive(Default)] struct Count(u8);";
            let expansion = item_expansion(input, source).to_string();
            let header = "impl :: core :: default :: Default for Count";

            assert!(expansion.contains(header), "{expansion}");
            assert!(
                expansion.contains(&format!("const {header}")),
                "{expansion}"
            );
        }

        #[test]
        fn validating_helpers_are_const_by_default() {
            let input = "domain = 2..";
            let expansion = expansion_of(input);

            assert!(
                expansion.contains("const fn or_panic"),
                "{input}: {expansion}"
            );
        }
    }

    /// Pattern storage also needs the overlay `unsafe`.
    #[cfg(all(test, feature = "nightly"))]
    mod pattern_storage {
        use super::*;

        #[test]
        fn needs_a_domain() {
            let input = "
                overlay = [pattern_storage, unsafe],
            ";
            let source = "struct Code(u32);";
            let error = item_error(input, source);

            assert_eq!(
                error,
                "pattern storage needs a domain with one hull at every pointer \
                width",
            );
        }

        #[test]
        fn needs_a_private_field() {
            let input = "
                domain = ..=100,
                overlay = [pattern_storage, unsafe],
            ";
            let source = "struct Code(pub u32);";
            let error = item_error(input, source);

            assert_eq!(error, "pattern storage needs a private value field");
        }

        #[test]
        fn needs_a_domain_narrower_than_the_raw_type() {
            let input = "
                domain = !{5},
                overlay = [pattern_storage, unsafe],
            ";
            let source = "struct Code(u32);";
            let error = item_error(input, source);

            assert_eq!(
                error,
                "pattern storage needs a domain narrower than the raw type",
            );
        }

        #[test]
        fn drops_as_ref() {
            let input = "
                domain = ..=100,
                overlay = [pattern_storage, unsafe, conversions],
            ";
            let source = "struct Code(u32);";
            let expansion = item_expansion(input, source).to_string();

            assert!(!expansion.contains(":: convert :: AsRef"), "{expansion}");
        }

        #[test]
        fn writes_clone_and_comparisons_by_hand() {
            let input = "
                domain = ..=100,
                overlay = [pattern_storage, unsafe],
            ";
            let source = "struct Code(u32);";
            let expansion = item_expansion(input, source).to_string();

            assert!(!expansion.contains(":: derive ("), "{expansion}");
            assert!(!expansion.contains(":: derive_const ("), "{expansion}");
            assert!(
                expansion.contains("impl :: core :: clone :: Clone for Code"),
                "{expansion}",
            );
        }

        #[cfg(test)]
        mod unsafe_off {
            use super::*;

            #[test]
            fn needs_the_unsafe_overlay() {
                let input = "domain = ..=100, overlay = pattern_storage";
                let error = item_failure(input, "struct Code(u32);");

                assert_eq!(
                    error.to_string(),
                    "pattern storage needs the `unsafe` overlay: `overlay = \
                    [pattern_storage, unsafe]`",
                );
                assert_fails_at(&error, input, "pattern_storage");
            }
        }
    }

    /// `step` beside the overlay `unsafe`.
    #[cfg(all(test, feature = "nightly"))]
    mod step_with_unsafe {
        use super::*;

        #[test]
        fn wrapping_step_calls_no_unsafe_code_beside_vouching() {
            let input = "overlay = [wrapping, step, unsafe]";
            let source = "struct Code(u8);";
            let expansion = item_expansion(input, source);

            // Only vouching for the published domain (U8) needs a block.
            assert_eq!(unsafe_blocks(expansion), 1, "{input}");
        }
    }
}

/// The storage an overlay selects: the value field's type, which a consumer
/// cannot name, read from the expansion.
#[cfg(test)]
mod storage_type {
    use quote::ToTokens as _;
    use syn::{
        Fields,
        Ident,
        Item,
        ItemStruct,
    };

    use crate::typ::numeric::cfg::Cfg;
    use crate::typ::numeric::maker::ekran;

    /// The struct `name`, also inside of the private module.
    fn find<'a>(
        items: &'a [Item],
        name: &Ident,
    ) -> Option<&'a ItemStruct> {
        return items.iter().find_map(|item| match item {
            Item::Struct(item) if item.ident == *name => Some(item),
            Item::Mod(module) => find(&module.content.as_ref()?.1, name),
            _ => None,
        });
    }

    fn storage_of(
        config: &str,
        source: &str,
    ) -> String {
        let cfg = syn::parse_str::<Cfg>(config);
        assert!(cfg.is_ok(), "{config}");
        let item = syn::parse_str::<ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let item = item.unwrap();
        let name = item.ident.clone();
        let expansion = ekran(Box::new(cfg.unwrap()), item);
        assert!(expansion.is_ok(), "{config}: {:?}", expansion.err());
        let file = syn::parse2::<syn::File>(expansion.unwrap());
        assert!(file.is_ok(), "{config}: {source}");
        let file = file.unwrap();
        let target = find(&file.items, &name);
        assert!(target.is_some(), "{config}: {source}");
        let Fields::Unnamed(fields) = &target.unwrap().fields
        else {
            panic!("{config}: {source}: the value field is not a tuple field");
        };
        return fields.unnamed[0].ty.to_token_stream().to_string();
    }

    #[test]
    fn wrapping_overlay_keeps_the_primitive() {
        let config = "without = konst, overlay = wrapping";
        let storage = storage_of(config, "struct Sequence(u8);");

        assert_eq!(storage, "u8", "{config}");
    }

    #[test]
    fn wrapping_overlay_takes_non_zero_storage() {
        let config = "without = konst, overlay = wrapping, domain = 1..";
        let storage = storage_of(config, "struct Sequence(u16);");

        assert_eq!(storage, ":: core :: num :: NonZeroU16", "{config}");
    }

    /// The domain is too large for an enum, which narrow storage would use with
    /// `unsafe`.
    #[test]
    fn storage_overlay_chooses_the_storage() {
        for (overlay, expected) in [
            ("narrow_storage", ":: core :: primitive :: u16"),
            ("niche_storage", ":: core :: num :: NonZeroU32"),
            ("plain_storage", "u32"),
        ] {
            let config = format!("domain = ..=1000, overlay = {overlay}");
            let storage = storage_of(&config, "struct Code(u32);");

            assert_eq!(storage, expected, "{config}");
        }
    }

    #[test]
    fn enum_storage_overlay_chooses_an_enum() {
        let config = "domain = ..=100, overlay = enum_storage";
        let storage = storage_of(config, "struct Code(u32);");

        assert_eq!(storage, "CodeStorage", "{config}");
    }

    #[test]
    fn plain_storage_overlay_keeps_the_primitive_of_a_small_domain() {
        let config = "domain = ..=100, overlay = plain_storage";
        let storage = storage_of(config, "struct Code(u32);");

        assert_eq!(storage, "u32", "{config}");
    }

    #[test]
    fn later_storage_overlay_wins() {
        for (overlays, expected) in [
            (
                "narrow_storage, niche_storage",
                ":: core :: num :: NonZeroU32",
            ),
            (
                "niche_storage, narrow_storage",
                ":: core :: primitive :: u16",
            ),
            ("niche_storage, plain_storage", "u32"),
        ] {
            let config = format!("domain = ..=1000, overlay = [{overlays}]");
            let storage = storage_of(&config, "struct Code(u32);");

            assert_eq!(storage, expected, "{config}");
        }
    }

    #[test]
    fn later_overlay_without_a_storage_keeps_the_chosen_one() {
        let config = "domain = ..=1000, overlay = [niche_storage, sequential]";
        let storage = storage_of(config, "struct Code(u32);");

        assert_eq!(storage, ":: core :: num :: NonZeroU32", "{config}");
    }

    /// Without the overlay `unsafe`, only a storage overlay changes the storage.
    #[cfg(test)]
    mod unsafe_off {
        use super::*;

        #[test]
        fn small_domain_keeps_the_primitive() {
            let config = "domain = ..=100";
            let storage = storage_of(config, "struct Code(u32);");

            assert_eq!(storage, "u32", "{config}");
        }
    }

    /// What the overlay `unsafe` stores differently.
    #[cfg(test)]
    mod unsafe_on {
        use super::*;

        #[test]
        fn small_domain_takes_an_enum() {
            let config = "domain = ..=100, overlay = unsafe";
            let storage = storage_of(config, "struct Code(u32);");

            assert_eq!(storage, "CodeStorage", "{config}");
        }

        #[test]
        fn the_overlay_is_also_spelled_with_a_capital() {
            let config = "domain = ..=100, overlay = Unsafe";
            let storage = storage_of(config, "struct Code(u32);");

            assert_eq!(storage, "CodeStorage", "{config}");
        }
    }

    #[cfg(all(test, feature = "nightly"))]
    mod pattern {
        use super::*;

        #[test]
        fn pattern_storage_overlay_chooses_a_pattern_type() {
            let config =
                "domain = ..=1000, overlay = [pattern_storage, unsafe]";
            let storage = storage_of(config, "struct Code(u32);");

            assert!(storage.contains("pattern_type !"), "{config}: {storage}");
        }
    }
}

#[cfg(test)]
mod wording {
    use crate::typ::numeric::cfg::Cfg;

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
    fn message_rejects_quotes_at_the_value() {
        for quote in [
            '"',
            '\'',
            '`',
        ] {
            let message = format!("{:?}", format!("retry {quote}limit{quote}"));
            let input = format!("domain = 1..=10, error_msg = {message}");
            let error = error_at(&input, &message);

            assert_eq!(
                error,
                format!(
                    "failure messages never contain a quote or a backtick; \
                    remove {quote:?}"
                ),
                "{input}",
            );
        }
    }

    #[test]
    fn message_rejects_an_empty_string() {
        let input = r#"domain = 1..=10, error_msg = """#;
        let error = error_at(input, r#""""#);
        assert_eq!(error, "failure message words cannot be empty");
    }

    #[test]
    fn message_rejects_a_blank_string() {
        let input = r#"domain = 1..=10, error_msg = "  ""#;
        let error = error_at(input, r#""  ""#);
        assert_eq!(error, "failure message words cannot be empty");
    }

    #[test]
    fn message_takes_a_string_literal() {
        let input = "domain = 1..=10, error_msg = retry_limit";
        let parsed = syn::parse_str::<Cfg>(input);
        assert!(parsed.is_err(), "{input}");
    }
}

#[cfg(test)]
mod item_attributes {
    use crate::typ::numeric::cfg::Cfg;
    use crate::typ::numeric::maker::ekran;

    /// The error of expanding `source`, which must fail at `at`.
    fn error_at(
        source: &str,
        at: &str,
    ) -> String {
        let config = syn::parse_str::<Cfg>("without = konst");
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
    fn rejects_copy_and_clone_derives() {
        for name in [
            "Clone",
            "Copy",
        ] {
            let source = format!("#[derive({name})] struct Port(u16);");
            let error = error_at(&source, name);
            assert_eq!(
                error,
                format!("typekin types do not support `#[derive({name})]`"),
                "{source}",
            );
        }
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

/// Primitive friends cast with `as`: only `Make` may narrow, because only it
/// can report the values that do not fit.
#[cfg(test)]
mod primitive_friends {
    use crate::typ::numeric::cfg::Cfg;
    use crate::typ::numeric::maker::ekran;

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
        let config = "domain = ..=10, friend = Rel + Math for u16";
        let error = error(config, "struct A(u8);");

        assert_eq!(
            error,
            "u16 -> u8 is lossy; primitive `Rel` friends must convert exactly",
            "{config}",
        );
    }

    #[test]
    fn rejects_a_friend_lossy_at_one_pointer_width() {
        let config = "friend = Math for u64";
        let error = error(config, "struct A(usize);");

        assert_eq!(
            error,
            "u64 -> usize is lossy at 16-bit pointer width; primitive `Math` \
            friends must convert exactly",
            "{config}",
        );
    }

    #[test]
    fn rejects_a_mapped_return_that_may_not_fit_an_operator() {
        let config = "domain = ..=10, mapped = Math for minutes(Span) -> u64";
        let error = error(config, "struct A(u16);");

        assert_eq!(
            error,
            "u64 -> u16 is lossy; `Math` cannot reject a value, so the \
            function must return an integer that always fits; only `Make` \
            takes a wider one",
            "{config}",
        );
    }

    /// The type's own primitive is a `Rel` and `Math` friend by default, which
    /// the declared function would serve too.
    #[test]
    fn rejects_a_wider_mapped_return_of_the_own_primitive() {
        let config = "domain = ..=10, mapped = Make for widen(u16) -> u64";
        let error = error(config, "struct A(u16);");

        assert!(
            error.starts_with("u64 -> u16 is lossy; `Rel` cannot reject"),
            "{config}: {error}",
        );
    }
}

/// `[CAPABILITY + ... for] Type` under `friend`, with `function(Type)` in
/// place of the type under `mapped`.
#[cfg(test)]
mod friend_grammar {
    use crate::typ::numeric::cfg::Cfg;

    fn error(input: &str) -> syn::Error {
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_err(), "{input}");
        return this.unwrap_err();
    }

    fn assert_accepted(input: &str) {
        let this = syn::parse_str::<Cfg>(input);
        assert!(this.is_ok(), "{input}: {:?}", this.err());
    }

    #[test]
    fn friend_accepts_a_type_with_or_without_capabilities() {
        for entry in [
            "Make for Percent",
            "Within + Rescale for super::Tagged<D>",
            "u16",
        ] {
            assert_accepted(&format!("friend = {entry}"));
        }
    }

    #[test]
    fn friend_accepts_a_list() {
        for list in [
            "[Make for Percent, u16, Rel + Make for u8,]",
            "[]",
        ] {
            assert_accepted(&format!("friend = {list}"));
        }
    }

    #[test]
    fn mapped_accepts_a_conversion_with_or_without_capabilities() {
        for entry in [
            "Make for Self::minutes(::core::time::Duration)",
            "minutes(Duration)",
            "Make for minutes(Duration) -> u64",
            "[Make for minutes(Duration) -> u64, Make for hours(Hours)]",
        ] {
            assert_accepted(&format!("mapped = {entry}"));
        }
    }

    #[test]
    fn friend_and_mapped_stand_side_by_side() {
        assert_accepted(
            "friend = Make for u8, mapped = [Rel for minutes(Duration)]",
        );
    }

    #[test]
    fn mapped_returns_only_a_primitive_integer() {
        for returned in [
            "f64",
            "Percent",
            "Option<u64>",
        ] {
            let input = format!("mapped = Make for a(Source) -> {returned}");
            let error = error(&input);

            assert_eq!(
                error.to_string(),
                "the return type of a conversion must be a primitive integer, \
                such as `u64`",
                "{input}",
            );
        }
    }

    #[test]
    fn friend_rejects_a_malformed_entry() {
        for entry in [
            "",
            "Make + Make for u8",
            "Make + for u8",
            "Make for",
            "Make for 1",
            "Unknown for Source",
        ] {
            let _ = error(&format!("friend = {entry}"));
        }
    }

    #[test]
    fn friend_list_needs_brackets_and_commas() {
        for list in [
            "Make for u8, Make for u16",
            "[Make for u8 Make for u16]",
        ] {
            let _ = error(&format!("friend = {list}"));
        }
    }

    #[test]
    fn mapped_rejects_a_malformed_entry() {
        for entry in [
            "Make + 1 for minutes(Duration)",
            "Make for minutes(&Duration)",
            "Make for minutes((Duration))",
            "Make for minutes()",
            "Make for minutes(A), Make for minutes(B)",
            "Make for minutes(A, B)",
        ] {
            let _ = error(&format!("mapped = {entry}"));
        }
    }

    #[test]
    fn a_conversion_in_friend_points_to_mapped() {
        let input = "friend = Make + Rel for minutes(Duration)";
        let error = error(input);

        assert_eq!(
            error.to_string(),
            "`friend` takes a type, not a conversion; conversions are for \
            `mapped`: `mapped = Make + Rel for minutes(Duration)`",
        );
        assert_eq!(error.span().start().column, input.find("minutes").unwrap());
    }

    #[test]
    fn a_type_in_mapped_points_to_friend() {
        let error = error("mapped = Percent");

        assert_eq!(
            error.to_string(),
            "`mapped` needs a conversion: `mapped = function(Percent)`; a \
            type that publishes its own values is for `friend`: `friend = \
            Percent`",
        );
    }

    #[test]
    fn a_type_cannot_be_declared_under_both_keys() {
        let error = error("friend = u8, mapped = Make for double(u8)");

        assert_eq!(
            error.to_string(),
            "declared under both `friend` and `mapped`; keep one"
        );
    }
}

/// Which parts `overlay` and `without` turn on and off.
#[cfg(test)]
mod parts {
    use syn::parse::Parser as _;

    use crate::typ::numeric::cfg::{
        Cfg,
        Kind,
    };
    use crate::typ::numeric::flags::NumericFlag::{
        self,
        *,
    };

    /// Every feature with its parts, for integers.
    const INTEGER: [(&str, &[NumericFlag]); 18] = [
        ("debug", &[Debug]),
        (
            "equality",
            &[
                PartialEq,
                Eq,
                Hash,
            ],
        ),
        (
            "ordering",
            &[
                PartialOrd,
                Ord,
            ],
        ),
        (
            "number_format",
            &[
                FmtBinary,
                FmtOctal,
                FmtHexLower,
                FmtHexUpper,
                FmtExpLower,
                FmtExpUpper,
            ],
        ),
        ("from_str", &[FromStr]),
        (
            "conversions",
            &[
                Into,
                TryInto,
                AsRef,
            ],
        ),
        ("bit_access", &[BitAccess]),
        (
            "core_methods",
            &[
                CoreBits,
                CoreBytes,
                CoreMath,
            ],
        ),
        ("konst", &[Konst]),
        ("display", &[Display]),
        (
            "serde",
            &[
                Serialize,
                Deserialize,
            ],
        ),
        ("error", &[Error]),
        ("primitive_left", &[PrimitiveLeft]),
        (
            "core_overflow",
            &[
                CoreWrapping,
                CoreSaturating,
                CoreOverflowing,
                CoreStrict,
            ],
        ),
        ("core_ascii", &[CoreAscii]),
        ("checked_all", &[CheckedAll]),
        ("default_or_panic", &[DefaultOrPanic]),
        ("max_proof_budget", &[MaxProofBudget]),
    ];

    /// The features that are different for floats.
    const FLOAT: [(&str, &[NumericFlag]); 3] = [
        (
            "number_format",
            &[
                FmtExpLower,
                FmtExpUpper,
            ],
        ),
        (
            "core_methods",
            &[
                CoreFloat,
                FloatMath,
            ],
        ),
        (
            "sum_ops",
            &[
                Sum,
                Product,
            ],
        ),
    ];

    /// What only `without` takes.
    const ONLY_WITHOUT: [(&str, &[NumericFlag]); 10] = [
        (
            "math_ops",
            &[
                MathAdd,
                MathSub,
                MathMul,
                MathDiv,
                MathRem,
                MathNeg,
            ],
        ),
        (
            "bit_ops",
            &[
                MathAnd,
                MathOr,
                MathXor,
                MathNot,
                MathShl,
                MathShr,
            ],
        ),
        (
            "assign_ops",
            &[
                AddAssign,
                SubAssign,
                MulAssign,
                DivAssign,
                RemAssign,
                BitAndAssign,
                BitOrAssign,
                BitXorAssign,
                ShlAssign,
                ShrAssign,
            ],
        ),
        (
            "clamped",
            &[
                FnMakeClamped,
                FnFromF64Clamped,
            ],
        ),
        ("map", &[Map]),
        ("self_math", &[SelfMath]),
        ("self_bit", &[SelfBit]),
        ("proven", &[Proven]),
        ("non_zero", &[NonZero]),
        ("bit_xor", &[MathXor]),
    ];

    /// The parts of a type with these settings.
    fn parts_of(
        input: &str,
        kind: Kind,
    ) -> Vec<NumericFlag> {
        let parser = |it: syn::parse::ParseStream| Cfg::parse_root(it, kind);
        let config = parser.parse_str(input);
        assert!(config.is_ok(), "{input}");
        return config.unwrap().flags.iter().collect();
    }

    /// What is in `all` but not in `some`.
    fn missing(
        all: &[NumericFlag],
        some: &[NumericFlag],
    ) -> Vec<NumericFlag> {
        return all
            .iter()
            .copied()
            .filter(|it| !some.contains(it))
            .collect();
    }

    #[test]
    fn a_feature_turns_on_exactly_its_parts() {
        let before = parts_of("overlay = nominal", Kind::Int);
        for (name, parts) in INTEGER {
            let input = format!("overlay = [nominal, {name}]");
            let after = parts_of(&input, Kind::Int);

            assert_eq!(missing(&before, &after), [], "{input}");
            assert_eq!(
                missing(&after, &before),
                missing(parts, &before),
                "{input}"
            );
            assert_eq!(missing(parts, &after), [], "{input}");
        }
    }

    #[test]
    fn without_removes_exactly_the_parts_of_an_integer() {
        for (name, parts) in INTEGER {
            let with = format!("overlay = {name}");
            let input = format!("{with}, without = {name}");
            let (before, after) =
                (parts_of(&with, Kind::Int), parts_of(&input, Kind::Int));

            assert_eq!(missing(&before, &after), parts, "{input}");
        }
        let before = parts_of("", Kind::Int);
        for (name, parts) in ONLY_WITHOUT {
            let input = format!("without = {name}");
            let after = parts_of(&input, Kind::Int);

            assert_eq!(missing(&before, &after), parts, "{input}");
        }
    }

    #[test]
    fn without_removes_exactly_the_parts_of_a_float() {
        let before = parts_of("math = std", Kind::TotalFloat);
        for (name, parts) in FLOAT {
            let input = format!("math = std, without = {name}");
            let after = parts_of(&input, Kind::TotalFloat);

            assert_eq!(missing(&before, &after), parts, "{input}");
        }
    }

    #[test]
    fn point_gets_the_methods_of_a_float_back() {
        let input = "math = std, overlay = [point, core_methods, sum_ops]";
        let parts = parts_of(input, Kind::IeeeFloat);
        let expected = [
            CoreFloat,
            FloatMath,
            Sum,
            Product,
        ];

        assert_eq!(missing(&expected, &parts), [], "{input}");
    }

    #[test]
    fn without_wins_in_every_position() {
        for input in [
            "without = binary, overlay = [nominal, number_format]",
            "overlay = [nominal, number_format], without = binary",
            "overlay = [number_format, int], without = Binary",
            "overlay = [int, number_format], without = [binary, hash]",
        ] {
            let parts = parts_of(input, Kind::Int);

            assert!(!parts.contains(&FmtBinary), "{input}");
        }
        for input in [
            "overlay = int, without = [Add, LowerHex]",
            "without = [add, lower_hex], overlay = [nominal, wrapping]",
        ] {
            let parts = parts_of(input, Kind::Int);

            assert!(!parts.contains(&MathAdd), "{input}");
            assert!(!parts.contains(&FmtHexLower), "{input}");
            assert!(parts.contains(&MathSub), "{input}");
        }
    }

    #[test]
    fn the_last_overlay_that_names_a_part_wins() {
        for (input, expected) in [
            ("overlay = [nominal, number_format]", true),
            ("overlay = [number_format, nominal]", false),
        ] {
            let parts = parts_of(input, Kind::Int);

            assert_eq!(parts.contains(&FmtBinary), expected, "{input}");
            assert_eq!(parts.contains(&FmtExpLower), expected, "{input}");
        }
    }

    #[test]
    fn int_and_wrapping_have_no_say_on_core_overflow() {
        for role in [
            "int",
            "wrapping",
        ] {
            for (overlay, same_as) in [
                (format!("[{role}]"), ""),
                (
                    format!("[core_overflow, {role}]"),
                    "overlay = core_overflow",
                ),
                (
                    format!("[{role}, core_overflow]"),
                    "overlay = core_overflow",
                ),
            ] {
                let parts =
                    parts_of(&format!("overlay = {overlay}"), Kind::Int);

                assert_eq!(parts, parts_of(same_as, Kind::Int), "{overlay}");
            }
            for overlay in [
                format!("[nominal, {role}]"),
                format!("[core_overflow, nominal, {role}]"),
            ] {
                let parts =
                    parts_of(&format!("overlay = {overlay}"), Kind::Int);

                assert!(!parts.contains(&CoreWrapping), "{overlay}");
                assert!(parts.contains(&CoreBits), "{overlay}");
            }
        }
    }

    #[test]
    fn a_role_that_turns_a_feature_off_is_no_error() {
        let input = "overlay = [ordering, circular]";
        let parts = parts_of(input, Kind::Int);

        assert!(!parts.contains(&PartialOrd), "{input}");
    }

    #[test]
    fn a_default_that_the_type_cannot_have_is_left_out() {
        for input in [
            "overlay = circular",
            "overlay = checked",
            "overlay = delta, without = ordering",
        ] {
            assert!(syn::parse_str::<Cfg>(input).is_ok(), "{input}");
        }
    }

    #[test]
    fn removing_what_a_type_does_not_have_is_accepted() {
        for (input, kind) in [
            ("without = [binary, bit_ops, core_ascii]", Kind::IeeeFloat),
            ("without = [sum, float_math]", Kind::Int),
            ("overlay = nominal, without = [add, ordering]", Kind::Int),
        ] {
            parts_of(input, kind);
        }
    }

    #[test]
    fn checked_removes_every_assignment() {
        let parts = parts_of("overlay = [wrapping, checked]", Kind::Int);
        let (_, assignments) = ONLY_WITHOUT[2];

        assert_eq!(missing(assignments, &parts), assignments);
    }

    #[test]
    fn a_fixed_overlay_applies_where_you_write_it() {
        use crate::typ::numeric::overlay::OverlayKind;

        for (input, expected) in [
            ("overlay = ordering", true),
            ("overlay = [ordering, unsafe]", true),
            ("overlay = [nominal, ordering]", true),
            ("overlay = [ordering, nominal]", false),
        ] {
            let parser = |it: syn::parse::ParseStream| {
                return Cfg::parse_with_overlay(it, OverlayKind::Nominal);
            };
            let config = parser.parse_str(input);
            assert!(config.is_ok(), "{input}");

            assert_eq!(config.unwrap().flags.has(Ord), expected, "{input}");
        }
    }
}
