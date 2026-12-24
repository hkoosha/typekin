//! `Within` friends: typekin's own diagnostics, the expansion-time verdicts
//! on primitive sources, and token details a consumer cannot observe.

#[cfg(test)]
mod expand {
    use syn::ItemStruct;

    use crate::typ::integral::cfg::Cfg;
    use crate::typ::integral::maker::ekran;

    pub(crate) fn expansion(
        config: &str,
        source: &str,
    ) -> syn::Result<String> {
        let config = syn::parse_str::<Cfg>(config)?;
        let item = syn::parse_str::<ItemStruct>(source)?;
        return ekran(Box::new(config), item).map(|it| it.to_string());
    }

    pub(crate) fn expanded(
        config: &str,
        source: &str,
    ) -> String {
        let expansion = expansion(config, source);
        assert!(expansion.is_ok(), "{config}: {:?}", expansion.err());
        return expansion.unwrap();
    }

    pub(crate) fn error(
        config: &str,
        source: &str,
    ) -> String {
        let expansion = expansion(config, source);
        assert!(expansion.is_err(), "{config}: {source}");
        return expansion.unwrap_err().to_string();
    }

    /// The text from `start` up to the next `# [inline (always)]`.
    pub(crate) fn body_from<'a>(
        expansion: &'a str,
        start: &str,
    ) -> &'a str {
        let at = expansion
            .find(start)
            .unwrap_or_else(|| panic!("no {start}: {expansion}"));
        let rest = &expansion[at..];
        let end = rest[start.len()..]
            .find("# [inline (always)]")
            .map_or(rest.len(), |it| it + start.len());
        return &rest[..end];
    }
}

/// One test per `Within` diagnostic typekin reports during expansion.
#[cfg(test)]
mod diagnostics {
    use super::expand::error;

    #[test]
    fn explicit_conversion_is_rejected() {
        let config = "friend = percent(Percent) -> Within";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(
            error,
            "`Within` converts through the source's raw value; write \
            `_(Percent)`"
        );
    }

    #[test]
    fn self_friend_is_rejected() {
        let config = "friend = _(Self) -> Within";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(error, "a type is always within itself; remove this friend");
    }

    #[test]
    fn own_name_friend_is_rejected() {
        let config = "friend = _(Byte) -> Within";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(error, "a type is always within itself; remove this friend");
    }

    #[test]
    fn float_source_is_rejected() {
        let config = "friend = _(f32) -> Within";
        let error = error(config, "pub struct Byte(u64);");

        assert_eq!(error, "`Within` cannot convert a float to an integer");
    }

    #[test]
    fn bitflag_root_friend_is_rejected() {
        let config = "friend = _(u8) -> Within";
        let this = syn::parse_str::<crate::typ::bitflag::cfg::Cfg>(config);
        assert!(this.is_err(), "{config}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`Within` belongs in the nested `integral = [...]` friend list"
        );
    }

    #[test]
    fn text_friend_is_rejected() {
        let config = "friend = _(String) -> Within";
        let this = syn::parse_str::<crate::typ::text::cfg::Cfg>(config);
        assert!(this.is_err(), "{config}");

        assert_eq!(this.unwrap_err().to_string(), "unknown text capability");
    }
}

/// Primitive sources are decided during expansion, at every pointer width.
#[cfg(test)]
mod primitives {
    use super::expand::{
        error,
        expanded,
    };

