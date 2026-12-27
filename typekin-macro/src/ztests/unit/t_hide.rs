#[cfg(test)]
mod tests {
    use quote::{
        ToTokens as _,
        quote,
    };
    use syn::{
        ItemEnum,
        ItemStruct,
        parse_quote,
    };

    use crate::typ::integral::cfg::Cfg;
    use crate::typ::integral::maker::ekran;
    use crate::zmachinery::hide::{
        Anchor,
        inner_visibility,
    };

    /// `T` and `N` are the item's parameters.
    fn anchor() -> Anchor {
        return Anchor::new([
            "T".to_owned(),
            "N".to_owned(),
        ]);
    }

    fn anchored_type(ty: syn::Type) -> String {
        return anchor().ty(&ty).to_token_stream().to_string();
    }

    fn expand(
        config: &str,
        source: &str,
    ) -> syn::Result<String> {
        let config = syn::parse_str::<Cfg>(config)?;
        let item = syn::parse_str::<ItemStruct>(source)?;
        return ekran(Box::new(config), item).map(|it| it.to_string());
    }

    #[test]
    fn hide_in_is_an_unknown_attribute() {
        let it = "hide_in = none";
        let this = syn::parse_str::<Cfg>(it);
        assert!(this.is_err(), "{it}");

        assert_eq!(this.unwrap_err().to_string(), "unknown attribute", "{it}");
    }

