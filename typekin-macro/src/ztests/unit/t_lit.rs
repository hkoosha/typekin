#[cfg(test)]
mod tests {
    use quote::{
        format_ident,
        quote,
    };
    use syn::{
        Generics,
        ItemStruct,
        Visibility,
    };

    use crate::machinery::lib::{
        Messages,
        Wording,
    };
    use crate::machinery::lit::{
        LitCfg,
        LitMacro,
    };
    use crate::typ::numeric::cfg::Cfg;
    use crate::typ::numeric::maker::ekran;

    fn expand(
        config: &str,
        source: &str,
    ) -> syn::Result<String> {
        let config = syn::parse_str::<Cfg>(config)?;
        let item = syn::parse_str::<ItemStruct>(source)?;
        return ekran(Box::new(config), item).map(|it| it.to_string());
    }

    fn lit_of(
        ty: &syn::Ident,
        generics: &Generics,
        visibility: &Visibility,
    ) -> syn::Result<LitMacro> {
        let messages =
            Messages::new(ty, None, String::new(), &Wording::default());
        return LitMacro::new(
            ty,
            generics,
            visibility,
            &LitCfg::default(),
            &messages,
            quote! { ::typekin::proof::IntKin },
        );
    }

    fn private_lit(ty: &str) -> syn::Result<LitMacro> {
        return lit_of(
            &format_ident!("{}", ty),
            &Generics::default(),
            &Visibility::Inherited,
        );
    }

    fn definition_of(source: &str) -> String {
        let item = syn::parse_str::<ItemStruct>(source);
        assert!(item.is_ok(), "{source}");
        let item = item.unwrap();
        let lit = lit_of(&item.ident, &item.generics, &item.vis);
        assert!(lit.is_ok(), "{source}");

        return lit.unwrap().definition(&item.vis, false).to_string();
    }

    #[test]
    fn keyword_name_is_rejected() {
        let ty = "Ref";
        let lit = private_lit(ty);
        assert!(lit.is_err(), "{ty}");

        assert_eq!(
            lit.err().unwrap().to_string(),
            "`Ref` would generate `ref!`, which is a keyword; set `lit_name` \
            or add `without = lit_macro`"
        );
    }

    #[test]
    fn a_name_that_shadows_a_prelude_macro_is_rejected() {
        for (ty, name) in [
            ("CfgSelect", "cfg_select"),
            ("CompileError", "compile_error"),
        ] {
            let lit = private_lit(ty);
            assert!(lit.is_err(), "{ty}");

            assert_eq!(
                lit.err().unwrap().to_string(),
                format!(
                    "`{ty}` would generate `{name}!`, shadowing `core::{name}!`; \
                    set `lit_name` or add `without = lit_macro`"
                ),
                "{ty}",
            );
        }
    }

    #[test]
    fn a_lit_name_that_shadows_a_prelude_macro_is_rejected() {
        for name in [
            "cfg_select",
            "println",
        ] {
            let config = format!("domain = 1.., lit_name = {name}");
            let expansion = expand(&config, "struct Port(u16);");
            assert!(expansion.is_err(), "{config}");

            assert_eq!(
                expansion.unwrap_err().to_string(),
                format!(
                    "`lit_name = {name}` would generate `{name}!`, shadowing \
                    `core::{name}!`; choose another name"
                ),
                "{config}",
            );
        }
    }

    #[test]
    fn keyword_lit_name_is_rejected() {
        let config = "domain = 1.., lit_name = r#loop";
        let expansion = expand(config, "struct Port(u16);");
        assert!(expansion.is_err(), "{config}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`lit_name = loop` would generate `loop!`, which is a keyword; \
            choose another name"
        );
    }

    #[test]
    fn lit_path_must_start_at_the_crate_root() {
        let config = "domain = 1.., lit_path = net::Port";
        let expansion = expand(config, "struct Port(u16);");
        assert!(expansion.is_err(), "{config}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "lit_path must be a crate-relative path such as `crate::net::Port`"
        );
    }

    #[test]
    fn lit_path_rejects_generic_arguments() {
        let config = "domain = 1.., lit_path = crate::net::Port<u8>";
        let expansion = expand(config, "struct Port(u16);");
        assert!(expansion.is_err(), "{config}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "lit_path cannot have generic arguments"
        );
    }

    #[test]
    fn literal_doc_names_the_type_without_usage_instructions() {
        let source = "struct Port(u16);";
        let definition = definition_of(source);

        assert!(definition.contains("[`Port`] literal."), "{source}");
        assert!(!definition.contains("cargo check"), "{source}");
    }

    #[test]
    fn generic_type_without_defaults_rejects_the_plain_form() {
        let source = "struct Tagged<D>(u32);";
        let definition = definition_of(source);

        assert!(!definition.contains("cargo check"), "{source}");
        assert!(
            definition.contains(
                "($ value : expr) => { :: core :: compile_error ! (\"`tagged!` \
                needs generic arguments"
            ),
            "{source}: {definition}"
        );
        assert!(
            definition.contains("([$ ($ args : tt) *] : $ value : expr)"),
            "{source}: {definition}"
        );
    }

    #[test]
    fn definition_contains_no_unsafe() {
        let source = "pub struct Tagged<D>(u32);";
        let definition = definition_of(source);

        assert!(!definition.contains("unsafe"), "{source}: {definition}");
    }

    #[test]
    fn non_const_try_make_rejects_lit_macro() {
        let config = "domain = 1.., konst = false, with = lit_macro";
        let expansion = expand(config, "struct Port(u16);");
        assert!(expansion.is_err(), "{config}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`lit_macro` needs a const `try_make`, which `konst = false` turns \
            off; remove one of them"
        );
    }

    #[test]
    fn lit_name_requires_the_macro() {
        let config = "domain = 1.., without = lit_macro, lit_name = port_no";
        let expansion = expand(config, "struct Port(u16);");
        assert!(expansion.is_err(), "{config}");

        assert_eq!(
            expansion.unwrap_err().to_string(),
            "`lit_name` needs the literal macro"
        );
    }
}
