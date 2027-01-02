//! Writes the traits for bitflags in the facet module.
//!
//! - `FlagEnum` is for the enum: `Perm::Read`.
//! - `FlagSet` is for its values: `Perm::Read | Perm::Write`.
//! - The module `flags` reads and writes them as text, and has the iterators.
//!
//! Some methods can't be `const`, such as those that return an iterator. They
//! are in traits of their own, for example `FlagSetNonConst`.
//!
//! The code of the methods that can be `const` comes from `bitflag::methods`,
//! because on stable the types have them too.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use testable::testable;

use crate::machinery::facet::render::traits::{
    Variant,
    doc,
};
use crate::machinery::facet::render::wrap::built_ok;
use crate::machinery::lib::{
    Named,
    assert_in_order,
};
use crate::typ::bitflag::methods::{
    BitOps,
    ENUM_FAILURES,
    EnumSite,
    FlagSite,
};

/// The path of the trait `Int` for primitives.
fn int() -> TokenStream {
    return quote! { crate::facet::num::Int };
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
                <Self::Value as Typekin>::Raw: [const] crate::facet::num::Int,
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
            fn from_name(name: &::core::primitive::str) -> ::core::option::Option<Self>;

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
                    .map(|flag| (flag.name(), flag.into_value()));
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
        track_caller: Some(quote! { #[track_caller] }),
        track_rejecting: Some(quote! { #[track_caller] }),
        raw: quote! { Self::Raw },
        flag: quote! { Self::Flag },
        bits: quote! { Typekin::raw(self) },
        from_bits: quote! {
            match Self::try_construct(bits) {
                ::core::result::Result::Ok(it) => it,
                ::core::result::Result::Err(_) => crate::facet::fail(Self::FAILURE_VALUE),
            }
        },
        try_from_bits: built_ok(quote! { bits }),
        known: quote! { Self::ALL },
        zero: quote! { <Self::Raw as #int>::ZERO },
        ops: BitOps {
            int: Some(int.clone()),
        },
    };
    let set = site.methods();
    let items = quote! {
        flags::IterItems::<Self::Flag> {
            index: 0,
            flag: ::core::marker::PhantomData,
        }
    };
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

            #[must_use]
            #[inline(always)]
            #[track_caller]
            fn from_name(
                name: &::core::primitive::str,
            ) -> ::core::option::Option<Self> {
                return match Self::Flag::from_name(name) {
                    ::core::option::Option::Some(flag) => {
                        ::core::option::Option::Some(flag.into_value())
                    }
                    ::core::option::Option::None => ::core::option::Option::None,
                };
            }
        }

        #non_const_doc
        pub trait FlagSetNonConst: FlagSet {
            #[inline(always)]
            fn iter_known_flags(
                self,
            ) -> impl ::core::iter::Iterator<Item = Self::Flag> {
                return flags::IterFlags::<Self> {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }

            #[inline(always)]
            fn iter(
                self,
            ) -> impl ::core::iter::Iterator<Item = Self> {
                return flags::IterValues::<Self> {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }

            #[inline(always)]
            fn iter_names(
                self,
            ) -> impl ::core::iter::Iterator<Item = (&'static ::core::primitive::str, Self)> {
                return self
                    .iter_known_flags()
                    .map(|flag| (flag.name(), flag.into_value()));
            }

            #[inline(always)]
            fn iter_defined_names(
            ) -> impl ::core::iter::Iterator<Item = (&'static ::core::primitive::str, Self)> {
                return #items.map(|flag| (flag.name(), flag.into_value()));
            }

            #[inline(always)]
            fn iter_equal_names(
                self,
            ) -> impl ::core::iter::Iterator<Item = &'static ::core::primitive::str> {
                return #items
                    .filter(move |flag| {
                        return #int::is_zero(#int::bit_xor(flag.raw(), self.bits()));
                    })
                    .map(|flag| flag.name());
            }

            #[must_use]
            #[inline(always)]
            #[track_caller]
            fn contains<T>(self, that: T) -> ::core::primitive::bool
            where
                T: ::core::convert::Into<Self>,
            {
                return self.contains_all(that.into());
            }
        }
    };
}

/// Whether a flag is part of a set, and the code that marks its bits as done.
/// It works like in the crate `bitflags`: all bits of the flag must be there,
/// and at least one of them must be new. So a flag that is 0 is never listed,
/// and `AB = 3` is not listed after `A` and `B`.
fn named_flag(
    source: &TokenStream,
    remaining: &TokenStream,
) -> (TokenStream, TokenStream) {
    let int = int();
    let named = quote! {
        #int::is_zero(#int::bit_xor(#int::bit_and(#source, bits), bits))
            && !#int::is_zero(#int::bit_and(#remaining, bits))
    };
    let clear = quote! {
        #remaining = #int::bit_and(#remaining, #int::bit_not(bits));
    };
    return (named, clear);
}

/// The code that writes a set as text, such as `Read | Write | 0x80`.
fn format_body() -> TokenStream {
    let int = int();
    let (named, clear) = named_flag(&quote! { source }, &quote! { remaining });
    return quote! {
        let source = bits;
        let mut remaining = source;
        let mut first = true;
        let items = F::items();
        let mut index = 0;

        while index < items.len() {
            let flag = items[index];
            let bits = flag.raw();
            index += 1;

            if #named {
                if !first {
                    formatter.write_str(" | ")?;
                }
                formatter.write_str(flag.name())?;
                first = false;
                #clear
            }
        }

        if !#int::is_zero(remaining) {
            if !first {
                formatter.write_str(" | ")?;
            }
            return ::core::fmt::Write::write_fmt(
                formatter,
                ::core::format_args!(
                    "0x{:x}",
                    #int::unsigned_bits(remaining),
                ),
            );
        }

        return ::core::result::Result::Ok(());
    };
}

/// What can be wrong with a text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ParseFailure {
    Empty,
    InvalidHex,
    UnknownName,
}