    #[test]
    fn eight_bit_source_within_a_byte_is_proven() {
        let config = "domain = ..=255, friend = _(u8) -> Within";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            !expansion.contains("WITHIN_PROOF_"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn domain_refutes_a_wider_source() {
        let config = "domain = ..=255, friend = _(u16) -> Within";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(error, "u16 not within Byte: value not in ..=255: 256");
    }

    #[test]
    fn raw_range_refutes_a_wider_source() {
        let config = "friend = _(i16) -> Within";
        let error = error(config, "pub struct Small(i8);");

        assert_eq!(error, "i16 not within Small: value outside i8: -32768");
    }

    #[test]
    fn refutation_at_one_width_names_it() {
        let config = "friend = _(usize) -> Within";
        let error = error(config, "pub struct Small(u32);");

        assert_eq!(
            error,
            "usize not within Small: value outside u32: 4294967296 at 64-bit \
            pointer width"
        );
    }

    #[test]
    fn callback_target_cannot_prove_a_wide_source() {
        let config = "domain = self::is_even(_), friend = _(u16) -> Within";
        let error = error(config, "pub struct Even(u16);");

        assert_eq!(
            error,
            "cannot prove u16 within Even: the domain of Even calls self::is_even, opaque to subdomain proofs"
        );
    }

    #[test]
    fn callback_target_proves_an_eight_bit_source_from_its_table() {
        let config = "domain = self::is_odd(_), friend = _(u8) -> Within";
        let expansion = expanded(config, "pub struct Odd(u16);");

        assert!(
            expansion.contains("const WITHIN_PROOF_0 : () ="),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn non_const_callback_target_cannot_prove_an_eight_bit_source() {
        let config =
            "konst = none, domain = self::is_odd(_), friend = _(u8) -> Within";
        let error = error(config, "pub struct Odd(u16);");

        assert_eq!(
            error,
            "cannot prove u8 within Odd: the domain of Odd calls self::is_odd, opaque to subdomain proofs"
        );
    }

    #[test]
    fn walk_above_the_budget_cannot_prove() {
        let config =
            "domain = rem_euclid(1000) in ..200, friend = _(u16) -> Within";
        let error = error(config, "pub struct Low(u16);");

        assert_eq!(
            error,
            "cannot prove u16 within Low: steps above the subdomain proof \
            budget of 65536: 201000"
        );
    }
}

/// Generated tokens: the constructor `make` calls, the proof constants and
/// where they are forced, and the constants sources publish.
#[cfg(test)]
mod tokens {
    use super::expand::{
        body_from,
        expanded,
    };

    #[test]
    fn make_constructs_through_the_proven_constructor() {
        let config = "without = external, domain = ..=255, friend = _(Percent) -> Within";
        let expansion = expanded(config, "pub struct Byte(u16);");
        let start = expansion.find("impl Make for super :: Percent").unwrap();
        let rest = &expansion[start + 1..];
        let make = &rest[..rest.find(" impl ").unwrap_or(rest.len())];

        assert!(
            make.contains("return self :: ByteItems :: within (raw) ;"),
            "{make}"
        );
        assert!(!make.contains("or_panic"), "{make}");
    }

    #[test]
    fn typekin_source_calls_the_shared_domain_check() {
        let config = "domain = ..=255, friend = _(Percent) -> Within";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            expansion.contains("proof :: within :: int_from_int"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn refine_proof_needs_no_subset_check() {
        let config = "domain = ..=100, refine = ..=200 & self::odd(_)";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            expansion.contains("proof :: within :: fail_with_value"),
            "{config}: {expansion}"
        );
        assert!(
            !expansion.contains("proof :: within :: int_from_int"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn make_is_documented_as_proven() {
        let config = "domain = ..=255, friend = _(Percent) -> Within";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            expansion.contains(
                "\" Cannot fail validation: every value of the source lies in \
                the target's domain.\""
            ),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn proven_constructor_checks_in_debug_without_unsafe_when_denied() {
        let config = "domain = 1.., unsafe_code = deny, friend = _(Port) -> \
            Within";
        let expansion = expanded(config, "pub struct Positive(u16);");
        let body = body_from(
            &expansion,
            "fn within (raw : :: core :: primitive :: u16) -> Positive",
        );

        assert!(body.contains(":: core :: debug_assert !"), "{body}");
        assert!(body.contains("NonZeroU16 :: new (raw)"), "{body}");
        assert!(!body.contains("unsafe"), "{body}");
    }

    #[test]
    fn non_generic_target_forces_its_proof() {
        let config = "domain = ..=255, friend = _(Percent) -> Within";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            expansion.contains(
                "const _ : () = self :: ByteItems :: WITHIN_PROOF_0 ;"
            ),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn generic_target_forces_its_proof_in_the_conversion() {
        let config = "domain = ..=255, friend = _(Tagged<D>) -> Within";
        let expansion = expanded(config, "pub struct Byte<D>(u16);");

        assert!(
            expansion.contains(
                "let () = self :: ByteItems :: < D > :: WITHIN_PROOF_0 ;"
            ),
            "{config}: {expansion}"
        );
        assert!(
            !expansion.contains(":: WITHIN_PROOF_0 ; const"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn pointer_sized_source_publishes_a_form_per_width() {
        let config = "domain = ..=1_000 | 4_294_967_296..";
        let expansion = expanded(config, "pub struct Index(usize);");

        assert_eq!(
            expansion.matches("const DOMAIN :").count(),
            3,
            "{config}: {expansion}"
        );
    }
}

/// One test per `typekin` friend diagnostic.
#[cfg(test)]
mod typekin_diagnostics {
    use super::expand::{
        error,
        expansion,
    };

    const SOURCE: &str = "pub struct Byte(u16);";

    #[test]
    fn primitive_friend_is_rejected() {
        let config = "friend = typekin _(u8) -> Make";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a primitive friend's domain is its whole type; remove `typekin`"
        );
    }

    #[test]
    fn explicit_conversion_is_rejected() {
        let config = "friend = typekin small(Small) -> Make";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a `typekin` friend converts through the source's raw value; \
            write `_(Small)`"
        );
    }

    #[test]
    fn within_friend_is_rejected() {
        let config = "friend = typekin _(Small) -> Within";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`Within` already reads the friend's domain; remove `typekin`"
        );
    }

    #[test]
    fn friend_without_make_is_rejected() {
        let config = "friend = typekin _(Small) -> Rel";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`typekin` changes how `Make` constructs; give the friend \
            `Make`, `Math` or `Bit`"
        );
    }

    #[test]
    fn self_friend_is_rejected() {
        let config = "friend = typekin _(Self) -> Make";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a type always admits its own values; remove `typekin`"
        );
    }

    #[test]
    fn conversion_path_named_typekin_is_no_marker() {
        let config = "friend = typekin::small(Small) -> Make";
        let expansion = expansion(config, SOURCE);

        assert!(expansion.is_ok(), "{config}: {:?}", expansion.err());
    }
}

/// One test per `via` friend diagnostic, and the tokens a consumer cannot
/// observe.
#[cfg(test)]
mod via {
    use super::expand::{
        error,
        expanded,
    };

    const SOURCE: &str = "pub struct Byte(u16);";

    #[test]
    fn friend_without_within_is_rejected() {
        let config = "friend = _(Reading) via Percent -> Make";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`via` reads the domain of the type it names; give the friend \
            `Within` or `Rescale`, or mark it `typekin` with `Make`"
        );
    }

    #[test]
    fn friend_with_the_default_capability_is_rejected() {
        let config = "friend = _(Reading) via Percent";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`via` reads the domain of the type it names; give the friend \
            `Within` or `Rescale`, or mark it `typekin` with `Make`"
        );
    }

    #[test]
    fn explicit_conversion_is_rejected() {
        let config = "friend = reading(Reading) via Percent -> Within";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`via` names the conversion: the friend converts into `Percent` \
            with `Into`; write `_(Reading) via Percent`"
        );
    }

    #[test]
    fn primitive_friend_is_rejected() {
        let config = "friend = _(u8) via Percent -> Within";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a primitive friend has a domain of its own; remove `via`"
        );
    }

    #[test]
    fn friend_converting_into_itself_is_rejected() {
        let config = "friend = _(Percent) via Percent -> Within";
        let error = error(config, SOURCE);

        assert_eq!(error, "the friend converts into itself; remove `via`");
    }

    #[test]
    fn self_via_type_is_rejected() {
        let config = "friend = _(Reading) via Self -> Within";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a type is always within itself; `via` must name another type"
        );
    }

    #[test]
    fn own_name_via_type_is_rejected() {
        let config = "friend = _(Reading) via Byte -> Within";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a type is always within itself; `via` must name another type"
        );
    }

    #[test]
    fn float_via_type_is_rejected() {
        let config = "friend = _(Reading) via f32 -> Within";
        let error = error(config, SOURCE);

        assert_eq!(error, "`Within` cannot convert a float to an integer");
    }

    #[test]
    fn primitive_via_type_outside_the_domain_is_refuted() {
        let config = "domain = ..=100, friend = _(Reading) via u8 -> Within";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "Reading via u8 not within Byte: value not in ..=100: 101"
        );
    }

    #[test]
    fn typekin_primitive_via_type_is_rejected() {
        let config = "friend = typekin _(Reading) via u8 -> Make";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a primitive friend's domain is its whole type; remove `typekin`"
        );
    }

