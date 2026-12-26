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
        let config = "mapped = Within for percent(Percent)";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(
            error,
            "`Within` needs a proof, and a conversion has none; write \
            `friend = Within for Type`, or `Make` here"
        );
    }

    #[test]
    fn self_friend_is_rejected() {
        let config = "friend = Within for Self";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(error, "a type is always within itself; remove this friend");
    }

    #[test]
    fn own_name_friend_is_rejected() {
        let config = "friend = Within for Byte";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(error, "a type is always within itself; remove this friend");
    }

    #[test]
    fn float_source_is_rejected() {
        let config = "friend = Within for f32";
        let error = error(config, "pub struct Byte(u64);");

        assert_eq!(error, "`Within` cannot convert a float to an integer");
    }

    #[test]
    fn bitflag_root_friend_is_rejected() {
        let config = "friend = Within for u8";
        let this = syn::parse_str::<crate::typ::bitflag::cfg::Cfg>(config);
        assert!(this.is_err(), "{config}");

        assert_eq!(
            this.unwrap_err().to_string(),
            "`Within` belongs in the nested `integral = [...]` friend list"
        );
    }

    #[test]
    fn text_friend_is_rejected() {
        let config = "friend = Within for String";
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
        let config = "domain = ..=255, friend = Within for u8";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            !expansion.contains("WITHIN_PROOF_"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn domain_refutes_a_wider_source() {
        let config = "domain = ..=255, friend = Within for u16";
        let error = error(config, "pub struct Byte(u16);");

        assert_eq!(error, "u16 not within Byte: value not in ..=255: 256");
    }

    #[test]
    fn raw_range_refutes_a_wider_source() {
        let config = "friend = Within for i16";
        let error = error(config, "pub struct Small(i8);");

        assert_eq!(error, "i16 not within Small: value outside i8: -32768");
    }

    #[test]
    fn refutation_at_one_width_names_it() {
        let config = "friend = Within for usize";
        let error = error(config, "pub struct Small(u32);");

        assert_eq!(
            error,
            "usize not within Small: value outside u32: 4294967296 at 64-bit \
            pointer width"
        );
    }

    #[test]
    fn callback_target_cannot_prove_a_wide_source() {
        let config = "domain = self::is_even(_), friend = Within for u16";
        let error = error(config, "pub struct Even(u16);");

        assert_eq!(
            error,
            "cannot prove u16 within Even: the domain of Even calls self::is_even, opaque to subdomain proofs"
        );
    }

    #[test]
    fn callback_target_proves_an_eight_bit_source_from_its_table() {
        let config = "domain = self::is_odd(_), friend = Within for u8";
        let expansion = expanded(config, "pub struct Odd(u16);");

        assert!(
            expansion.contains("const WITHIN_PROOF_0 : () ="),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn non_const_callback_target_cannot_prove_an_eight_bit_source() {
        let config =
            "konst = none, domain = self::is_odd(_), friend = Within for u8";
        let error = error(config, "pub struct Odd(u16);");

        assert_eq!(
            error,
            "cannot prove u8 within Odd: the domain of Odd calls self::is_odd, opaque to subdomain proofs"
        );
    }

    #[test]
    fn walk_above_the_budget_cannot_prove() {
        let config =
            "domain = rem_euclid(1000) in ..200, friend = Within for u16";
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
        let config =
            "without = external, domain = ..=255, friend = Within for Percent";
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
    fn make_skips_validation_where_the_domain_proves_it() {
        let config = "domain = ..=255, friend = Make for Percent";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            expansion.contains("if self :: ByteItems :: IMPLIED_0"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn make_always_validates_what_a_function_maps() {
        let config = "domain = ..=255, mapped = Make for u16::from(Percent)";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(!expansion.contains("IMPLIED_"), "{config}: {expansion}");
        assert!(
            !expansion.contains("FRIEND_PROOF_"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn typekin_source_calls_the_shared_domain_check() {
        let config = "domain = ..=255, friend = Within for Percent";
        let expansion = expanded(config, "pub struct Byte(u16);");

        assert!(
            expansion
                .contains("proof :: internal :: int_within :: int_from_int"),
            "{config}: {expansion}"
        );
    }

    #[test]
    fn make_is_documented_as_proven() {
        let config = "domain = ..=255, friend = Within for Percent";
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
        let config = "domain = 1.., unsafe_code = deny, friend = \
            Within for Port";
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
        let config = "domain = ..=255, friend = Within for Percent";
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
        let config = "domain = ..=255, friend = Within for Tagged<D>";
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
