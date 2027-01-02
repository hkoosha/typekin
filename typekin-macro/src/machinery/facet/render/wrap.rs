//! Writes the methods of your types in the facet module.
//!
//! Most of them are passed on to the primitive. This is what `rotate_left`
//! looks like:
//!
//! ```text
//! fn rotate_left(self, n: u32) -> Self {
//!     let raw = Int::rotate_left(self.raw(), n);
//!     return match Self::try_construct(raw) {
//!         Ok(it) => it,
//!         Err(_) => fail(Self::FAILURE_RESULT),
//!     };
//! }
//! ```
//!
//! The tables in `forward.rs` and `rows.rs` say which methods there are. The
//! file also writes:
//!
//! - the conversions `into_u32` and `try_into_u8`
//! - `next` for counters
//! - the methods for text, with the code from `text::methods`

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use testable::testable;

use crate::machinery::facet::base::{
    CONVERSION_ALIASES,
    primitive_suffix,
};
use crate::machinery::facet::render::num::Assoc;
use crate::machinery::facet::render::ops::require_slot;
use crate::machinery::facet::render::traits::{
    Variant,
    doc,
};
use crate::machinery::facet::rows::{
    CORE_ALIASES,
    CoreSlot,
    ROW_TRAITS,
    RowTrait,
    TypeTrait,
    core_slots,
};
use crate::machinery::forward::{
    Arg,
    CheckedForm,
    CoreFwd,
    Panics,
    Plain,
    Recv,
    Ret,
    RetEl,
};
use crate::machinery::lib::Named as _;
use crate::machinery::values::Num;
use crate::typ::text::methods::{
    TextGroup,
    TextReads,
    TextSite,
};

/// Makes a value of your type. If it is invalid, it panics with the constant
/// `failure`.
fn built(
    value: TokenStream,
    failure: TokenStream,
) -> TokenStream {
    return quote! {
        match Self::try_construct(#value) {
            ::core::result::Result::Ok(it) => it,
            ::core::result::Result::Err(_) => crate::facet::fail(Self::#failure),
        }
    };
}

/// The same as an `Option`: `None` if it is invalid.
pub(crate) fn built_ok(value: TokenStream) -> TokenStream {
    return quote! {
        match Self::try_construct(#value) {
            ::core::result::Result::Ok(it) => ::core::option::Option::Some(it),
            ::core::result::Result::Err(_) => ::core::option::Option::None,
        }
    };
}

/// The same if the primitive already returned an `Option`.
fn built_option(value: TokenStream) -> TokenStream {
    let built = built_ok(quote! { value });
    return quote! {
        match #value {
            ::core::option::Option::Some(value) => {
                #built
            }
            ::core::option::Option::None => ::core::option::Option::None,
        }
    };
}

/// The `where` of a method. In nightly, a `const` method must be able to drop
/// an error. With `copies`, the type must be `Copy`.
fn method_where(
    konst: bool,
    builds: bool,
    copies: bool,
) -> TokenStream {
    let destruct = (builds && konst).then(|| {
        return quote! {
            Self: [const] ::core::marker::Destruct,
            Self::Error: [const] ::core::marker::Destruct,
        };
    });
    let copy = copies.then(|| quote! { Self: ::core::marker::Copy, });
    if destruct.is_none() && copy.is_none() {
        return TokenStream::new();
    }
    return quote! { where #destruct #copy };
}

/// A method from the tables.
struct RowMethod<'a> {
    row: &'a CoreFwd,
    owner: &'static RowTrait,
    variant: Variant,
}