    #[test]
    fn private_item_becomes_pub_super_inside_the_module() {
        let declared = syn::Visibility::Inherited;
        let inner = inner_visibility(&declared);

        assert_eq!(quote! { #inner }.to_string(), "pub (super)");
    }

    #[test]
    fn pub_super_item_reaches_the_grandparent_inside_the_module() {
        let declared: syn::Visibility = syn::parse_quote! { pub(super) };
        let inner = inner_visibility(&declared);

        assert_eq!(quote! { #inner }.to_string(), "pub (in super :: super)");
    }

    #[test]
    fn crate_and_pub_items_keep_their_visibility() {
        let krate: syn::Visibility = syn::parse_quote! { pub(crate) };
        let public: syn::Visibility = syn::parse_quote! { pub };
        let inner_krate = inner_visibility(&krate);
        let inner_public = inner_visibility(&public);

        assert_eq!(quote! { #inner_krate }.to_string(), "pub (crate)");
        assert_eq!(quote! { #inner_public }.to_string(), "pub");
    }

    #[test]
    fn doc_strings_mentioning_super_are_allowed() {
        let expansion =
            expand("konst = none", r#"#[doc = "super::codec"] struct P(u8);"#);

        assert!(expansion.is_ok(), "{expansion:?}");
    }

    #[test]
    fn bindings_are_released_where_no_caller_name_reaches() {
        let expansion = expand(
            "domain = 1..=100, without = lit_macro",
            "struct Level(u8);",
        );
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(!expansion.contains("use super :: *"), "{expansion}");
        assert!(!expansion.contains("__value"), "{expansion}");
        assert!(!expansion.contains("@ _"), "{expansion}");
    }

    #[test]
    fn binding_typed_by_an_absolute_path_is_released() {
        let expansion = expand("domain = 1..=100", "struct Level(u8);");
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains("(value : :: core :: primitive :: u8)"),
            "{expansion}",
        );
    }

    #[test]
    fn friend_type_is_anchored_at_the_parent() {
        let expansion = expand(
            "without = external, domain = 1..=100, friend = Make for Source",
            "struct Level(u8);",
        );
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(!expansion.contains("use super :: *"), "{expansion}");
        assert!(
            expansion.contains("impl Seal for super :: Source"),
            "{expansion}"
        );
        assert!(
            expansion.contains("(value : :: core :: primitive :: u8)"),
            "{expansion}",
        );
    }

    #[test]
    fn callback_is_anchored_at_the_parent() {
        let expansion = expand("domain = checks::odd(_)", "struct Level(u8);");
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains("super :: checks :: odd (value)"),
            "{expansion}"
        );
        assert!(!expansion.contains("use super :: *"), "{expansion}");
    }

    #[test]
    fn binding_named_like_another_token_stays_reserved() {
        let expansion = expand("domain = value::odd(_)", "struct Level(u8);");
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains("super :: value :: odd (__value)"),
            "{expansion}"
        );
    }

    #[test]
    fn generic_bounds_are_anchored_and_parameters_stay_bare() {
        let expansion = expand(
            "domain = 1..=100",
            "struct Level<T: Unit + Copy>(u8) where T: Into<Meters>;",
        );
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains("struct Level < T : super :: Unit + Copy >"),
            "{expansion}",
        );
        assert!(
            expansion.contains("T : Into < super :: Meters >"),
            "{expansion}",
        );
        assert!(!expansion.contains("use super :: *"), "{expansion}");
    }

    #[test]
    fn doc_link_imports_the_caller_names_for_rustdoc_only() {
        let expansion = expand(
            "domain = 1..=100, without = lit_macro",
            "/// Above [`Floor`].\nstruct Level(u8);",
        );
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains(
                "struct Level (LevelStorage) ; # [cfg (doc)] \
                # [allow (unused_imports)] use super :: * ;"
            ),
            "{expansion}",
        );
        assert_eq!(expansion.matches("use super :: *").count(), 1);
        assert!(!expansion.contains("__value"), "{expansion}");
    }

    #[test]
    fn prelude_and_standard_crates_stay_bare() {
        let ty = parse_quote! { Option<Vec<Box<dyn Fn(String) -> Meters>>> };
        let crates = parse_quote! {
            (core::num::NonZeroU8, std::string::String, alloc::vec::Vec<u8>)
        };

        assert_eq!(
            anchored_type(ty),
            "Option < Vec < Box < dyn Fn (String) -> super :: Meters > > >",
        );
        assert_eq!(
            anchored_type(crates),
            "(core :: num :: NonZeroU8 , std :: string :: String , alloc :: \
            vec :: Vec < u8 >)",
        );
    }

    #[test]
    fn anchored_paths_and_primitives_stay_as_written() {
        let ty = parse_quote! {
            (::uuid::Uuid, crate::Meters, self::Feet, super::Yards, Self, str, u8)
        };

        assert_eq!(
            anchored_type(ty),
            "(:: uuid :: Uuid , crate :: Meters , self :: Feet , super :: \
            Yards , Self , str , u8)",
        );
    }

    #[test]
    fn parameters_stay_bare_and_caller_paths_gain_super() {
        let ty = parse_quote! { (&'a T::Unit, [Meters; N], fn(Feet) -> T) };

        assert_eq!(
            anchored_type(ty),
            "(& 'a T :: Unit , [super :: Meters ; N] , fn (super :: Feet) -> T)",
        );
    }

    #[test]
    fn qualified_self_anchors_the_trait_and_the_type() {
        let ty = parse_quote! { <Meters as Unit>::Base };
        let bare = parse_quote! { <T>::Base };

        assert_eq!(
            anchored_type(ty),
            "< super :: Meters as super :: Unit > :: Base",
        );
        assert_eq!(anchored_type(bare), "< T > :: Base");
    }

    #[test]
    fn impl_and_dyn_bounds_are_anchored() {
        let ty =
            parse_quote! { (impl Unit + Send, Box<dyn Unit<Base = Meters>>) };

        assert_eq!(
            anchored_type(ty),
            "(impl super :: Unit + Send , Box < dyn super :: Unit < Base = \
            super :: Meters > >)",
        );
    }

    #[test]
    fn macro_call_in_a_discriminant_is_an_error_at_the_call() {
        let config =
            syn::parse_str::<crate::typ::bitflag::cfg::Cfg>("repr = u8");
        assert!(config.is_ok());
        let item = syn::parse_str::<ItemEnum>(
            "enum Perm { Read = 1, Write = flags!(write) }",
        );
        assert!(item.is_ok());
        let expansion = crate::typ::bitflag::maker::ekran(
            Box::new(config.unwrap()),
            item.unwrap(),
        );
        let Err(error) = expansion
        else {
            panic!("a macro call in a discriminant is rejected");
        };

        assert_eq!(
            error.to_string(),
            "typekin writes this expression in the type's hidden module and \
            cannot anchor the paths inside a macro call; write a constant or \
            an anchored path (`crate::…`, `::…`)",
        );
    }

    /// `OTHER` could be a constant of the caller, which would silently become
    /// a new binding inside the module.
    #[test]
    fn name_declared_in_a_discriminant_is_an_error() {
        for value in [
            "match BASE { OTHER => 1, _ => 2 }",
            "{ let it = BASE; it << 1 }",
            "{ const IT: u8 = 1; IT }",
        ] {
            let config =
                syn::parse_str::<crate::typ::bitflag::cfg::Cfg>("repr = u8");
            assert!(config.is_ok(), "{value}");
            let source = format!("enum Perm {{ Read = {value} }}");
            let item = syn::parse_str::<ItemEnum>(&source);
            assert!(item.is_ok(), "{value}");
            let expansion = crate::typ::bitflag::maker::ekran(
                Box::new(config.unwrap()),
                item.unwrap(),
            );
            let Err(error) = expansion
            else {
                panic!("{value} is rejected");
            };

            assert_eq!(
                error.to_string(),
                "typekin writes this expression in the type's hidden module \
                and cannot tell a name declared here from a constant of \
                yours; calculate the value in a constant and write its name",
                "{value}",
            );
        }
    }

    #[test]
    fn anchored_discriminant_names_the_caller_constant() {
        let config =
            syn::parse_str::<crate::typ::bitflag::cfg::Cfg>("repr = u8");
        assert!(config.is_ok());
        let item = syn::parse_str::<ItemEnum>(
            "enum Perm { Read = 1, Write = READ << SHIFT }",
        );
        assert!(item.is_ok());
        let expansion = crate::typ::bitflag::maker::ekran(
            Box::new(config.unwrap()),
            item.unwrap(),
        );
        assert!(expansion.is_ok(), "{:?}", expansion.err());
        let expansion = expansion.unwrap().to_string();

        assert!(
            expansion.contains("Write = super :: READ << super :: SHIFT"),
            "{expansion}",
        );
    }
}
