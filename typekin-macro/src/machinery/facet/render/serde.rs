//! Writes the module `typekin::facet::serde`, for the feature `facet_serde`.
//!
//! Each type has its own small impls of `Serialize` and `Deserialize`. They
//! call the functions in this module, which do the work. An error message is the
//! message of the type, and then what was read (ADR 0007).

use proc_macro2::TokenStream;
use quote::quote;
use testable::testable;

use crate::machinery::lib::Named as _;
use crate::typ::bitflag::methods::SerdeRepr;

/// What Serde says it expects for a flag.
const SERDE_FLAG_EXPECTED: &str = "a declared flag name";
/// What Serde says it expects for a set.
const SERDE_FLAGS_EXPECTED: &str =
    "a string of flag names and hexadecimal bits separated by |";

/// The whole module. It is the same for stable and nightly Rust.
#[testable]
fn serde_module() -> TokenStream {
    let raw = raw_fns();
    let text = text_fns();
    let flags = flag_fns();
    return quote! {
        /// The bodies of the Serde impls typekin generates (feature `facet_serde`). A rejection is the type's message, `: `, and
        /// what was read.
        #[cfg(feature = "facet_serde")]
        pub mod serde {
            use super::{
                FlagEnum,
                FlagSet,
                Text,
                Typekin,
                flags,
            };

            #raw

            #text

            #flags
        }
    };
}

/// The functions for numbers. They are read and written like the primitive.
fn raw_fns() -> TokenStream {
    return quote! {
        /// `value` as its raw value.
        #[inline(always)]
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
        /// `FAILURE_VALUE` and the value.
        #[inline(always)]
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
                ::core::result::Result::Err(_) => {
                    ::core::result::Result::Err(rejected(T::FAILURE_VALUE, value))
                }
            };
        }

        /// A rejection (ADR 0007): the static `message`, then `: ` and the
        /// `context` read.
        #[inline(always)]
        fn rejected<E>(
            message: &::core::primitive::str,
            context: impl ::core::fmt::Display,
        ) -> E
        where
            E: ::serde::de::Error,
        {
            return E::custom(::core::format_args!("{}: {}", message, context));
        }
    };
}

/// The function that writes a text type. Each type reads its text itself,
/// because it checks the text before it takes the `String`.
fn text_fns() -> TokenStream {
    return quote! {
        /// `value` as `str`.
        #[inline(always)]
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

/// The functions for bitflags: as names, or as a number.
fn flag_fns() -> TokenStream {
    let int = quote! { crate::facet::num::Int };
    let raw = quote! { <F::Value as Typekin>::Raw };
    let variants = SerdeRepr::items()
        .map(SerdeRepr::variant)
        .collect::<Vec<_>>();
    let names = SerdeRepr::items().map(|it| {
        let variant = it.variant();
        let names = it.names(quote! { human_readable });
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
            pub const fn names(self, human_readable: ::core::primitive::bool) -> ::core::primitive::bool {
                return match self {
                    #(#names)*
                };
            }
        }

        /// A flag as its name or its raw value.
        #[inline(always)]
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
        #[inline(always)]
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
            return ::core::result::Result::Err(rejected(F::FAILURE_FLAG_VALUE, bits));
        }

        /// A value as its names and hexadecimal bits, or its bits.
        #[inline(always)]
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
        #[inline(always)]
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
            #[inline(always)]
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

            #[inline(always)]
            fn expecting(
                &self,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return formatter.write_str(#SERDE_FLAG_EXPECTED);
            }

            #[inline(always)]
            fn visit_str<E>(
                self,
                value: &::core::primitive::str,
            ) -> ::core::result::Result<F, E>
            where
                E: ::serde::de::Error,
            {
                return match F::from_name(value) {
                    ::core::option::Option::Some(flag) => ::core::result::Result::Ok(flag),
                    ::core::option::Option::None => {
                        ::core::result::Result::Err(rejected(F::FAILURE_FLAG_NAME, value))
                    }
                };
            }
        }

        /// Reads a value by names and hexadecimal bits.
        struct FlagsVisitor<V>(::core::marker::PhantomData<V>);

        impl<'de, V: FlagSet> ::serde::de::Visitor<'de> for FlagsVisitor<V> {
            type Value = V;

            #[inline(always)]
            fn expecting(
                &self,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                return formatter.write_str(
                    #SERDE_FLAGS_EXPECTED,
                );
            }

            #[inline(always)]
            fn visit_str<E>(
                self,
                source: &::core::primitive::str,
            ) -> ::core::result::Result<V, E>
            where
                E: ::serde::de::Error,
            {
                let bits = match flags::parse::<V::Flag>(source) {
                    ::core::result::Result::Ok(bits) => bits,
                    ::core::result::Result::Err(_) => {
                        return ::core::result::Result::Err(rejected(V::FAILURE_SYNTAX, source));
                    }
                };
                return match V::try_construct(bits) {
                    ::core::result::Result::Ok(it) => ::core::result::Result::Ok(it),
                    ::core::result::Result::Err(_) => {
                        ::core::result::Result::Err(rejected(V::FAILURE_VALUE, source))
                    }
                };
            }
        }
    };
}
