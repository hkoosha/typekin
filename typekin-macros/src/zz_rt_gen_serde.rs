//! The runtime's Serde helpers (ADR 0051), feature `serde`: the bodies of
//! the `Serialize` and `Deserialize` impls typekin generates under `rt`.
//! A rejection states the type's static message (`MESSAGES`), then `: `
//! and what was read, as the inline impls do (ADR 0035).

use proc_macro2::TokenStream;
use quote::quote;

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
            #[cfg(feature = "alloc")]
            use super::Text;
            use super::{
                FlagEnum,
                FlagSet,
                HexBytes,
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
        /// `value` as its raw value.
        #[inline]
        pub fn serialize_raw<T, S>(
            value: &T,
            serializer: S,
        ) -> ::core::result::Result<S::Ok, S::Error>
        where
            T: Typekin + ::core::marker::Copy,
            T::Raw: ::serde::Serialize,
            S: ::serde::Serializer,
        {
            return ::serde::Serialize::serialize(&Typekin::raw(*value), serializer);
        }

        /// A raw value, validated through `try_construct`; a rejection is
        /// `MESSAGES.value` and the value.
        #[inline]
        pub fn deserialize_raw<'de, T, D>(
            deserializer: D,
        ) -> ::core::result::Result<T, D::Error>
        where
            T: Typekin,
            T::Raw: ::serde::Deserialize<'de>
                + ::core::marker::Copy
                + ::core::fmt::Display,
            D: ::serde::Deserializer<'de>,
        {
            let value = <T::Raw as ::serde::Deserialize<'de>>::deserialize(deserializer)?;
            return match T::try_construct(value) {
                ::core::result::Result::Ok(it) => ::core::result::Result::Ok(it),
                ::core::result::Result::Err(_) => ::core::result::Result::Err(
                    <D::Error as ::serde::de::Error>::custom(::core::format_args!(
                        "{}: {}",
                        T::MESSAGES.value,
                        value,
                    )),
                ),
            };
        }

        /// A duration as its count.
        #[inline]
        pub fn serialize_count<T, S>(
            value: &T,
            serializer: S,
        ) -> ::core::result::Result<S::Ok, S::Error>
        where
            T: UnitDuration + ::core::marker::Copy,
            S: ::serde::Serializer,
        {
            return ::serde::Serializer::serialize_u64(serializer, UnitDuration::count(*value));
        }

        /// A count, validated through `try_from_count`; a rejection is
        /// `MESSAGES.value` and the count.
        #[inline]
        pub fn deserialize_count<'de, T, D>(
            deserializer: D,
        ) -> ::core::result::Result<T, D::Error>
        where
            T: UnitDuration,
            D: ::serde::Deserializer<'de>,
        {
            let count = <u64 as ::serde::Deserialize<'de>>::deserialize(deserializer)?;
            return match T::try_from_count(count) {
                ::core::result::Result::Ok(it) => ::core::result::Result::Ok(it),
                ::core::result::Result::Err(_) => ::core::result::Result::Err(
                    <D::Error as ::serde::de::Error>::custom(::core::format_args!(
                        "{}: {}",
                        T::MESSAGES.value,
                        count,
                    )),
                ),
            };
        }
    };
}

/// A text as `str` (feature `alloc`). Reading stays in the text's own
/// impl, which validates before it gives the `String` away.
fn text_fns() -> TokenStream {
    return quote! {
        /// `value` as `str`.
        #[cfg(feature = "alloc")]
        #[inline]
        pub fn serialize_text<T, S>(
            value: &T,
            serializer: S,
        ) -> ::core::result::Result<S::Ok, S::Error>
        where
            T: Text,
            S: ::serde::Serializer,
        {
            return ::serde::Serializer::serialize_str(serializer, Text::as_str(value));
        }
    };
}

