#[cfg(test)]
mod tests {
    use quote::{
        format_ident,
        quote,
    };

    use crate::integral::maker::ekran;
    use crate::zmachinery::zz_values::{
        N,
        Width,
    };

    #[test]
    fn u16_fits_a_16_bit_usize() {
        let source = N::U016;
        let target = N::USIZ;
        let width = Width::W16;
        let safe = source.can_safe_cast_to(target, width);

        assert!(safe, "{source:?} -> {target:?} on {width} bits");
    }

    #[test]
    fn u32_does_not_fit_a_16_bit_usize() {
        let source = N::U032;
        let target = N::USIZ;
        let width = Width::W16;
        let safe = source.can_safe_cast_to(target, width);

        assert!(!safe, "{source:?} -> {target:?} on {width} bits");
    }

    #[test]
    fn u16_does_not_fit_a_16_bit_isize() {
        let source = N::U016;
        let target = N::ISIZ;
        let width = Width::W16;
        let safe = source.can_safe_cast_to(target, width);

        assert!(!safe, "{source:?} -> {target:?} on {width} bits");
    }

    #[test]
    fn i16_fits_a_16_bit_isize() {
        let source = N::I016;
        let target = N::ISIZ;
        let width = Width::W16;
        let safe = source.can_safe_cast_to(target, width);

        assert!(safe, "{source:?} -> {target:?} on {width} bits");
    }

    #[test]
    fn automatic_usize_friend_uses_defaults_only_at_16_and_32_bits() {
        let cfg = syn::parse_quote! { konst = none, with = rt };
        let item = syn::parse_quote! { struct Word(u32); };
        let expansion = ekran(Box::new(cfg), item).unwrap().to_string();
        for name in [
            "Make",
            "TryMake",
        ] {
            let capability = format_ident!("{name}");
            let implementation = quote! {
                #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
                impl ::typekin::rt::#capability<Word, __Token> for ::core::primitive::usize {}
            };
            assert!(expansion.contains(&implementation.to_string()), "{name}");
        }
        assert!(!expansion.contains("fn _try_make ("));
    }
}
