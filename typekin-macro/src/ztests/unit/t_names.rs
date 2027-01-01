//! Names a user chooses for items typekin declares beside a type
//! (`value_name`, `seal`): a clash with another name beside the type,
//! or the reserved `__` prefix, is reported at the chosen name, not by
//! rustc at the attribute. Names that a generated variable could have are
//! rejected, and a generated parameter keeps its `__` beside one of its name.

#[cfg(test)]
mod check {
    use proc_macro2::TokenStream;
    use syn::parse::Parse;

    /// The message of expanding `source` under `config` with `ekran`,
    /// asserting the error points at the last `at` in `config`.
    pub(crate) fn rejected<C: Parse, I: Parse>(
        config: &str,
        source: &str,
        at: &str,
        ekran: impl FnOnce(C, I) -> syn::Result<TokenStream>,
    ) -> String {
        let parsed = syn::parse_str::<C>(config);
        assert!(parsed.is_ok(), "{config}");
        let item = syn::parse_str::<I>(source);
        assert!(item.is_ok(), "{source}");
        let expansion = ekran(parsed.unwrap(), item.unwrap());
        assert!(expansion.is_err(), "{config}: {source}");
        let error = expansion.unwrap_err();
        assert_eq!(
            error.span().start().column,
            config.rfind(at).unwrap(),
            "{config}",
        );
        return error.to_string();
    }
}

#[cfg(test)]
mod bitflag {
    use syn::ItemEnum;

    use super::check::rejected;
    use crate::typ::bitflag::cfg::Cfg;
    use crate::typ::bitflag::maker::ekran;

    const LEVEL: &str = "enum Level { Read = 1, Write = 2 }";

    fn bitflag(
        config: &str,
        at: &str,
    ) -> String {
        return rejected(config, LEVEL, at, |config: Cfg, item: ItemEnum| {
            ekran(Box::new(config), item)
        });
    }

    #[test]
    fn value_name_like_the_enum_fails_at_the_name() {
        assert_eq!(
            bitflag("repr = u8, value_name = Level", "Level"),
            "`Level` is the name of the type itself; choose another name",
        );
    }

    #[test]
    fn value_name_with_the_reserved_prefix_fails_at_the_name() {
        assert_eq!(
            bitflag("repr = u8, value_name = __Level", "__Level"),
            "`__Level` starts with `__`, which typekin reserves for the names \
            it generates; choose another name",
        );
    }
}

#[cfg(test)]
mod packed {
    use super::check::rejected;
    use crate::typ::packed::maker::{
        Cfg,
        PackedItem,
        ekran,
    };

    const HEADER: &str = "
        pub struct Header {
            #[bits(8..16)] pub id: PageId,
            #[bits(0..8)] pub data: u8,
        }
    ";

    fn packed(
        config: &str,
        at: &str,
    ) -> String {
        return rejected(
            config,
            HEADER,
            at,
            |config: Cfg, item: PackedItem| ekran(Box::new(config), item),
        );
    }

    #[test]
    fn value_name_like_the_type_fails_at_the_name() {
        assert_eq!(
            packed("repr = u16, value_name = Header", "Header"),
            "`Header` is the name of the type itself; choose another name",
        );
    }

    #[test]
    fn value_name_like_the_error_fails_at_the_name() {
        let config = "repr = u16, overlay = error, value_name = HeaderError";

        assert_eq!(
            packed(config, "HeaderError"),
            "`HeaderError` is also the name of an item typekin generates \
            beside `Header`; choose another name",
        );
    }
}

#[cfg(test)]
mod friends {
    use syn::Item;

    use super::check::rejected;
    use crate::typing::friendship::{
        Cfg,
        ekran,
    };

    #[test]
    fn seal_named_like_a_capability_trait_fails_at_the_name() {
        let config =
            "relation = u8, mapped = Make for to_u8(Source), seal = Make";
        let message = rejected(
            config,
            "struct Level(u8);",
            "Make",
            |config: Cfg, item: Item| ekran(config, item),
        );

        assert_eq!(
            message,
            "`Make` is also the name of an item typekin generates beside \
            `Level`; choose another name",
        );
    }
}

