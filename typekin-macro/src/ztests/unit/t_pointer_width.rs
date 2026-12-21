#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::typ::integral::maker::ekran;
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
        let cfg = syn::parse_quote! { konst = none, with = external };
        let item = syn::parse_quote! { struct Word(u32); };
        let expansion = ekran(Box::new(cfg), item);
        assert!(expansion.is_ok());
        let expansion = expansion.unwrap().to_string();
        let grant = quote! {
            #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
            impl ::typekin::facet::Grant<(Token, ::core::primitive::usize)> for Word
        };
        assert!(expansion.contains(&grant.to_string()), "{expansion}");
        assert!(!expansion.contains("fn try_make_friend ("));
    }
}
