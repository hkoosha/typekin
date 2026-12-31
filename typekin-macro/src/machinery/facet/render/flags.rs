//! Writes the traits for bitflags in the facet crate.
//!
//! - `FlagEnum` is for the enum: `Perm::Read`.
//! - `FlagSet` is for its values: `Perm::Read | Perm::Write`.
//! - The module `flags` reads and writes them as text, and has the iterators.
//!
//! Some methods can't be `const`, such as those that return an iterator. They
//! are in traits of their own, for example `FlagSetNonConst`.
//!
//! The code of the methods comes from `bitflag::methods`, which is also used
//! without the facet crate.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use testable::testable;

use crate::machinery::facet::render::traits::{
    Variant,
    doc,
};
use crate::machinery::facet::render::wrap::built_ok;
use crate::machinery::lib::Named as _;
use crate::machinery::quote::quote;
use crate::typ::bitflag::methods::{
    self,
    BitOps,
    ENUM_FAILURES,
    EnumSite,
    FlagMethods,
    FlagSite,
    IterKind,
    ParseFailure,
};

/// The path of the trait `Int` for primitives.
fn int() -> TokenStream {
    return quote! { crate::num::Int };
}

/// The traits for the enum.
fn flag_enum(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let set = variant.bound(quote! { FlagSet<Flag = Self> });
    let raw = quote! { <Self::Value as Typekin>::Raw };
    let drops = variant.nightly().then(|| {
        return quote! {
            where
                Self::Value: [const] ::core::marker::Destruct,
                <Self::Value as Typekin>::Error: [const] ::core::marker::Destruct,
                <Self::Value as Typekin>::Raw: [const] crate::num::Int,
        };
    });
    let trait_doc =
        doc("A bitflag enum: its variants, their names and bits, and \
        the set of flags it builds, `Value`.");
    let non_const_doc =
        doc("The iterators over a bitflag enum's variants and values.");
    let site = EnumSite {
        visibility: None,
        konst: None,
        track_caller: Some(quote! { #[track_caller] }),
        track_rejecting: Some(quote! { #[track_caller] }),
        docs: true,
        value: quote! { <Self::Value as FlagSet> },
        output: quote! { Self::Value },
        raw: raw.clone(),
        all: quote! { return <Self::Value as FlagSet>::all(); },
        all_unknown: quote! { <Self::Value as FlagSet>::all_unknown() },
    };
    let (all, inserted, delegates) =
        (site.all(), site.inserted(), site.delegates());
    let failures = ENUM_FAILURES.iter().map(|it| {
        let name = format_ident!("{}", it.name);
        let doc = doc(it.doc);
        return quote! {
            #doc
            const #name: &'static ::core::primitive::str;
        };
    });
    return quote! {
        #trait_doc
        pub #konst trait FlagEnum: ::core::marker::Copy + 'static
        #drops
        {
            /// The set of flags, the bitflag's value type.
            type Value: #set;

            /// The variants, in declaration order.
            fn items() -> &'static [Self];

            /// The variant's name.
            fn name(self) -> &'static ::core::primitive::str;

            /// The variant of this name.
            fn from_name(__name: &::core::primitive::str) -> ::core::option::Option<Self>;

            /// The variant's bits.
            fn raw(self) -> #raw;

            #(#failures)*

            /// The variant as a set of flags.
            #[must_use]
            #[inline(always)]
            #[track_caller]
            fn into_value(self) -> Self::Value {
                return <Self::Value as FlagSet>::from_bits_retain(self.raw());
            }

            #all

            #inserted

            #delegates
        }

        #non_const_doc
        pub trait FlagEnumNonConst: FlagEnum {
            /// The variants, in declaration order.
            #[inline(always)]
            fn iter() -> impl ::core::iter::Iterator<Item = Self> {
                return flags::IterItems {
                    index: 0,
                    flag: ::core::marker::PhantomData,
                };
            }

            /// The values of the variants `all()` holds, as `FlagSet::iter`
            /// yields them.
            #[inline(always)]
            fn iter_values() -> impl ::core::iter::Iterator<Item = Self::Value> {
                return flags::IterValues::<Self::Value> {
                    source: <Self::Value as FlagSet>::ALL,
                    remaining: <Self::Value as FlagSet>::ALL,
                    index: 0,
                };
            }

            /// The name and value of each variant.
            #[inline(always)]
            fn iter_defined_names(
            ) -> impl ::core::iter::Iterator<Item = (&'static ::core::primitive::str, Self::Value)> {
                return <Self as FlagEnumNonConst>::iter()
                    .map(|__flag| (__flag.name(), __flag.into_value()));
            }
        }
    };
}

/// The traits for the values.
fn flag_set(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let raw = variant.bound(int());
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let flag = variant.bound(quote! { FlagEnum<Value = Self> });
    let drops = variant.nightly().then(|| {
        return quote! {
            where
                Self: [const] ::core::marker::Destruct,
                Self::Error: [const] ::core::marker::Destruct,
        };
    });
    let int = int();
    let site = FlagSite {
        visibility: None,
        konst: None,
        konst_conversion: None,
        konst_iterator: None,
        track_caller: Some(quote! { #[track_caller] }),
        track_rejecting: Some(quote! { #[track_caller] }),
        raw: quote! { Self::Raw },
        flag: quote! { Self::Flag },
        bits: quote! { Typekin::raw(self) },
        from_bits: quote! {
            match Self::try_construct(__bits) {
                ::core::result::Result::Ok(__it) => __it,
                ::core::result::Result::Err(_) => crate::fail(Self::FAILURE_VALUE),
            }
        },
        try_from_bits: built_ok(quote! { __bits }),
        known: quote! { Self::ALL },
        zero: quote! { <Self::Raw as #int>::ZERO },
        iter_flags: quote! { flags::IterFlags::<Self> },
        iter_values: quote! { flags::IterValues::<Self> },
        items: quote! {
            flags::IterItems::<Self::Flag> {
                index: 0,
                flag: ::core::marker::PhantomData,
            }
        },
        ops: BitOps { int: Some(int) },
    };
    let mut non_const = TokenStream::new();
    let set = site.methods(FlagMethods::Facet(&mut non_const));
    let trait_doc =
        doc("A bitflag's value type: a set of flags of `Flag`, with \
        unknown bits, validated through `try_construct`.");
    let non_const_doc = doc("The iterators over a bitflag value's flags and \
        names, and `contains`.");
    return quote! {
        #trait_doc
        pub #konst trait FlagSet: #typekin + ::core::marker::Copy
        #drops
        {
            /// The flag enum.
            type Flag: #flag;

            /// The bits of every variant.
            const ALL: Self::Raw;

            #set
        }

        #non_const_doc
        pub trait FlagSetNonConst: FlagSet {
            #non_const
        }
    };
}

/// The enum `Rejection`: why a text is not a valid value.
fn rejection() -> TokenStream {
    let variants = ParseFailure::items().map(|it| it.variant());
    let arms = ParseFailure::items().map(|it| {
        let variant = it.variant();
        let message = it.name();
        return quote! { Self::#variant => #message, };
    });
    return quote! {
        /// Why a text is not flag names and hexadecimal bits.
        #[derive(
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::fmt::Debug,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
        )]
        pub enum Rejection {
            #(#variants,)*
        }

        impl Rejection {
            /// What failed.
            #[must_use]
            #[inline]
            pub const fn message(self) -> &'static ::core::primitive::str {
                return match self {
                    #(#arms)*
                };
            }
        }
    };
}

/// An iterator: a struct and its impl. `generics` is its type parameter with
/// its bound.
fn iterator(
    kind: IterKind,
    name: &str,
    fields: TokenStream,
    generics: TokenStream,
    item: TokenStream,
    flag: TokenStream,
) -> TokenStream {
    let name = format_ident!("{name}");
    let int = int();
    let ops = BitOps {
        int: Some(int.clone()),
    };
    let fns = methods::iter_fns(
        kind,
        &flag,
        &quote! { <__T::Raw as #int>::ZERO },
        &ops,
        &quote! { __T::try_construct },
    );
    return quote! {
        pub struct #name<#generics> {
            #fields
        }

        impl<#generics> ::core::iter::Iterator for #name<__T> {
            type Item = #item;

            #fns
        }
    };
}

/// The module `flags`.
fn flags_module() -> TokenStream {
    let int = int();
    let ops = BitOps {
        int: Some(int.clone()),
    };
    let raw = quote! { <__F::Value as Typekin>::Raw };
    let format = methods::format_body(
        &quote! { __F },
        &quote! { __bits },
        &ops,
        |remaining| quote! { #int::unsigned_bits(#remaining) },
    );
    let parse = methods::parse_body(
        &quote! { __F },
        &raw,
        &quote! { <#raw as #int>::ZERO },
        &ops,
        |it| {
            let variant = it.variant();
            return quote! { Rejection::#variant };
        },
        |hex, invalid| {
            return quote! {
                match <#raw as #int>::from_hex_bits(#hex) {
                    ::core::option::Option::Some(__value) => __value,
                    ::core::option::Option::None => {
                        return ::core::result::Result::Err(#invalid);
                    }
                }
            };
        },
    );
    let rejection = rejection();
    let items = iterator(
        IterKind::Items,
        "IterItems",
        quote! {
            pub(super) index: ::core::primitive::usize,
            pub(super) flag: ::core::marker::PhantomData<__T>,
        },
        quote! { __T: FlagEnum },
        quote! { __T },
        quote! { __T },
    );
    let value_fields = quote! {
        pub(super) source: __T::Raw,
        pub(super) remaining: __T::Raw,
        pub(super) index: ::core::primitive::usize,
    };
    let flags = iterator(
        IterKind::Flags,
        "IterFlags",
        value_fields.clone(),
        quote! { __T: FlagSet },
        quote! { __T::Flag },
        quote! { __T::Flag },
    );
    let values = iterator(
        IterKind::Values,
        "IterValues",
        value_fields,
        quote! { __T: FlagSet },
        quote! { __T },
        quote! { __T::Flag },
    );
    return quote! {
        /// The text grammar of bitflag values, names and hexadecimal bits
        /// joined by ` | `, and the iterators of [`FlagEnum`] and
        /// [`FlagSet`].
        pub mod flags {
            use super::{
                FlagEnum,
                FlagSet,
                Typekin,
            };

            #rejection

            /// The names of the variants of `F` that `__bits` hold, joined by
            /// ` | `, then the remaining bits in hexadecimal. A variant is
            /// named while `__bits` hold all of it and the bits not named yet
            /// some of it, as in `bitflags`: a zero variant never, one that
            /// only repeats named variants not.
            // A loop over every variant, so `#[inline]`, not `always`: the
            // optimizer decides.
            #[inline]
            pub fn format<__F: FlagEnum>(
                __bits: #raw,
                __formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                #format
            }

            /// The bits of `__source`, names of the variants of `F` and
            /// hexadecimal bits separated by ` | `, without any other spaces.
            // A loop over every name, so `#[inline]`, not `always`: the
            // optimizer decides.
            #[inline]
            pub fn parse<__F: FlagEnum>(
                __source: &::core::primitive::str,
            ) -> ::core::result::Result<#raw, Rejection> {
                #parse

                return ::core::result::Result::Ok(__bits);
            }

            /// The variants of a flag enum.
            #items

            /// The variants a value holds, named as `format` names them.
            #flags

            /// The variants a value holds, named as `format` names them,
            /// then its remaining bits.
            #values
        }
    };
}

/// Everything in this file, and the names of the traits for the prelude.
#[testable]
fn flag_traits(variant: Variant) -> (TokenStream, Vec<Ident>) {
    let flag_enum = flag_enum(variant);
    let flag_set = flag_set(variant);
    let flags = flags_module();
    let names = [
        "FlagEnum",
        "FlagEnumNonConst",
        "FlagSet",
        "FlagSetNonConst",
    ]
    .map(|it| format_ident!("{it}"))
    .to_vec();
    let tokens = quote! {
        #flag_enum

        #flag_set

        #flags
    };
    return (tokens, names);
}