/// The type, a `const` parameter, a chosen name and a node of the tree exist
/// in the private module, where a generated variable could have their name.
#[cfg(test)]
mod lowercase {
    use proc_macro2::TokenStream;
    use syn::{
        ItemEnum,
        ItemStruct,
    };

    use super::check::rejected;
    use crate::typ::{
        bitflag,
        numeric,
        packed,
    };

    fn message(name: &str) -> String {
        return format!(
            "`{name}` starts with a lowercase letter, as the variables in the \
            generated code do; choose another name"
        );
    }

    fn integral(
        config: &str,
        source: &str,
    ) -> syn::Result<TokenStream> {
        let config = syn::parse_str::<numeric::cfg::Cfg>(config).unwrap();
        let item = syn::parse_str::<ItemStruct>(source).unwrap();
        return numeric::maker::ekran(Box::new(config), item);
    }

    #[test]
    fn type_is_rejected_at_its_name() {
        let source = "struct value(u8);";
        let error = integral("domain = 1..=9", source).unwrap_err();

        assert_eq!(error.to_string(), message("value"));
        assert_eq!(error.span().start().column, source.find("value").unwrap());
    }

    #[test]
    fn raw_type_is_rejected() {
        let error = integral("domain = 1..=9", "struct r#type(u8);");
        let error = error.unwrap_err();

        assert_eq!(error.to_string(), message("type"));
    }

    #[test]
    fn const_parameter_is_rejected_at_its_name() {
        let source = "struct Level<const raw: u8>(u8);";
        let error = integral("domain = 1..=9", source).unwrap_err();

        assert_eq!(error.to_string(), message("raw"));
        assert_eq!(error.span().start().column, source.find("raw").unwrap());
    }

    #[test]
    fn bitflag_value_name_is_rejected_at_the_name() {
        let message_at = rejected(
            "repr = u8, value_name = bits",
            "enum Level { Read = 1 }",
            "bits",
            |config: bitflag::cfg::Cfg, item: ItemEnum| {
                return bitflag::maker::ekran(Box::new(config), item);
            },
        );

        assert_eq!(message_at, message("bits"));
    }

    #[test]
    fn packed_value_name_is_rejected_at_the_name() {
        let message_at = rejected(
            "repr = u8, value_name = raw",
            "struct Header { #[bits(0..8)] data: u8 }",
            "raw",
            |config: packed::maker::Cfg, item: packed::maker::PackedItem| {
                return packed::maker::ekran(Box::new(config), item);
            },
        );

        assert_eq!(message_at, message("raw"));
    }

    #[test]
    fn tree_node_is_rejected_at_the_name() {
        let message_at = rejected(
            "tree = Unit { value }",
            "struct Level(u8);",
            "value",
            |config: numeric::cfg::Cfg, item: ItemStruct| {
                return numeric::maker::ekran(Box::new(config), item);
            },
        );

        assert_eq!(message_at, message("value"));
    }
}

/// Generated parameters beside those of the type.
#[cfg(test)]
mod parameters {
    use syn::ItemStruct;

    use crate::typ::numeric::cfg::Cfg;
    use crate::typ::numeric::maker::ekran;

    fn expand(source: &str) -> String {
        // Such a type writes its checked operators itself.
        let config = "overlay = [saturating, checked], domain = 1..=100";
        let config = syn::parse_str::<Cfg>(config).unwrap();
        let item = syn::parse_str::<ItemStruct>(source).unwrap();
        return ekran(Box::new(config), item).unwrap().to_string();
    }

    #[test]
    fn free_name_has_no_prefix() {
        let expansion = expand("struct W(u32);");

        assert!(expansion.contains("fn checked_add < T >"), "{expansion}");
    }

    #[test]
    fn taken_name_keeps_the_prefix() {
        let expansion = expand("struct W<T>(u32);");

        assert!(expansion.contains("fn checked_add < __T >"), "{expansion}");
    }

    #[test]
    fn name_taken_with_its_prefix_gets_a_longer_one() {
        let expansion = expand("struct W<T, __T>(u32);");

        assert!(expansion.contains("fn checked_add < ___T >"), "{expansion}");
    }
}