impl Named for ParseFailure {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Empty, "empty flag"),
        (Self::InvalidHex, "invalid hexadecimal flag bits"),
        (Self::UnknownName, "unknown flag name"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(ParseFailure::TABLE, 0);

impl ParseFailure {
    /// The name in the facet module.
    fn variant(self) -> Ident {
        let name = match self {
            Self::Empty => "Empty",
            Self::InvalidHex => "InvalidHex",
            Self::UnknownName => "UnknownName",
        };
        return format_ident!("{name}");
    }
}

/// The code that reads a text such as `Read | Write | 0x80`, exactly as it is
/// written. Other spaces are an error.
fn parse_body() -> TokenStream {
    let raw = quote! { <F::Value as Typekin>::Raw };
    let int = quote! { <#raw as crate::facet::num::Int> };
    let [
        empty,
        invalid_hex,
        unknown,
    ] = [
        ParseFailure::Empty,
        ParseFailure::InvalidHex,
        ParseFailure::UnknownName,
    ]
    .map(|it| {
        let variant = it.variant();
        return quote! { Rejection::#variant };
    });
    // `from_str_radix` accepts `+5`, but `0x+5` is no number.
    return quote! {
        let mut bits: #raw = #int::ZERO;

        if !source.is_empty() {
            for part in source.split(" | ") {
                if part.is_empty() {
                    return ::core::result::Result::Err(#empty);
                }

                let value = if let ::core::option::Option::Some(hex) =
                    part.strip_prefix("0x")
                {
                    if hex.is_empty() || hex.starts_with('+') {
                        return ::core::result::Result::Err(#invalid_hex);
                    }
                    match #int::from_hex_bits(hex) {
                        ::core::option::Option::Some(value) => value,
                        ::core::option::Option::None => {
                            return ::core::result::Result::Err(#invalid_hex);
                        }
                    }
                }
                else {
                    match F::from_name(part) {
                        ::core::option::Option::Some(flag) => {
                            flag.raw()
                        }
                        ::core::option::Option::None => {
                            return ::core::result::Result::Err(#unknown);
                        }
                    }
                };

                bits = crate::facet::num::Int::bit_or(bits, value);
            }
        }
    };
}

/// The three iterators: over all flags of the enum, over the flags of a set,
/// and over a set as smaller sets. Only the last one also returns bits that
/// belong to no flag, if they are a valid set by themselves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum IterKind {
    Items,
    Flags,
    Values,
}

/// The code of an iterator.
fn iter_fns(
    kind: IterKind,
    flag: &TokenStream,
) -> TokenStream {
    let int = int();
    let remaining = quote! { self.remaining };
    let (named, clear) = named_flag(&quote! { self.source }, &remaining);
    let left = quote! { !#int::is_zero(#remaining) };
    let named_items = |item: TokenStream| {
        return quote! {
            let items = #flag::items();
            while self.index < items.len() && #left {
                let flag = items[self.index];
                let bits = flag.raw();
                self.index += 1;
                if #named {
                    #clear
                    return ::core::option::Option::Some(#item);
                }
            }
        };
    };
    let next = match kind {
        IterKind::Items => quote! {
            fn next(&mut self) -> ::core::option::Option<Self::Item> {
                let items = #flag::items();
                if self.index < items.len() {
                    let next = items[self.index];
                    self.index += 1;
                    return ::core::option::Option::Some(next);
                }

                return ::core::option::Option::None;
            }
        },
        IterKind::Flags => {
            let named = named_items(quote! { flag });
            quote! {
                fn next(&mut self) -> ::core::option::Option<Self::Item> {
                    #named

                    return ::core::option::Option::None;
                }
            }
        }
        IterKind::Values => {
            let named = named_items(quote! { flag.into_value() });
            quote! {
                fn next(&mut self) -> ::core::option::Option<Self::Item> {
                    #named

                    if #left {
                        let unknown = self.remaining;
                        self.remaining = <T::Raw as #int>::ZERO;
                        return match T::try_construct(unknown) {
                            ::core::result::Result::Ok(it) => {
                                ::core::option::Option::Some(it)
                            }
                            ::core::result::Result::Err(_) => {
                                ::core::option::Option::None
                            }
                        };
                    }

                    return ::core::option::Option::None;
                }
            }
        }
    };
    // Each step uses at least one bit, so there can't be more steps than bits.
    let count = quote! { #int::count_ones(#remaining) };
    let size_hint = match kind {
        IterKind::Items => quote! {
            #[inline(always)]
            fn size_hint(
                &self,
            ) -> (::core::primitive::usize, ::core::option::Option<::core::primitive::usize>) {
                let left = #flag::items().len() - self.index;

                return (left, ::core::option::Option::Some(left));
            }
        },
        // The bits that are left may be no valid set, and then nothing follows.
        IterKind::Flags | IterKind::Values => quote! {
            #[inline(always)]
            fn size_hint(
                &self,
            ) -> (::core::primitive::usize, ::core::option::Option<::core::primitive::usize>) {
                return (0, ::core::option::Option::Some(#count as ::core::primitive::usize));
            }
        },
    };
    return quote! {
        #next

        #size_hint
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
    let fns = iter_fns(kind, &flag);
    return quote! {
        pub struct #name<#generics> {
            #fields
        }

        impl<#generics> ::core::iter::Iterator for #name<T> {
            type Item = #item;

            #fns
        }
    };
}

/// The module `flags`.
fn flags_module() -> TokenStream {
    let raw = quote! { <F::Value as Typekin>::Raw };
    let format = format_body();
    let parse = parse_body();
    let rejection = rejection();
    let items = iterator(
        IterKind::Items,
        "IterItems",
        quote! {
            pub(super) index: ::core::primitive::usize,
            pub(super) flag: ::core::marker::PhantomData<T>,
        },
        quote! { T: FlagEnum },
        quote! { T },
        quote! { T },
    );
    let value_fields = quote! {
        pub(super) source: T::Raw,
        pub(super) remaining: T::Raw,
        pub(super) index: ::core::primitive::usize,
    };
    let flags = iterator(
        IterKind::Flags,
        "IterFlags",
        value_fields.clone(),
        quote! { T: FlagSet },
        quote! { T::Flag },
        quote! { T::Flag },
    );
    let values = iterator(
        IterKind::Values,
        "IterValues",
        value_fields,
        quote! { T: FlagSet },
        quote! { T },
        quote! { T::Flag },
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

            /// The names of the variants of `F` that `bits` hold, joined by
            /// ` | `, then the remaining bits in hexadecimal. A variant is
            /// named while `bits` hold all of it and the bits not named yet
            /// some of it, as in `bitflags`: a zero variant never, one that
            /// only repeats named variants not.
            // A loop over every variant, so `#[inline]`, not `always`: the
            // optimizer decides.
            #[inline]
            pub fn format<F: FlagEnum>(
                bits: #raw,
                formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                #format
            }

            /// The bits of `source`, names of the variants of `F` and
            /// hexadecimal bits separated by ` | `, without any other spaces.
            // A loop over every name, so `#[inline]`, not `always`: the
            // optimizer decides.
            #[inline]
            pub fn parse<F: FlagEnum>(
                source: &::core::primitive::str,
            ) -> ::core::result::Result<#raw, Rejection> {
                #parse

                return ::core::result::Result::Ok(bits);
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