    #[test]
    fn typekin_self_via_type_is_rejected() {
        let config = "friend = typekin _(Reading) via Self -> Make";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "a type always admits its own values; `via` must name another \
            type"
        );
    }

    #[test]
    fn typekin_within_friend_is_rejected() {
        let config = "friend = typekin _(Reading) via Percent -> Within";
        let error = error(config, SOURCE);

        assert_eq!(
            error,
            "`Within` already reads the friend's domain; remove `typekin`"
        );
    }

    #[test]
    fn missing_via_type_is_rejected() {
        let config = "friend = _(Reading) via -> Within";
        let error = error(config, SOURCE);

        assert_eq!(error, "expected identifier");
    }

    #[test]
    fn make_constructs_through_the_proven_constructor() {
        let config = "without = external, domain = ..=255, \
            friend = _(Reading) via Percent -> Within";
        let expansion = expanded(config, SOURCE);
        let start = expansion.find("impl Make for super :: Reading").unwrap();
        let rest = &expansion[start + 1..];
        let make = &rest[..rest.find(" impl ").unwrap_or(rest.len())];

        assert!(
            make.contains("return self :: ByteItems :: within (raw) ;"),
            "{make}"
        );
        assert!(!make.contains("or_panic"), "{make}");
    }

    #[test]
    fn conversion_goes_through_the_via_type() {
        let config =
            "domain = ..=255, friend = _(Reading) via Percent -> Within";
        let expansion = expanded(config, SOURCE);

        assert!(
            expansion.contains(
                "< super :: Percent > :: raw (< Self as :: core :: \
                convert :: Into < super :: Percent >> :: into (self)) as :: \
                core :: primitive :: u16"
            ),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn make_is_documented_as_proven_through_the_via_type() {
        let config =
            "domain = ..=255, friend = _(Reading) via Percent -> Within";
        let expansion = expanded(config, SOURCE);

        assert!(
            expansion.contains(
                "\" Cannot fail validation: the source converts into \
                `Percent`, and every value of it lies in the target's domain.\""
            ),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn primitive_via_type_is_proven_at_expansion() {
        let config = "domain = ..=255, friend = _(Level) via u8 -> Within";
        let expansion = expanded(config, SOURCE);

        assert!(
            !expansion.contains("WITHIN_PROOF_"),
            "{config}: {expansion}"
        );
    }
}
