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

/// The body of `Serialize::serialize` for bytes: the hex digits `encode`
/// writes into `text` (which `digits` reads as `&[u8]`) in human-readable
/// formats, else a tuple of the `n` bytes `bytes` iterates.
pub(crate) fn serialize_body(
    encode: &TokenStream,
    digits: &TokenStream,
    n: &TokenStream,
    bytes: &TokenStream,
) -> TokenStream {
    return quote! {
        if ::serde::Serializer::is_human_readable(&serializer) {
            let text = #encode;
            return match ::core::str::from_utf8(#digits) {
                ::core::result::Result::Ok(text) => {
                    ::serde::Serializer::serialize_str(serializer, text)
                }
                ::core::result::Result::Err(_) => ::core::result::Result::Err(
                    <S::Error as ::serde::ser::Error>::custom(
                        "typekin hex encoding violated",
                    ),
                ),
            };
        }
        let mut tuple = ::serde::Serializer::serialize_tuple(serializer, #n)?;
        for byte in #bytes {
            ::serde::ser::SerializeTuple::serialize_element(&mut tuple, byte)?;
        }
        return ::serde::ser::SerializeTuple::end(tuple);
    };
}

/// The body of a bytes visitor's `visit_seq`: `n` bytes from `sequence`,
/// handed to `admit`.
pub(crate) fn visit_seq_body(n: &TokenStream) -> TokenStream {
    return quote! {
        let mut bytes = [0u8; #n];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = match ::serde::de::SeqAccess::next_element::<u8>(&mut sequence)? {
                ::core::option::Option::Some(byte) => byte,
                ::core::option::Option::None => {
                    return ::core::result::Result::Err(
                        <A::Error as ::serde::de::Error>::invalid_length(index, &self),
                    );
                }
            };
        }
        return admit(bytes);
    };
}

/// The body of a bytes visitor's `visit_bytes`: `value` as an `array`,
/// handed to `admit`, else a length rejected through `error` (the
/// visitor's `E` as `serde::de::Error`).
pub(crate) fn visit_bytes_body(
    array: &TokenStream,
    error: &TokenStream,
) -> TokenStream {
    return quote! {
        return match <#array as ::core::convert::TryFrom<&[u8]>>::try_from(value) {
            ::core::result::Result::Ok(bytes) => admit(bytes),
            ::core::result::Result::Err(_) => ::core::result::Result::Err(
                #error::invalid_length(value.len(), &self),
            ),
        };
    };
}
