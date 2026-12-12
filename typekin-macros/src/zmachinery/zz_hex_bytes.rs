//! The hex codec of `bytes` (ADR 0036): the bodies of its writer, reader,
//! and padded text, which a type's own helpers and the runtime's
//! `typekin::rt::hex` (ADR 0038) both wrap.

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
        for (pair, __byte) in #text.chunks_exact_mut(2).zip(#bytes) {
            pair[0] = #digits[::core::primitive::usize::from(__byte >> 4)];
            pair[1] = #digits[::core::primitive::usize::from(__byte & 0x0f)];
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
        let mut __bytes = [0u8; #n];
        let mut __count = 0usize;
        for __character in __text.chars() {
            let ::core::option::Option::Some(__digit) = __character.to_digit(16)
            else {
                return ::core::result::Result::Err(#rejection::Digit(__character));
            };
            if let ::core::option::Option::Some(__byte) = __bytes.get_mut(__count / 2) {
                *__byte = (*__byte << 4) | __digit as ::core::primitive::u8;
            }
            __count += 1;
        }
        return match __count == #digits {
            true => ::core::result::Result::Ok(__bytes),
            false => ::core::result::Result::Err(#rejection::Length(__count)),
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
            ::core::result::Result::Ok(__text) => __formatter.pad(__text),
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
        if ::serde::Serializer::is_human_readable(&__serializer) {
            let __text = #encode;
            return match ::core::str::from_utf8(#digits) {
                ::core::result::Result::Ok(__text) => {
                    ::serde::Serializer::serialize_str(__serializer, __text)
                }
                ::core::result::Result::Err(_) => ::core::result::Result::Err(
                    <__S::Error as ::serde::ser::Error>::custom(
                        "typekin hex encoding violated",
                    ),
                ),
            };
        }
        let mut __tuple = ::serde::Serializer::serialize_tuple(__serializer, #n)?;
        for __byte in #bytes {
            ::serde::ser::SerializeTuple::serialize_element(&mut __tuple, __byte)?;
        }
        return ::serde::ser::SerializeTuple::end(__tuple);
    };
}

/// The body of a bytes visitor's `visit_seq`: `n` bytes from `sequence`,
/// handed to `__admit`.
pub(crate) fn visit_seq_body(n: &TokenStream) -> TokenStream {
    return quote! {
        let mut __bytes = [0u8; #n];
        for (__index, __byte) in __bytes.iter_mut().enumerate() {
            *__byte = match ::serde::de::SeqAccess::next_element::<::core::primitive::u8>(&mut __sequence)? {
                ::core::option::Option::Some(__byte) => __byte,
                ::core::option::Option::None => {
                    return ::core::result::Result::Err(
                        <__A::Error as ::serde::de::Error>::invalid_length(__index, &self),
                    );
                }
            };
        }
        return __admit(__bytes);
    };
}

/// The body of a bytes visitor's `visit_bytes`: `value` as an `array`,
/// handed to `__admit`, else a length rejected through `error` (the
/// visitor's `E` as `serde::de::Error`).
pub(crate) fn visit_bytes_body(
    array: &TokenStream,
    error: &TokenStream,
) -> TokenStream {
    return quote! {
        return match <#array as ::core::convert::TryFrom<&[::core::primitive::u8]>>::try_from(__value) {
            ::core::result::Result::Ok(__bytes) => __admit(__bytes),
            ::core::result::Result::Err(_) => ::core::result::Result::Err(
                #error::invalid_length(__value.len(), &self),
            ),
        };
    };
}
