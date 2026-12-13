#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::ItemStruct;

    use crate::integral::cfg::Cfg;
    use crate::integral::maker::ekran;
    use crate::zmachinery::zz_hide::inner_visibility;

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
    fn friend_type_imports_the_caller_names_into_the_whole_scope() {
        let expansion = expand(
            "domain = 1..=100, friend = _(Source) -> Make",
            "struct Level(u8);",
        );
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains(
                "const _ : () = { # [allow (unused_imports)] use super :: * ; \
                if ! (:: core :: mem :: size_of :: < Level >"
            ),
            "{expansion}",
        );
        assert!(expansion.contains("impl __Seal for Source"), "{expansion}");
        assert!(
            expansion.contains("(__value : :: core :: primitive :: u8)"),
            "{expansion}",
        );
    }

    #[test]
    fn callback_resolves_through_an_expression_local_import() {
        let expansion = expand("valid = check", "struct Level(u8);");
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains(
                "({ # [allow (unused_imports)] use super :: * ; check }) \
                (value)"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn binding_named_like_another_token_stays_reserved() {
        let expansion = expand("valid = value", "struct Level(u8);");
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains(
                "({ # [allow (unused_imports)] use super :: * ; value }) \
                (__value)"
            ),
            "{expansion}",
        );
    }

    #[test]
    fn doc_link_imports_the_caller_names_into_the_module() {
        let expansion = expand(
            "domain = 1..=100",
            "/// Above [`Floor`].\nstruct Level(u8);",
        );
        assert!(expansion.is_ok(), "{expansion:?}");
        let expansion = expansion.unwrap();

        assert!(
            expansion.contains(
                "struct Level (__LevelStorage) ; \
                # [allow (unused_imports)] use super :: * ;"
            ),
            "{expansion}",
        );
        assert!(expansion.contains("__value"), "{expansion}");
    }
}
