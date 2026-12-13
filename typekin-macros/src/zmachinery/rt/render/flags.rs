//! The runtime's bitflag traits (ADR 0038): `FlagEnum` and
//! `FlagEnumNonConst` for the enum, `FlagSet` and `FlagSetNonConst` for the
//! value type, and the module `flags` with the text grammar and the
//! iterators. Their bodies are the bitflag method table's
//! (`zz_methods_bitflag`) runtime instance.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;

use crate::zmachinery::rt::render::traits::{
    Variant,
    doc,
};
use crate::zmachinery::zz_lib::Named as _;
use crate::zmachinery::zz_methods_bitflag::{
    self,
    BitOps,
    ENUM_FAILURES,
    EnumSite,
    FlagSite,
    FlagTrait,
    IterKind,
    ParseFailure,
};
use crate::zmachinery::zz_quote::quote;

/// The primitive layer's `Int`, which the generic bodies call.
fn int() -> TokenStream {
    return quote! { crate::num::Int };
}

/// `FlagEnum`: the variants, their names and bits, and the messages of
/// their Serde failures; the rest builds values of `Value`.
/// `FlagEnumNonConst`: the iterators.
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

/// `FlagSet`: the set algebra over the value type's bits, built through
/// `try_construct`; `FlagSetNonConst`: its iterators and `contains`.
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
        raw: quote! { Self::Raw },
        flag: quote! { Self::Flag },
        bits: quote! { Typekin::raw(self) },
        from_bits: quote! {
            match Self::try_construct(__bits) {
                ::core::result::Result::Ok(__it) => __it,
                ::core::result::Result::Err(_) => crate::fail(Self::FAILURE_VALUE),
            }
        },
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
    let methods = site.methods();
    let of = |holder: FlagTrait| {
        return methods
            .iter()
            .filter(move |it| it.holder == holder)
            .map(|it| it.tokens.clone())
            .collect::<TokenStream>();
    };
    let (set, non_const) = (of(FlagTrait::Set), of(FlagTrait::SetNonConst));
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
        pub trait FlagSetNonConst: FlagSet + ::core::cmp::PartialEq {
            #non_const
        }
    };
}

/// `Rejection`: why a text is not flag names and bits, with the messages
/// the inline grammar reports.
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

/// An iterator struct of `flags` and its `Iterator` impl; `generics`
/// bound `T` on both.
fn iterator(
    kind: IterKind,
    name: &Ident,
    fields: TokenStream,
    generics: TokenStream,
    item: TokenStream,
    flag: TokenStream,
) -> TokenStream {
    let int = int();
    let ops = BitOps {
        int: Some(int.clone()),
    };
    let track_caller = quote! { #[track_caller] };
    let fns = zz_methods_bitflag::iter_fns(
        kind,
        &flag,
        &quote! { <__T::Raw as #int>::ZERO },
        &ops,
        Some(&track_caller),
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

/// `flags`: the text grammar (`format`, `parse`, `Rejection`) and the
/// iterators the traits return.
fn flags_module() -> TokenStream {
    let int = int();
    let ops = BitOps {
        int: Some(int.clone()),
    };
    let raw = quote! { <__F::Value as Typekin>::Raw };
    let format = zz_methods_bitflag::format_body(
        &quote! { __F },
        &quote! { __bits },
        &ops,
        |remaining| quote! { #int::unsigned_bits(#remaining) },
    );
    let parse = zz_methods_bitflag::parse_body(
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
    let [
        items,
        flags,
        values,
    ] = [
        "IterItems",
        "IterFlags",
        "IterValues",
    ]
    .map(|it| format_ident!("{it}"));
    let items = iterator(
        IterKind::Items,
        &items,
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
        &flags,
        value_fields.clone(),
        quote! { __T: FlagSet },
        quote! { __T::Flag },
        quote! { __T::Flag },
    );
    let values = iterator(
        IterKind::Values,
        &values,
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
            /// hexadecimal bits separated by `|`.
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

/// The bitflag traits and `flags`, and the names the prelude re-exports.
pub(crate) fn flag_traits(variant: Variant) -> (TokenStream, Vec<Ident>) {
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