impl RowMethod<'_> {
    /// A type that is not yours, such as `u32`.
    fn plain(
        &self,
        it: Plain,
    ) -> TokenStream {
        let Some(assoc) = Assoc::of(it)
        else {
            return crate::machinery::facet::render::num::plain(it);
        };
        let owner = format_ident!("{}", self.owner.assoc_owner(assoc));
        let assoc = assoc.ident();
        return quote! { <Self::Raw as crate::facet::num::#owner>::#assoc };
    }

    /// The parameters.
    fn params(&self) -> Vec<TokenStream> {
        let params = self.row.params(|it| self.plain(it));
        return params
            .into_iter()
            .map(|(name, ty)| quote! { #name: #ty })
            .collect();
    }

    /// Whether it reads a value behind a reference. The type must then be
    /// `Copy`.
    fn copies(&self) -> bool {
        return self.row.recv == Recv::Ref
            || self.row.args.iter().any(|it| matches!(it, Arg::Ref(_)));
    }

    /// The code that turns the parameters into primitives.
    fn bindings(&self) -> TokenStream {
        return self
            .row
            .args
            .iter()
            .filter_map(|it| {
                return match it {
                    Arg::Wrapped(name) => {
                        let name = format_ident!("{name}");
                        Some(quote! { let #name = Typekin::raw(#name); })
                    }
                    Arg::Ref(name) => {
                        let name = format_ident!("{name}");
                        Some(quote! { let #name = Typekin::raw(*#name); })
                    }
                    Arg::Plain(..) => None,
                };
            })
            .collect();
    }

    /// The call of the primitive's method.
    fn call(&self) -> TokenStream {
        let prim = format_ident!("{}", self.owner.name);
        let name = format_ident!("{}", self.row.name.name());
        let receiver = match self.row.recv {
            Recv::Value => Some(quote! { Typekin::raw(self) }),
            Recv::Ref => Some(quote! { &Typekin::raw(*self) }),
            Recv::Assoc => None,
        }
        .into_iter();
        let args = self.row.args.iter().map(|it| {
            return match it {
                Arg::Wrapped(name) | Arg::Plain(name, _) => {
                    let name = format_ident!("{name}");
                    quote! { #name }
                }
                Arg::Ref(name) => {
                    let name = format_ident!("{name}");
                    quote! { &#name }
                }
            };
        });
        return quote! {
            <Self::Raw as crate::facet::num::#prim>::#name(#(#receiver,)* #(#args),*)
        };
    }

    /// What it returns.
    fn output(&self) -> TokenStream {
        return self.row.ret.output(|it| self.plain(it));
    }

    /// The code of the method.
    fn body(&self) -> TokenStream {
        let call = self.call();
        let failure = quote! { FAILURE_RESULT };
        return match self.row.ret {
            Ret::Raw(_) => quote! { return #call; },
            Ret::Wrap => {
                let built = built(call, failure);
                quote! { return #built; }
            }
            Ret::Opt => {
                let built = built_option(call);
                quote! { return #built; }
            }
            Ret::Pair(first, second) => {
                let element = |it: RetEl| match it {
                    RetEl::Wrap(name) => {
                        let name = format_ident!("{name}");
                        (
                            quote! { #name },
                            built(quote! { #name }, failure.clone()),
                        )
                    }
                    RetEl::Bool(name) => {
                        let name = format_ident!("{name}");
                        (quote! { #name }, quote! { #name })
                    }
                };
                let ((first, built_first), (second, built_second)) =
                    (element(first), element(second));
                quote! {
                    let (#first, #second) = #call;
                    return (#built_first, #built_second);
                }
            }
        };
    }

    /// The method itself.
    fn method(&self) -> TokenStream {
        let name = format_ident!("{}", self.row.name.name());
        let builds = !matches!(self.row.ret, Ret::Raw(_));
        let panics = matches!(self.row.ret, Ret::Wrap | Ret::Pair(..))
            || self.row.panics != Panics::Never;
        return self.render(&name, self.output(), builds, panics, self.body());
    }

    /// Its version that returns `None`, if typekin has to write that. It first
    /// tests everything for which the primitive would panic.
    fn checked(&self) -> Option<TokenStream> {
        if self.row.checked != CheckedForm::Generated {
            return None;
        }
        let name = format_ident!("checked_{}", self.row.name.name());
        let call = self.call();
        let int = quote! { <Self::Raw as crate::facet::num::Int> };
        let fails = match self.row.panics {
            Panics::Never => None,
            Panics::RhsZero => Some(quote! { #int::is_zero(rhs) }),
            Panics::AmountPastBits => Some(quote! { n >= #int::BITS }),
            Panics::Unchecked => {
                unreachable!("an unchecked panic has no generated form")
            }
        };
        let guard = fails.map(|test| {
            return quote! {
                if #test {
                    return ::core::option::Option::None;
                }
            };
        });
        let built = built_ok(call);
        let output = quote! { ::core::option::Option<Self> };
        let body = quote! {
            #guard
            return #built;
        };
        return Some(self.render(&name, output, true, false, body));
    }

    /// Puts a method together.
    fn render(
        &self,
        name: &Ident,
        output: TokenStream,
        builds: bool,
        panics: bool,
        body: TokenStream,
    ) -> TokenStream {
        let receiver = self.row.recv.receiver().into_iter();
        let params = self.params();
        let bindings = self.bindings();
        let konst = self.variant.only_if(self.owner.konst).nightly();
        let bounds = method_where(konst, builds, self.copies());
        let track_caller = panics.then(|| quote! { #[track_caller] });
        return quote! {
            #[inline(always)]
            #track_caller
            fn #name(#(#receiver,)* #(#params),*) -> #output
            #bounds
            {
                #bindings
                #body
            }
        };
    }
}

/// What a trait needs: the trait above it, and that the primitive has these
/// methods.
fn type_trait_bounds(
    it: &RowTrait,
    type_trait: &TypeTrait,
    variant: Variant,
) -> TokenStream {
    let variant = variant.only_if(it.konst);
    let prim = format_ident!("{}", it.name);
    let raw = variant.bound(quote! { crate::facet::num::#prim });
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let parent = type_trait.supertrait.map(|parent| {
        let name = format_ident!("{parent}");
        return variant.bound(quote! { #name });
    });
    return match parent {
        Some(parent) => quote! { #parent + #typekin },
        None => typekin,
    };
}

/// The constants of a trait, such as `BITS`. `MIN` and `MAX` are not there,
/// because those of your type depend on its domain.
fn type_trait_consts(
    it: &RowTrait,
    type_trait: &TypeTrait,
) -> TokenStream {
    let prim = format_ident!("{}", it.name);
    return type_trait
        .consts
        .iter()
        .map(|(name, ty)| {
            let doc = doc(&format!("The primitive's `{name}`."));
            let (name, ty) = (format_ident!("{name}"), format_ident!("{ty}"));
            return quote! {
                #doc
                const #name: #ty = <Self::Raw as crate::facet::num::#prim>::#name;
            };
        })
        .collect();
}

/// A whole trait, such as `CoreBits`.
fn row_type_trait(
    it: &'static RowTrait,
    type_trait: &TypeTrait,
    variant: Variant,
) -> TokenStream {
    let name = format_ident!("{}", type_trait.name);
    let doc = doc(type_trait.doc);
    let konst = variant.only_if(it.konst).konst();
    let std = it
        .needs_std(variant.nightly())
        .then(|| quote! { #[cfg(feature = "facet_std")] });
    let bounds = type_trait_bounds(it, type_trait, variant);
    let consts = type_trait_consts(it, type_trait);
    let methods = it.rows_of(type_trait.table).flat_map(|row| {
        let method = RowMethod {
            row,
            owner: it,
            variant,
        };
        return [
            Some(method.method()),
            method.checked(),
        ]
        .into_iter()
        .flatten();
    });
    return quote! {
        #doc
        #std
        pub #konst trait #name: #bounds {
            #consts
            #(#methods)*
        }
    };
}

/// The list `Targets`: to which primitives a type can always be converted.
fn conversions() -> TokenStream {
    let parameter =
        |it: Num| format_ident!("{}", it.name().to_ascii_uppercase());
    let declaration = |it| {
        let name = parameter(it);
        quote! { const #name: bool }
    };
    let parameters = Num::items().map(declaration);
    let supports = Num::items().map(|target| {
        let free = Num::items().filter(|it| *it != target).map(declaration);
        let slots = Num::items().map(|it| {
            if it == target {
                return quote! { true };
            }
            let name = parameter(it);
            return quote! { #name };
        });
        return quote! {
            impl<#(#free),*> Supports<#target> for Targets<#(#slots),*> {}
        };
    });
    let aliases = CONVERSION_ALIASES.iter().map(|(name, targets)| {
        let name = format_ident!("{name}");
        let definitions = targets.grouped().map(|(cfg, slots)| {
            quote! {
                #cfg
                pub type #name = super::Targets<#(#slots),*>;
            }
        });
        return quote! { #(#definitions)* };
    });
    return quote! {
        /// Lossless targets of `Typekin::Conversions`, one boolean per
        /// primitive. Prefer the aliases in `conversions` when applicable.
        pub struct Targets<#(#parameters),*>;

        /// A conversion descriptor that enables the named conversion to `P`.
        pub trait Supports<P> {}

        #(#supports)*

        /// Common `Typekin::Conversions` sets. `None` selects no targets,
        /// `All` selects every target, and a primitive's alias (e.g. `U32`)
        /// selects every exact conversion from that primitive on this target.
        pub mod conversions {
            #(#aliases)*
        }
    };
}

/// A trait such as `IntoU32`. A type must have an `Into<u32>` and also `u32` in
/// its list. If you write a `From` yourself, you don't get a new method by
/// accident.
fn into_prim(
    variant: Variant,
    target: Num,
) -> (Ident, TokenStream) {
    let name = format_ident!("Into{}", primitive_suffix(target));
    let method = format_ident!("into_{}", target.name());
    let target = format_ident!("{}", target.name());
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let into = variant.bound(quote! { ::core::convert::Into<#target> });
    let docs = [
        doc(&format!("A type that converts losslessly to `{target}`.")),
        doc(""),
        doc(&format!(
            "Import `typekin::prelude::*` for `{method}` on generic types. \
            Concrete types keep the inherent const method on stable."
        )),
        doc("Const trait calls require the `nightly` feature."),
    ];
    let method_doc = doc(&format!("The value as `{target}`, without loss."));
    let tokens = quote! {
        #(#docs)*
        pub #konst trait #name: #typekin + #into {
            #method_doc
            #[must_use]
            #[inline(always)]
            fn #method(self) -> #target {
                return <Self as ::core::convert::Into<#target>>::into(self);
            }
        }

        #konst impl<W> #name for W
        where
            W: #typekin + #into,
            W::Conversions: Supports<#target>,
        {}
    };
    return (name, tokens);
}

/// The trait `TryIntoPrim` with `try_into_u8` and so on.
fn try_into_prim(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let raw = variant.bound(quote! { crate::facet::num::TryIntoPrim });
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let methods = Num::items().map(|target| {
        let name = format_ident!("try_into_{}", target.name());
        let target = format_ident!("{}", target.name());
        return quote! {
            #[inline(always)]
            fn #name(self) -> ::core::result::Result<#target, ()> {
                return <Self::Raw as crate::facet::num::TryIntoPrim>::#name(
                    Typekin::raw(self),
                );
            }
        };
    });
    let doc = doc("A value as every primitive: `Ok` only where its value \
        converts exactly, the type's `try_into_*`.");
    return quote! {
        #doc
        #[allow(
            clippy::result_unit_err,
            reason = "the types' `try_into_*` reject with `()` as well"
        )]
        pub #konst trait TryIntoPrim: #typekin {
            #(#methods)*
        }
    };
}

/// The trait `Counter` with `next`, `saturating_next` and `checked_next`.
fn counter(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let raw = variant.bound(quote! { crate::facet::num::Int });
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let int = quote! { <Self::Raw as crate::facet::num::Int> };
    let successor = quote! { #int::checked_add(Typekin::raw(self), #int::ONE) };
    let builds = method_where(variant.nightly(), true, false);
    let copies = method_where(variant.nightly(), true, true);
    // The same message as an operator, and as `next` on the type itself.
    let built = built(quote! { value }, quote! { FAILURE_VALUE });
    let checked = built_option(successor.clone());
    let doc = doc("A counter: the value after this one, which never wraps.");
    return quote! {
        #doc
        pub #konst trait Counter: #typekin {
            /// `self + 1`, validated: the type's `next`. Panics with
            /// `FAILURE_OVERFLOW` past the raw type's maximum and with
            /// `FAILURE_VALUE` on an invalid value.
            #[inline(always)]
            #[track_caller]
            fn next(self) -> Self
            #builds
            {
                let value = match #successor {
                    ::core::option::Option::Some(value) => value,
                    ::core::option::Option::None => {
                        crate::facet::fail(Self::FAILURE_OVERFLOW)
                    }
                };
                return #built;
            }

            /// `next`, or `self` where `next` fails: the type's
            /// `saturating_next`.
            #[inline(always)]
            fn saturating_next(self) -> Self
            #copies
            {
                let value = match #successor {
                    ::core::option::Option::Some(value) => value,
                    ::core::option::Option::None => return self,
                };
                return match Self::try_construct(value) {
                    ::core::result::Result::Ok(it) => it,
                    ::core::result::Result::Err(_) => self,
                };
            }

            /// `next`, or `None` where it fails: the type's `checked_next`.
            #[inline(always)]
            fn checked_next(self) -> ::core::option::Option<Self>
            #builds
            {
                return #checked;
            }
        }
    };
}

/// The traits for text. `Text` is for all of them. `TextString` and `TextEdit`
/// are for types with a `String`, and need the feature `facet_alloc`.
fn text(variant: Variant) -> TokenStream {
    let edits = TextSite {
        take: quote! { Typekin::raw(self) },
        build: quote! { Self::try_construct },
        appended: None,
        error: quote! { Self::Error },
    }
    .edits();
    let group = |group: TextGroup| {
        let mut reads = TokenStream::new();
        TextReads {
            read: &quote! { <Self as TextString>::as_string(self) },
            text: &quote! { <Self as Text>::as_str(self) },
            visibility: None,
            konst: None,
        }
        .emit(
            |it| it == group,
            |it| format_ident!("{}", it.name()),
            &mut reads,
        );
        return reads;
    };
    let (reads, string_reads) =
        (group(TextGroup::Read), group(TextGroup::StringRead));
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let text = variant.bound(quote! { Text });
    let string =
        variant.bound(quote! { Typekin<Raw = ::alloc::string::String> });
    let text_doc = doc("A text-backed type of any owner: its text, read.");
    let as_str_doc = doc("The text this type holds.");
    let string_doc = doc("A text-backed type that holds a `String`: the \
        `String`, read.");
    let edit_doc = doc("A text-backed type's checked edits: each takes the \
        `String`, edits it, and validates the result through \
        `try_construct`. A type whose validation is only declarative \
        constraints overrides `try_push` and `try_push_str` to check only \
        the length and what they append.");
    let as_string_doc = doc("The `String` this text holds.");
    return quote! {
        #text_doc
        pub #konst trait Text: #typekin {
            #as_str_doc
            fn as_str(&self) -> &::core::primitive::str;

            #reads
        }

        #string_doc
        #[cfg(feature = "facet_alloc")]
        pub #konst trait TextString: #text + #string {
            #as_string_doc
            fn as_string(&self) -> &::alloc::string::String;

            #[must_use]
            #[inline(always)]
            fn into_bytes(self) -> ::alloc::vec::Vec<::core::primitive::u8> {
                return Typekin::raw(self).into_bytes();
            }

            #string_reads
        }

        #edit_doc
        #[cfg(feature = "facet_alloc")]
        pub trait TextEdit: TextString {
            #edits
        }
    };
}

/// The list `CoreOps`: which of these traits a type takes from the facet
/// module. It can also write the impl itself, for example if a proof makes a
/// check unnecessary.
fn core_ops(variant: Variant) -> TokenStream {
    let slots = core_slots()
        .map(|slot| format_ident!("{}", slot.name().to_ascii_uppercase()))
        .collect::<Vec<_>>();
    let impls = core_slots().enumerate().map(|(index, slot)| {
        let (free, selection) = require_slot(&slots, index);
        let mut konst = variant.konst();
        let mut std = None;
        let bounds = match slot {
            CoreSlot::TryMap => variant.bound(quote! { Typekin }),
            CoreSlot::Map => variant.bound(quote! { TryMap }),
            CoreSlot::TryIntoPrim => {
                let raw =
                    variant.bound(quote! { crate::facet::num::TryIntoPrim });
                variant.bound(quote! { Typekin<Raw: #raw> })
            }
            CoreSlot::Forward(owner, type_trait) => {
                konst = variant.only_if(owner.konst).konst();
                std = owner
                    .needs_std(variant.nightly())
                    .then(|| quote! { #[cfg(feature = "facet_std")] });
                type_trait_bounds(owner, type_trait, variant)
            }
        };
        let name = format_ident!("{}", slot.name());
        return quote! {
            #std
            #konst impl<W, #free> #name for W
            where
                W: #bounds + TypekinCore<Operations = CoreOps<#selection>>,
            {}
        };
    });
    let aliases = CORE_ALIASES.iter().map(|(name, ops)| {
        let name = format_ident!("{name}");
        let flags = &ops.0;
        return quote! {
            /// A common selection of `TypekinCore` operations.
            pub type #name = CoreOps<#(#flags),*>;
        };
    });
    return quote! {
        /// Default map, conversion and primitive forwarding implementations.
        pub struct CoreOps<#(const #slots: bool),*>;

        #(#aliases)*

        /// The default type traits selected by this type.
        pub trait TypekinCore: Typekin {
            /// The type's `CoreOps` selection.
            type Operations;
        }

        #(#impls)*
    };
}

/// Everything in this file, and the names of the traits for the prelude. Some
/// of them need a feature.
#[testable]
fn type_traits(
    variant: Variant
) -> (TokenStream, Vec<(Ident, Option<&'static str>)>) {
    let rows = ROW_TRAITS.iter().flat_map(|it| {
        return it.type_traits.iter().map(|type_trait| {
            return row_type_trait(it, type_trait, variant);
        });
    });
    let conversions = conversions();
    let try_into = try_into_prim(variant);
    let core = core_ops(variant);
    let counter = counter(variant);
    let text = text(variant);
    let mut names = ROW_TRAITS
        .iter()
        .flat_map(|it| {
            let std = it.needs_std(variant.nightly()).then_some("facet_std");
            return it
                .type_traits
                .iter()
                .map(move |type_trait| (type_trait.name, std));
        })
        .chain([
            ("TryIntoPrim", None),
            ("Counter", None),
            ("Text", None),
            ("TextString", Some("facet_alloc")),
            ("TextEdit", Some("facet_alloc")),
        ])
        .map(|(name, feature)| (format_ident!("{name}"), feature))
        .collect::<Vec<_>>();
    let mut into = TokenStream::new();
    for target in Num::items() {
        let (name, item) = into_prim(variant, target);
        into.extend(item);
        names.push((name, None));
    }
    let tokens = quote! {
        #(#rows)*

        #conversions
        #into

        #try_into
        #core

        #counter

        #text
    };
    return (tokens, names);
}
