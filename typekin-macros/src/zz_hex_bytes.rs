//! The hex codec of `bytes` (ADR 0048): the bodies of its writer, reader,
//! and padded text, which a type's own helpers and the runtime's
//! `typekin::rt::hex` (ADR 0051) both wrap.

use proc_macro2::{
    Literal,
    TokenStream,
};
use quote::quote;

/// The sixteen digits of a case, as a byte string literal.
pub(crate) fn table(upper: bool) -> Literal {
    return Literal::byte_string(match upper {
        true => b"0123456789ABCDEF",
        false => b"0123456789abcdef",
    });
}

/// Writes `bytes` (an iterable of `&u8`) into `text` (a `&mut [u8]` of
/// twice their length) as hex digits from `digits` (a `&[u8; 16]`), two
/// per byte, most significant nibble first.
pub(crate) fn encode_loop(
    digits: &TokenStream,
    text: &TokenStream,
    bytes: &TokenStream,
) -> TokenStream {
    return quote! {
        for (pair, byte) in #text.chunks_exact_mut(2).zip(#bytes) {
            pair[0] = #digits[usize::from(byte >> 4)];
            pair[1] = #digits[usize::from(byte & 0x0f)];
        }
    };
}

/// The body of `decode(text: &str) -> Result<[u8; n], Rejection>`: the
/// bytes of `digits` (`2n`) hex digits of either case; the first character
/// that is not a hex digit is reported before the length. `rejection` is
/// the path of the `Rejection` enum (`Length(usize)`, `Digit(char)`).
pub(crate) fn decode_body(
    n: &TokenStream,
    digits: &TokenStream,
    rejection: &TokenStream,
) -> TokenStream {
    return quote! {
        let mut bytes = [0u8; #n];
        let mut count = 0usize;
        for character in text.chars() {
            let ::core::option::Option::Some(digit) = character.to_digit(16)
            else {
                return ::core::result::Result::Err(#rejection::Digit(character));
            };
            if let ::core::option::Option::Some(byte) = bytes.get_mut(count / 2) {
                *byte = (*byte << 4) | digit as u8;
            }
            count += 1;
        }
        return match count == #digits {
            true => ::core::result::Result::Ok(bytes),
            false => ::core::result::Result::Err(#rejection::Length(count)),
        };
    };
}

/// The body of `fmt(&self, formatter)` writing hex digits padded as the
/// formatter asks: `bind` binds `text`, which `bytes` reads as the digits'
/// `&[u8]`.
pub(crate) fn pad_body(
    bind: &TokenStream,
    bytes: &TokenStream,
) -> TokenStream {
    return quote! {
        #bind
        return match ::core::str::from_utf8(#bytes) {
            ::core::result::Result::Ok(text) => formatter.pad(text),
            ::core::result::Result::Err(_) => {
                ::core::result::Result::Err(::core::fmt::Error)
            }
        };
    };
}
