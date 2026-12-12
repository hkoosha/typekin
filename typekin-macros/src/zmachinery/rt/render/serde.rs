//! The runtime's Serde helpers (ADR 0038), feature `serde`: the bodies of
//! the `Serialize` and `Deserialize` impls typekin generates under `rt`.
//! A rejection states the type's static message (a `FAILURE_*` constant),
//! then `: ` and what was read, as the inline impls do (ADR 0007).

use proc_macro2::TokenStream;
use quote::quote;

use crate::zmachinery::zz_hex_bytes;
use crate::zmachinery::zz_lib::Named as _;
use crate::zmachinery::zz_methods_bitflag::{
    SERDE_FLAG_EXPECTED,
    SERDE_FLAGS_EXPECTED,
    SerdeRepr,
};

/// `typekin::rt::serde`, the same in both trait modules.
pub(crate) fn serde_module() -> TokenStream {
    let raw = raw_fns();
    let text = text_fns();
    let hex = hex_fns();
    let flags = flag_fns();
    return quote! {
        /// The bodies of the Serde impls typekin generates under `rt`
        /// (feature `serde`). A rejection is the type's message, `: `, and
        /// what was read.
        #[cfg(feature = "serde")]
        pub mod serde {
            use super::{
                FlagEnum,
                FlagSet,
                HexBytes,
                Text,
                Typekin,
                UnitDuration,
                flags,
                hex,
            };

            #raw

            #text

            #hex

            #flags
        }
    };
}

/// A wrapper as its raw value, and a duration as its count.
fn raw_fns() -> TokenStream {
    return quote! {
        /// `__value` as its raw value.
        #[inline(always)]
        pub fn serialize_raw<__T, __S>(
            __value: &__T,
            __serializer: __S,
        ) -> ::core::result::Result<__S::Ok, __S::Error>
        where
            __T: Typekin + ::core::marker::Copy,
            __T::Raw: ::serde::Serialize,
            __S: ::serde::Serializer,
        {
            return ::serde::Serialize::serialize(&Typekin::raw(*__value), __serializer);
        }

        /// A raw value, validated through `try_construct`; a rejection is
        /// `FAILURE_VALUE` and the value.
        #[inline(always)]
        pub fn deserialize_raw<'__de, __T, __D>(
            __deserializer: __D,
        ) -> ::core::result::Result<__T, __D::Error>
        where
            __T: Typekin,
            __T::Raw: ::serde::Deserialize<'__de>
                + ::core::marker::Copy
                + ::core::fmt::Display,
            __D: ::serde::Deserializer<'__de>,
        {
            let __value = <__T::Raw as ::serde::Deserialize<'__de>>::deserialize(__deserializer)?;
            return match __T::try_construct(__value) {
                ::core::result::Result::Ok(__it) => ::core::result::Result::Ok(__it),
                ::core::result::Result::Err(_) => {
                    ::core::result::Result::Err(rejected(__T::FAILURE_VALUE, __value))
                }
            };
        }

        /// A duration as its count.
        #[inline(always)]
        pub fn serialize_count<__T, __S>(
            __value: &__T,
            __serializer: __S,
        ) -> ::core::result::Result<__S::Ok, __S::Error>
        where
            __T: UnitDuration + ::core::marker::Copy,
            __S: ::serde::Serializer,
        {
            return ::serde::Serializer::serialize_u64(__serializer, UnitDuration::count(*__value));
        }

        /// A count, validated through `try_from_count`; a rejection is
        /// `FAILURE_VALUE` and the count.
        #[inline(always)]
        pub fn deserialize_count<'__de, __T, __D>(
            __deserializer: __D,
        ) -> ::core::result::Result<__T, __D::Error>
        where
            __T: UnitDuration,
            __D: ::serde::Deserializer<'__de>,
        {
            let __count = <::core::primitive::u64 as ::serde::Deserialize<'__de>>::deserialize(__deserializer)?;
            return match __T::try_from_count(__count) {
                ::core::result::Result::Ok(__it) => ::core::result::Result::Ok(__it),
                ::core::result::Result::Err(_) => {
                    ::core::result::Result::Err(rejected(__T::FAILURE_VALUE, __count))
                }
            };
        }

        /// A rejection (ADR 0007): the static `message`, then `: ` and the
        /// `__context` read.
        #[inline(always)]
        fn rejected<__E>(
            message: &::core::primitive::str,
            __context: impl ::core::fmt::Display,
        ) -> __E
        where
            __E: ::serde::de::Error,
        {
            return __E::custom(::core::format_args!("{}: {}", message, __context));
        }
    };
}

