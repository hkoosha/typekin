//! Writes the module `typekin::facet::serde`, for the feature `serde`.
//!
//! Each type has its own small impls of `Serialize` and `Deserialize`. They
//! call the functions in this module, which do the work. The error messages are
//! the same as without the facet crate: the message of the type, and then what
//! was read (ADR 0007).

use proc_macro2::TokenStream;
use testable::testable;

use crate::typ::bitflag::methods::{
    SERDE_FLAG_EXPECTED,
    SERDE_FLAGS_EXPECTED,
    SerdeRepr,
};
use crate::zmachinery::lib::Named as _;
use crate::zmachinery::quote::quote;

/// The whole module. It is the same for stable and nightly Rust.
#[testable]
fn serde_module() -> TokenStream {
    let raw = raw_fns();
    let text = text_fns();
    let flags = flag_fns();
    return quote! {
        /// The bodies of the Serde impls typekin generates under `external`
        /// (feature `serde`). A rejection is the type's message, `: `, and
        /// what was read.
        #[cfg(feature = "serde")]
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

/// The function that writes a text type. Each type reads its text itself,
/// because it checks the text before it takes the `String`.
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

/// The functions for bitflags: as names, or as a number.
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
