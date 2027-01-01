#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::machinery::values::{
        N,
        Width,
    };
    use crate::typ::numeric::maker::ekran;

    #[test]
    fn a_16_bit_usize_holds_up_to_16_unsigned_bits() {
        for (source, expected) in [
            (N::U016, true),
            (N::U032, false),
        ] {
            let safe = source.can_safe_cast_to(N::USIZ, Width::W16);

            assert_eq!(safe, expected, "{source:?} -> usize on 16 bits");
        }
    }

    #[test]
    fn a_16_bit_isize_holds_i16_but_not_u16() {
        for (source, expected) in [
            (N::I016, true),
            (N::U016, false),
        ] {
            let safe = source.can_safe_cast_to(N::ISIZ, Width::W16);

            assert_eq!(safe, expected, "{source:?} -> isize on 16 bits");
        }
    }

    #[test]
    fn automatic_usize_friend_uses_defaults_only_at_16_and_32_bits() {
        let cfg = syn::parse_quote! { konst = false, with = external };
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