/// A text of any owner as `str`. Reading stays in the text's own impl,
/// which validates before it gives the `String` away.
fn text_fns() -> TokenStream {
    return quote! {
        /// `__value` as `str`.
        #[inline(always)]
        pub fn serialize_text<__T, __S>(
            __value: &__T,
            __serializer: __S,
        ) -> ::core::result::Result<__S::Ok, __S::Error>
        where
            __T: Text,
            __S: ::serde::Serializer,
        {
            return ::serde::Serializer::serialize_str(__serializer, Text::as_str(__value));
        }
    };
}

/// Bytes as hex text in human-readable formats, the array's own form (a
/// tuple of `N` bytes, or a byte string read) otherwise.
fn hex_fns() -> TokenStream {
    let serialized = zz_hex_bytes::serialize_body(
        &quote! { __T::encode(&__bytes) },
        &quote! { __text.as_ref() },
        &quote! { N },
        &quote! { &__bytes },
    );
    let visit_seq = zz_hex_bytes::visit_seq_body(&quote! { N });
    let visit_bytes = zz_hex_bytes::visit_bytes_body(
        &quote! { [::core::primitive::u8; N] },
        &quote! { __E },
    );
    return quote! {
        /// `__value` as its hex digits, or a tuple of its bytes.
        #[inline(always)]
        pub fn serialize_hex<const N: ::core::primitive::usize, __T, __S>(
            __value: &__T,
            __serializer: __S,
        ) -> ::core::result::Result<__S::Ok, __S::Error>
        where
            __T: HexBytes<N> + ::core::marker::Copy,
            __S: ::serde::Serializer,
        {
            let __bytes = Typekin::raw(*__value);
            #serialized
        }

        /// Hex digits of either case, or `N` bytes, validated through
        /// `try_construct`.
        #[inline(always)]
        pub fn deserialize_hex<'__de, const N: ::core::primitive::usize, __T, __D>(
            __deserializer: __D,
        ) -> ::core::result::Result<__T, __D::Error>
        where
            __T: HexBytes<N>,
            __D: ::serde::Deserializer<'__de>,
        {
            if ::serde::Deserializer::is_human_readable(&__deserializer) {
                return ::serde::Deserializer::deserialize_str(
                    __deserializer,
                    HexVisitor::<N, __T>(::core::marker::PhantomData),
                );
            }
            return ::serde::Deserializer::deserialize_tuple(
                __deserializer,
                N,
                BytesVisitor::<N, __T>(::core::marker::PhantomData),
            );
        }

        /// Reads the hex text, either case.
        struct HexVisitor<const N: ::core::primitive::usize, __T>(::core::marker::PhantomData<__T>);

        impl<'__de, const N: ::core::primitive::usize, __T: HexBytes<N>> ::serde::de::Visitor<'__de> for HexVisitor<N, __T> {
            type Value = __T;

            #[inline(always)]
            fn expecting(
                &self,
                __formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return __formatter.write_fmt(::core::format_args!("{} hex digits", 2 * N));
            }

            #[inline(always)]
            fn visit_str<__E>(
                self,
                __text: &::core::primitive::str,
            ) -> ::core::result::Result<__T, __E>
            where
                __E: ::serde::de::Error,
            {
                let __bytes = match __T::decode(__text) {
                    ::core::result::Result::Ok(__bytes) => __bytes,
                    ::core::result::Result::Err(hex::Rejection::Length(__count)) => {
                        return ::core::result::Result::Err(rejected(__T::FAILURE_SYNTAX, __count));
                    }
                    ::core::result::Result::Err(hex::Rejection::Digit(__character)) => {
                        return ::core::result::Result::Err(rejected(
                            __T::FAILURE_HEX_DIGIT,
                            __character.escape_debug(),
                        ));
                    }
                };
                return match __T::try_construct(__bytes) {
                    ::core::result::Result::Ok(__it) => ::core::result::Result::Ok(__it),
                    ::core::result::Result::Err(_) => {
                        ::core::result::Result::Err(rejected(__T::FAILURE_VALUE, __text))
                    }
                };
            }
        }

        /// Reads `N` bytes: a tuple, as `[u8; N]` writes itself, or a byte
        /// string.
        struct BytesVisitor<const N: ::core::primitive::usize, __T>(::core::marker::PhantomData<__T>);

        impl<'__de, const N: ::core::primitive::usize, __T: HexBytes<N>> ::serde::de::Visitor<'__de> for BytesVisitor<N, __T> {
            type Value = __T;

            #[inline(always)]
            fn expecting(
                &self,
                __formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return __formatter.write_fmt(::core::format_args!("{} bytes", N));
            }

            #[inline(always)]
            fn visit_seq<__A>(
                self,
                mut __sequence: __A,
            ) -> ::core::result::Result<__T, __A::Error>
            where
                __A: ::serde::de::SeqAccess<'__de>,
            {
                #visit_seq
            }

            #[inline(always)]
            fn visit_bytes<__E>(
                self,
                __value: &[::core::primitive::u8],
            ) -> ::core::result::Result<__T, __E>
            where
                __E: ::serde::de::Error,
            {
                #visit_bytes
            }
        }

        /// Validates bytes read without text; a rejection appends them as
        /// hex.
        #[inline(always)]
        fn __admit<const N: ::core::primitive::usize, __T, __E>(__bytes: [::core::primitive::u8; N]) -> ::core::result::Result<__T, __E>
        where
            __T: HexBytes<N>,
            __E: ::serde::de::Error,
        {
            return match __T::try_construct(__bytes) {
                ::core::result::Result::Ok(__it) => ::core::result::Result::Ok(__it),
                ::core::result::Result::Err(_) => ::core::result::Result::Err(rejected(
                    __T::FAILURE_VALUE,
                    hex::HexText(__T::encode(&__bytes)),
                )),
            };
        }
    };
}

