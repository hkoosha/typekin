//! Names a user chooses for items typekin declares beside a type (`error =
//! Name`, `value_name`, `seal`): a clash with another name beside the type,
//! or the reserved `__` prefix, is reported at the chosen name, not by
//! rustc at the attribute.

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
mod integral {
    use syn::ItemStruct;

    use super::check::rejected;
    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;

    fn integral(
        config: &str,
        at: &str,
    ) -> String {
        return rejected(
            config,
            "struct Level(u8);",
            at,
            |config: Cfg, item: ItemStruct| ekran(Box::new(config), item),
        );
    }

    #[test]
    fn error_named_like_the_parse_error_fails_at_the_name() {
        assert_eq!(
            integral(
                "domain = 1..=9, error = LevelParseError",
                "LevelParseError"
            ),
            "`LevelParseError` is also the name of an item typekin generates \
            beside `Level`; choose another name",
        );
    }

    #[test]
    fn error_named_like_the_type_fails_at_the_name() {
        assert_eq!(
            integral("domain = 1..=9, error = Level", "Level"),
            "`Level` is the name of the type itself; choose another name",
        );
    }

    #[test]
    fn error_with_the_reserved_prefix_fails_at_the_name() {
        assert_eq!(
            integral("domain = 1..=9, error = __Level", "__Level"),
            "`__Level` starts with `__`, which typekin reserves for the names \
            it generates; choose another name",
        );
    }
}

#[cfg(test)]
mod float {
    use syn::ItemStruct;
    use syn::parse::{
        Parse,
        ParseStream,
    };

    use super::check::rejected;
    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;

    struct FloatCfg(Cfg);

    impl Parse for FloatCfg {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            return Cfg::parse_float(input).map(Self);
        }
    }

    #[test]
    fn error_named_like_the_parse_error_fails_at_the_name() {
        let config = "domain = 0.0..=1.0, error = RatioParseError";
        let message = rejected(
            config,
            "struct Ratio(f64);",
            "RatioParseError",
            |config: FloatCfg, item: ItemStruct| {
                ekran(Box::new(config.0), item)
            },
        );

        assert_eq!(
            message,
            "`RatioParseError` is also the name of an item typekin generates \
            beside `Ratio`; choose another name",
        );
    }
}

#[cfg(test)]
mod version {
    use syn::ItemStruct;
    use syn::parse::{
        Parse,
        ParseStream,
    };

    use super::check::rejected;
    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;
    use crate::integral::profile::ProfileKind;

    struct VersionCfg(Cfg);

    impl Parse for VersionCfg {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            return Cfg::parse_with_profile(input, ProfileKind::Version)
                .map(Self);
        }
    }

    #[test]
    fn error_named_like_the_type_fails_at_the_name() {
        let config = "supported = 1..=3, current = 2, error = Schema";
        let message = rejected(
            config,
            "struct Schema(u8);",
            "Schema",
            |config: VersionCfg, item: ItemStruct| {
                ekran(Box::new(config.0), item)
            },
        );

        assert_eq!(
            message,
            "`Schema` is the name of the type itself; choose another name",
        );
    }
}

#[cfg(test)]
mod bitflag {
    use syn::ItemEnum;

    use super::check::rejected;
    use crate::bitflag::{
        Cfg,
        ekran,
    };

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
    fn value_error_named_like_the_enum_fails_at_the_name() {
        assert_eq!(
            bitflag(
                "repr = u8, integral = [domain = ..=3, error = Level]",
                "Level"
            ),
            "`Level` is the name of the type itself; choose another name",
        );
    }

    #[test]
    fn value_error_named_like_the_value_parse_error_fails_at_the_name() {
        let config = "repr = u8, integral = [domain = ..=3, error = \
            LevelValueParseError]";

        assert_eq!(
            bitflag(config, "LevelValueParseError"),
            "`LevelValueParseError` is also the name of an item typekin \
            generates beside `Level`; choose another name",
        );
    }
}

#[cfg(test)]
mod packed {
    use super::check::rejected;
    use crate::packed::{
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
    fn error_named_like_the_values_struct_fails_at_the_name() {
        assert_eq!(
            packed("repr = u16, error = HeaderValues", "HeaderValues",),
            "`HeaderValues` is also the name of an item typekin generates \
            beside `Header`; choose another name",
        );
    }

    #[test]
    fn error_named_like_the_chosen_value_name_fails_at_the_error() {
        let config = "repr = u16, value_name = Parts, error = Parts";

        assert_eq!(
            packed(config, "Parts"),
            "`Parts` is chosen for two items beside `Header`; choose another \
            name",
        );
    }
}

#[cfg(test)]
mod text {
    use syn::ItemStruct;

    use super::check::rejected;
    use crate::text::cfg::Cfg;
    use crate::text::maker::ekran;

    #[test]
    fn error_named_like_the_type_fails_at_the_name() {
        let config = "valid = is_slug, error = Slug";
        let message = rejected(
            config,
            "struct Slug(String);",
            "Slug",
            |config: Cfg, item: ItemStruct| ekran(config, item),
        );

        assert_eq!(
            message,
            "`Slug` is the name of the type itself; choose another name",
        );
    }
}

#[cfg(test)]
mod bytes {
    use syn::ItemStruct;

    use super::check::rejected;
    use crate::bytes::{
        Cfg,
        ekran,
    };

    #[test]
    fn error_named_like_the_parse_error_fails_at_the_name() {
        let config = "valid = not_zero, error = UidParseError, with = from_str";
        let message = rejected(
            config,
            "struct Uid([u8; 4]);",
            "UidParseError",
            |config: Cfg, item: ItemStruct| ekran(config, item),
        );

        assert_eq!(
            message,
            "`UidParseError` is also the name of an item typekin generates \
            beside `Uid`; choose another name",
        );
    }
}

#[cfg(test)]
mod duration {
    use syn::ItemStruct;

    use super::check::rejected;
    use crate::duration::{
        Cfg,
        ekran,
    };

    fn duration(
        config: &str,
        at: &str,
    ) -> String {
        return rejected(
            config,
            "struct Timeout(core::time::Duration);",
            at,
            |config: Cfg, item: ItemStruct| ekran(config, item),
        );
    }

    #[test]
    fn error_named_like_the_count_error_fails_at_the_name() {
        assert_eq!(
            duration(
                "unit = secs, domain = 1..=60, error = TimeoutCountError",
                "TimeoutCountError",
            ),
            "`TimeoutCountError` is also the name of an item typekin \
            generates beside `Timeout`; choose another name",
        );
    }

    #[test]
    fn error_named_like_the_serde_module_fails_at_the_name() {
        assert_eq!(
            duration(
                "unit = secs, domain = 1..=60, error = timeout_serde, with = \
                serde",
                "timeout_serde",
            ),
            "`timeout_serde` is also the name of an item typekin generates \
            beside `Timeout`; choose another name",
        );
    }
}

#[cfg(test)]
mod friends {
    use syn::Item;

    use super::check::rejected;
    use crate::friendship::{
        Cfg,
        ekran,
    };

    #[test]
    fn seal_named_like_a_capability_trait_fails_at_the_name() {
        let config =
            "relation = u8, friend = to_u8(Source) -> Make, seal = Make";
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
