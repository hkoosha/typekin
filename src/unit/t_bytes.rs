//! `bytes`: typekin's own diagnostics.

#[cfg(test)]
mod expand {
    use crate::bytes::{
        Cfg,
        ekran,
    };

    pub(crate) fn expansion(
        config: &str,
        source: &str,
    ) -> syn::Result<String> {
        let config = syn::parse_str::<Cfg>(config)?;
        let item = syn::parse_str::<syn::ItemStruct>(source)?;
        return ekran(config, item).map(|it| it.to_string());
    }

    pub(crate) fn error(
        config: &str,
        source: &str,
    ) -> String {
        let expansion = expansion(config, source);
        assert!(expansion.is_err(), "{config}: {source}");
        return expansion.unwrap_err().to_string();
    }

    pub(crate) const UID: &str = "struct Uid([u8; 4]);";
}

#[cfg(test)]
mod item {
    use super::expand::{
        error,
        expansion,
    };

    const SHAPE: &str =
        "expected a tuple struct with exactly one `[u8; N]` field";

    #[test]
    fn accepts_a_byte_array_field() {
        let source = "pub struct Uid(pub(crate) [u8; 4]);";
        let expansion = expansion("", source);
        assert!(expansion.is_ok(), "{source}: {:?}", expansion.err());
    }

    #[test]
    fn rejects_generic_structs() {
        let source = "struct Uid<T>([u8; 4], T);";
        let error = error("", source);
        assert_eq!(error, "bytes does not support generic structs", "{source}");
    }

    #[test]
    fn rejects_named_fields() {
        let source = "struct Uid { bytes: [u8; 4] }";
        let error = error("", source);
        assert_eq!(error, SHAPE, "{source}");
    }

    #[test]
    fn rejects_unit_structs() {
        let source = "struct Uid;";
        let error = error("", source);
        assert_eq!(error, SHAPE, "{source}");
    }

    #[test]
    fn rejects_two_fields() {
        let source = "struct Uid([u8; 4], [u8; 4]);";
        let error = error("", source);
        assert_eq!(error, SHAPE, "{source}");
    }

    #[test]
    fn rejects_a_field_that_is_no_array() {
        let source = "struct Uid(u32);";
        let error = error("", source);
        assert_eq!(error, SHAPE, "{source}");
    }

    #[test]
    fn rejects_an_array_of_another_element() {
        let source = "struct Uid([u16; 4]);";
        let error = error("", source);
        assert_eq!(error, SHAPE, "{source}");
    }

    #[test]
    fn rejects_a_length_that_is_no_literal() {
        let source = "struct Uid([u8; LEN]);";
        let error = error("", source);
        assert_eq!(
            error,
            "write the array length as an integer literal: typekin needs it \
            at expansion for the length of the hex text",
            "{source}",
        );
    }

    #[test]
    fn rejects_an_empty_array() {
        let source = "struct Uid([u8; 0]);";
        let error = error("", source);
        assert_eq!(
            error,
            "`[u8; 0]` holds no identifier; give the array at least one byte",
            "{source}",
        );
    }

    #[test]
    fn rejects_a_derived_default_beside_callbacks() {
        let source = "#[derive(Default)] struct Uid([u8; 4]);";
        let error = error("valid = check", source);
        assert_eq!(
            error,
            "`Default` builds zero bytes without validation, so it cannot be \
            derived beside a `valid` callback; implement `Default` by hand",
            "{source}",
        );
    }
}

#[cfg(test)]
mod configuration {
    use super::expand::{
        UID,
        error,
        expansion,
    };

    #[test]
    fn accepts_a_len_matching_the_field() {
        let it = "len = 4";
        let expansion = expansion(it, UID);
        assert!(expansion.is_ok(), "{it}: {:?}", expansion.err());
    }

    #[test]
    fn rejects_a_len_disagreeing_with_the_field() {
        let it = "len = 6";
        let error = error(it, UID);
        assert_eq!(
            error, "`len = 6` disagrees with the field, `[u8; 4]`",
            "{it}"
        );
    }

    #[test]
    fn rejects_an_unknown_fmt() {
        let it = "fmt = base64";
        let error = error(it, UID);
        assert_eq!(error, "expected `hex_lower` or `hex_upper`", "{it}");
    }

    #[test]
    fn rejects_domain() {
        let it = "domain = 1..";
        let error = error(it, UID);
        assert_eq!(error, "`bytes` does not support `domain`", "{it}");
    }

    #[test]
    fn rejects_friend() {
        let it = "friend = _(u32) -> Make";
        let error = error(it, UID);
        assert_eq!(error, "`bytes` does not support `friend`", "{it}");
    }

    #[test]
    fn rejects_unsafe_code() {
        let it = "unsafe_code = deny";
        let error = error(it, UID);
        assert_eq!(error, "`bytes` does not support `unsafe_code`", "{it}");
    }

    #[test]
    fn rejects_an_unknown_key() {
        let it = "colour = red";
        let error = error(it, UID);
        assert_eq!(error, "unknown attribute", "{it}");
    }

    #[test]
    fn rejects_a_duplicated_key() {
        let it = "len = 4, len = 4";
        let error = error(it, UID);
        assert_eq!(error, "duplicated arg", "{it}");
    }

    #[test]
    fn rejects_an_integral_flag() {
        let it = "with = math_add";
        let error = error(it, UID);
        assert_eq!(error, "unknown flag", "{it}");
    }

    #[test]
    fn rejects_a_konst_flag() {
        let it = "with = konst_value";
        let error = error(it, UID);
        assert_eq!(error, "unknown flag", "{it}");
    }

    #[test]
    fn rejects_a_flag_in_with_and_without() {
        let it = "with = display, without = display";
        let error = error(it, UID);
        assert_eq!(
            error, "flag specified in both `with` and `without`",
            "{it}"
        );
    }

    #[test]
    fn rejects_a_callback_naming_a_reason() {
        let it = "valid = check -> Reason";
        let error = error(it, UID);
        assert_eq!(
            error,
            "only `text` callbacks name a reason (`check -> Reason`); \
            `bytes` `valid` callbacks return `bool`",
            "{it}",
        );
    }

    #[test]
    fn rejects_an_error_with_nothing_to_reject() {
        let it = "error = UidError, with = display";
        let error = error(it, UID);
        assert_eq!(
            error,
            "`error = UidError` needs something to reject: a `valid` \
            callback or `with = from_str`",
            "{it}",
        );
    }

    #[test]
    fn accepts_an_error_beside_from_str_alone() {
        let it = "error = UidError, with = from_str";
        let expansion = expansion(it, UID);
        assert!(expansion.is_ok(), "{it}: {:?}", expansion.err());
    }
}