/// A bitflag enum by name or raw value, and a value by its names and
/// hexadecimal bits or its bits.
fn flag_fns() -> TokenStream {
    let int = quote! { crate::num::Int };
    let raw = quote! { <__F::Value as Typekin>::Raw };
    let variants = SerdeRepr::items()
        .map(SerdeRepr::variant)
        .collect::<Vec<_>>();
    let names = SerdeRepr::items().map(|it| {
        let variant = it.variant();
        let names = it.names(quote! { __human_readable });
        return quote! { Self::#variant => #names, };
    });
    return quote! {
        /// How a bitflag reads and writes itself: names in human-readable
        /// formats and the raw value otherwise (`serde = auto`), always
        /// names (`serde = name`), or always the raw value
        /// (`serde = value`).
        #[derive(
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::fmt::Debug,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
        )]
        pub enum FlagRepr {
            #(#variants,)*
        }

        impl FlagRepr {
            /// Whether to use names, in a format that is `human_readable`
            /// or not.
            #[must_use]
            #[inline(always)]
            pub const fn names(self, __human_readable: ::core::primitive::bool) -> ::core::primitive::bool {
                return match self {
                    #(#names)*
                };
            }
        }

        /// A flag as its name or its raw value.
        #[inline(always)]
        pub fn serialize_flag<__F, __S>(
            __flag: &__F,
            __serializer: __S,
            repr: FlagRepr,
        ) -> ::core::result::Result<__S::Ok, __S::Error>
        where
            __F: FlagEnum,
            #raw: ::serde::Serialize,
            __S: ::serde::Serializer,
        {
            if repr.names(::serde::Serializer::is_human_readable(&__serializer)) {
                return ::serde::Serializer::serialize_str(__serializer, __flag.name());
            }
            return ::serde::Serialize::serialize(&__flag.raw(), __serializer);
        }

        /// A flag by its name, or a raw value that is a flag's.
        #[inline(always)]
        pub fn deserialize_flag<'__de, __F, __D>(
            __deserializer: __D,
            repr: FlagRepr,
        ) -> ::core::result::Result<__F, __D::Error>
        where
            __F: FlagEnum,
            #raw: ::serde::Deserialize<'__de> + ::core::fmt::Display,
            __D: ::serde::Deserializer<'__de>,
        {
            if repr.names(::serde::Deserializer::is_human_readable(&__deserializer)) {
                return ::serde::Deserializer::deserialize_str(
                    __deserializer,
                    FlagVisitor::<__F>(::core::marker::PhantomData),
                );
            }
            let __bits = <#raw as ::serde::Deserialize<'__de>>::deserialize(__deserializer)?;
            for __flag in __F::items() {
                if #int::is_zero(#int::bit_xor(__flag.raw(), __bits)) {
                    return ::core::result::Result::Ok(*__flag);
                }
            }
            return ::core::result::Result::Err(rejected(__F::FAILURE_FLAG_VALUE, __bits));
        }

        /// A value as its names and hexadecimal bits, or its bits.
        #[inline(always)]
        pub fn serialize_flags<V, __S>(
            __value: &V,
            __serializer: __S,
            repr: FlagRepr,
        ) -> ::core::result::Result<__S::Ok, __S::Error>
        where
            V: FlagSet,
            V::Raw: ::serde::Serialize,
            __S: ::serde::Serializer,
        {
            if repr.names(::serde::Serializer::is_human_readable(&__serializer)) {
                return ::serde::Serializer::collect_str(__serializer, &FlagText(*__value));
            }
            return ::serde::Serialize::serialize(&__value.bits(), __serializer);
        }

        /// A value by its names and hexadecimal bits, or its bits,
        /// validated through `try_construct`.
        #[inline(always)]
        pub fn deserialize_flags<'__de, V, __D>(
            __deserializer: __D,
            repr: FlagRepr,
        ) -> ::core::result::Result<V, __D::Error>
        where
            V: FlagSet,
            V::Raw: ::serde::Deserialize<'__de> + ::core::fmt::Display,
            __D: ::serde::Deserializer<'__de>,
        {
            if repr.names(::serde::Deserializer::is_human_readable(&__deserializer)) {
                return ::serde::Deserializer::deserialize_str(
                    __deserializer,
                    FlagsVisitor::<V>(::core::marker::PhantomData),
                );
            }
            return deserialize_raw(__deserializer);
        }

        /// A value's names and bits, as `flags::format` writes them.
        struct FlagText<V>(V);

        impl<V: FlagSet> ::core::fmt::Display for FlagText<V> {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return flags::format::<V::Flag>(self.0.bits(), __formatter);
            }
        }

        /// Reads a flag by name.
        struct FlagVisitor<__F>(::core::marker::PhantomData<__F>);

        impl<'__de, __F: FlagEnum> ::serde::de::Visitor<'__de> for FlagVisitor<__F> {
            type Value = __F;

            #[inline(always)]
            fn expecting(
                &self,
                __formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return __formatter.write_str(#SERDE_FLAG_EXPECTED);
            }

            #[inline(always)]
            fn visit_str<__E>(
                self,
                __value: &::core::primitive::str,
            ) -> ::core::result::Result<__F, __E>
            where
                __E: ::serde::de::Error,
            {
                return match __F::from_name(__value) {
                    ::core::option::Option::Some(__flag) => ::core::result::Result::Ok(__flag),
                    ::core::option::Option::None => {
                        ::core::result::Result::Err(rejected(__F::FAILURE_FLAG_NAME, __value))
                    }
                };
            }
        }

        /// Reads a value by names and hexadecimal bits.
        struct FlagsVisitor<V>(::core::marker::PhantomData<V>);

        impl<'__de, V: FlagSet> ::serde::de::Visitor<'__de> for FlagsVisitor<V> {
            type Value = V;

            #[inline(always)]
            fn expecting(
                &self,
                __formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return __formatter.write_str(
                    #SERDE_FLAGS_EXPECTED,
                );
            }

            #[inline(always)]
            fn visit_str<__E>(
                self,
                __source: &::core::primitive::str,
            ) -> ::core::result::Result<V, __E>
            where
                __E: ::serde::de::Error,
            {
                let __source = __source.trim();
                let __bits = match flags::parse::<V::Flag>(__source) {
                    ::core::result::Result::Ok(__bits) => __bits,
                    ::core::result::Result::Err(_) => {
                        return ::core::result::Result::Err(rejected(V::FAILURE_SYNTAX, __source));
                    }
                };
                return match V::try_construct(__bits) {
                    ::core::result::Result::Ok(__it) => ::core::result::Result::Ok(__it),
                    ::core::result::Result::Err(_) => {
                        ::core::result::Result::Err(rejected(V::FAILURE_VALUE, __source))
                    }
                };
            }
        }
    };
}