/// Bytes as hex text in human-readable formats, the array's own form (a
/// tuple of `N` bytes, or a byte string read) otherwise.
fn hex_fns() -> TokenStream {
    return quote! {
        /// `value` as its hex digits, or a tuple of its bytes.
        #[inline]
        pub fn serialize_hex<const N: usize, T, S>(
            value: &T,
            serializer: S,
        ) -> ::core::result::Result<S::Ok, S::Error>
        where
            T: HexBytes<N> + ::core::marker::Copy,
            S: ::serde::Serializer,
        {
            let bytes = Typekin::raw(*value);
            if ::serde::Serializer::is_human_readable(&serializer) {
                let text = T::encode(&bytes);
                return match ::core::str::from_utf8(text.as_ref()) {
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
            let mut tuple = ::serde::Serializer::serialize_tuple(serializer, N)?;
            for byte in &bytes {
                ::serde::ser::SerializeTuple::serialize_element(&mut tuple, byte)?;
            }
            return ::serde::ser::SerializeTuple::end(tuple);
        }

        /// Hex digits of either case, or `N` bytes, validated through
        /// `try_construct`.
        #[inline]
        pub fn deserialize_hex<'de, const N: usize, T, D>(
            deserializer: D,
        ) -> ::core::result::Result<T, D::Error>
        where
            T: HexBytes<N>,
            D: ::serde::Deserializer<'de>,
        {
            if ::serde::Deserializer::is_human_readable(&deserializer) {
                return ::serde::Deserializer::deserialize_str(
                    deserializer,
                    HexVisitor::<N, T>(::core::marker::PhantomData),
                );
            }
            return ::serde::Deserializer::deserialize_tuple(
                deserializer,
                N,
                BytesVisitor::<N, T>(::core::marker::PhantomData),
            );
        }

        /// Reads the hex text, either case.
        struct HexVisitor<const N: usize, T>(::core::marker::PhantomData<T>);

        impl<'de, const N: usize, T: HexBytes<N>> ::serde::de::Visitor<'de> for HexVisitor<N, T> {
            type Value = T;

            fn expecting(
                &self,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return formatter.write_fmt(::core::format_args!("{} hex digits", 2 * N));
            }

            fn visit_str<E>(
                self,
                text: &str,
            ) -> ::core::result::Result<T, E>
            where
                E: ::serde::de::Error,
            {
                let bytes = match T::decode(text) {
                    ::core::result::Result::Ok(bytes) => bytes,
                    ::core::result::Result::Err(hex::Rejection::Length(count)) => {
                        return ::core::result::Result::Err(E::custom(::core::format_args!(
                            "{}: {}",
                            T::MESSAGES.syntax,
                            count,
                        )));
                    }
                    ::core::result::Result::Err(hex::Rejection::Digit(character)) => {
                        return ::core::result::Result::Err(E::custom(::core::format_args!(
                            "{}: {}",
                            T::MESSAGES.hex_digit,
                            character,
                        )));
                    }
                };
                return match T::try_construct(bytes) {
                    ::core::result::Result::Ok(it) => ::core::result::Result::Ok(it),
                    ::core::result::Result::Err(_) => ::core::result::Result::Err(
                        E::custom(::core::format_args!(
                            "{}: {}",
                            T::MESSAGES.value,
                            text,
                        )),
                    ),
                };
            }
        }

        /// Reads `N` bytes: a tuple, as `[u8; N]` writes itself, or a byte
        /// string.
        struct BytesVisitor<const N: usize, T>(::core::marker::PhantomData<T>);

        impl<'de, const N: usize, T: HexBytes<N>> ::serde::de::Visitor<'de> for BytesVisitor<N, T> {
            type Value = T;

            fn expecting(
                &self,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return formatter.write_fmt(::core::format_args!("{} bytes", N));
            }

            fn visit_seq<A>(
                self,
                mut sequence: A,
            ) -> ::core::result::Result<T, A::Error>
            where
                A: ::serde::de::SeqAccess<'de>,
            {
                let mut bytes = [0u8; N];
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
            }

            fn visit_bytes<E>(
                self,
                value: &[u8],
            ) -> ::core::result::Result<T, E>
            where
                E: ::serde::de::Error,
            {
                return match <[u8; N] as ::core::convert::TryFrom<&[u8]>>::try_from(value) {
                    ::core::result::Result::Ok(bytes) => admit(bytes),
                    ::core::result::Result::Err(_) => ::core::result::Result::Err(
                        E::invalid_length(value.len(), &self),
                    ),
                };
            }
        }

        /// Validates bytes read without text; a rejection appends them as
        /// hex.
        #[inline]
        fn admit<const N: usize, T, E>(bytes: [u8; N]) -> ::core::result::Result<T, E>
        where
            T: HexBytes<N>,
            E: ::serde::de::Error,
        {
            return match T::try_construct(bytes) {
                ::core::result::Result::Ok(it) => ::core::result::Result::Ok(it),
                ::core::result::Result::Err(_) => ::core::result::Result::Err(
                    E::custom(::core::format_args!(
                        "{}: {}",
                        T::MESSAGES.value,
                        hex::HexText(T::encode(&bytes)),
                    )),
                ),
            };
        }
    };
}

/// A bitflag enum by name or raw value, and a value by its names and
/// hexadecimal bits or its bits.
fn flag_fns() -> TokenStream {
    let int = quote! { crate::num::Int };
    let raw = quote! { <F::Value as Typekin>::Raw };
    return quote! {
        /// How a bitflag reads and writes itself: names in human-readable
        /// formats and the raw value otherwise (`serde`,
        /// `serde_with_auto`), always names (`serde_with_name`), or always
        /// the raw value (`serde_with_value`).
        #[derive(
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::fmt::Debug,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
        )]
        pub enum FlagRepr {
            Auto,
            Name,
            Value,
        }

        impl FlagRepr {
            /// Whether to use names, in a format that is `human_readable`
            /// or not.
            #[must_use]
            #[inline]
            pub const fn names(self, human_readable: bool) -> bool {
                return match self {
                    Self::Auto => human_readable,
                    Self::Name => true,
                    Self::Value => false,
                };
            }
        }

        /// A flag as its name or its raw value.
        #[inline]
        pub fn serialize_flag<F, S>(
            flag: &F,
            serializer: S,
            repr: FlagRepr,
        ) -> ::core::result::Result<S::Ok, S::Error>
        where
            F: FlagEnum,
            #raw: ::serde::Serialize,
            S: ::serde::Serializer,
        {
            if repr.names(::serde::Serializer::is_human_readable(&serializer)) {
                return ::serde::Serializer::serialize_str(serializer, flag.name());
            }
            return ::serde::Serialize::serialize(&flag.raw(), serializer);
        }

        /// A flag by its name, or a raw value that is a flag's.
        #[inline]
        pub fn deserialize_flag<'de, F, D>(
            deserializer: D,
            repr: FlagRepr,
        ) -> ::core::result::Result<F, D::Error>
        where
            F: FlagEnum,
            #raw: ::serde::Deserialize<'de> + ::core::fmt::Display,
            D: ::serde::Deserializer<'de>,
        {
            if repr.names(::serde::Deserializer::is_human_readable(&deserializer)) {
                return ::serde::Deserializer::deserialize_str(
                    deserializer,
                    FlagVisitor::<F>(::core::marker::PhantomData),
                );
            }
            let bits = <#raw as ::serde::Deserialize<'de>>::deserialize(deserializer)?;
            for flag in F::items() {
                if #int::is_zero(#int::bit_xor(flag.raw(), bits)) {
                    return ::core::result::Result::Ok(*flag);
                }
            }
            return ::core::result::Result::Err(<D::Error as ::serde::de::Error>::custom(
                ::core::format_args!("raw value is not a declared flag: {}", bits),
            ));
        }

        /// A value as its names and hexadecimal bits, or its bits.
        #[inline]
        pub fn serialize_flags<V, S>(
            value: &V,
            serializer: S,
            repr: FlagRepr,
        ) -> ::core::result::Result<S::Ok, S::Error>
        where
            V: FlagSet,
            V::Raw: ::serde::Serialize,
            S: ::serde::Serializer,
        {
            if repr.names(::serde::Serializer::is_human_readable(&serializer)) {
                return ::serde::Serializer::collect_str(serializer, &FlagText(*value));
            }
            return ::serde::Serialize::serialize(&value.bits(), serializer);
        }

        /// A value by its names and hexadecimal bits, or its bits,
        /// validated through `try_construct`.
        #[inline]
        pub fn deserialize_flags<'de, V, D>(
            deserializer: D,
            repr: FlagRepr,
        ) -> ::core::result::Result<V, D::Error>
        where
            V: FlagSet,
            V::Raw: ::serde::Deserialize<'de> + ::core::fmt::Display,
            D: ::serde::Deserializer<'de>,
        {
            if repr.names(::serde::Deserializer::is_human_readable(&deserializer)) {
                return ::serde::Deserializer::deserialize_str(
                    deserializer,
                    FlagsVisitor::<V>(::core::marker::PhantomData),
                );
            }
            return deserialize_raw(deserializer);
        }

        /// A value's names and bits, as `flags::format` writes them.
        struct FlagText<V>(V);

        impl<V: FlagSet> ::core::fmt::Display for FlagText<V> {
            fn fmt(
                &self,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return flags::format::<V::Flag>(self.0.bits(), formatter);
            }
        }

        /// Reads a flag by name.
        struct FlagVisitor<F>(::core::marker::PhantomData<F>);

        impl<'de, F: FlagEnum> ::serde::de::Visitor<'de> for FlagVisitor<F> {
            type Value = F;

            fn expecting(
                &self,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return formatter.write_str("a declared flag name");
            }

            fn visit_str<E>(
                self,
                value: &str,
            ) -> ::core::result::Result<F, E>
            where
                E: ::serde::de::Error,
            {
                return match F::from_name(value) {
                    ::core::option::Option::Some(flag) => ::core::result::Result::Ok(flag),
                    ::core::option::Option::None => ::core::result::Result::Err(E::custom(
                        ::core::format_args!("unknown flag name: {}", value),
                    )),
                };
            }
        }

        /// Reads a value by names and hexadecimal bits.
        struct FlagsVisitor<V>(::core::marker::PhantomData<V>);

        impl<'de, V: FlagSet> ::serde::de::Visitor<'de> for FlagsVisitor<V> {
            type Value = V;

            fn expecting(
                &self,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return formatter.write_str(
                    "a string of flag names and hexadecimal bits separated by |",
                );
            }

            fn visit_str<E>(
                self,
                source: &str,
            ) -> ::core::result::Result<V, E>
            where
                E: ::serde::de::Error,
            {
                let source = source.trim();
                let bits = match flags::parse::<V::Flag>(source) {
                    ::core::result::Result::Ok(bits) => bits,
                    ::core::result::Result::Err(rejection) => {
                        return ::core::result::Result::Err(E::custom(::core::format_args!(
                            "{}: {}",
                            rejection.message(),
                            source,
                        )));
                    }
                };
                return match V::try_construct(bits) {
                    ::core::result::Result::Ok(it) => ::core::result::Result::Ok(it),
                    ::core::result::Result::Err(_) => ::core::result::Result::Err(
                        E::custom(::core::format_args!(
                            "{}: {}",
                            V::MESSAGES.value,
                            source,
                        )),
                    ),
                };
            }
        }
    };
}
