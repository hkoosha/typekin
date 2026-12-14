//! Renders the runtime's wrapper traits (ADR 0038) into its trait modules:
//! the wrapper side of each row trait (`CoreBits`, `CoreAscii`, …), whose
//! default methods call the raw type's primitive trait and validate every
//! `Self` result; the lossless `Into*` traits; `TryIntoPrim`; and `Counter`.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;

use crate::text::methods::{
    TextGroup,
    TextSite,
};
use crate::zmachinery::rt::base::{
    CONVERSION_ALIASES,
    primitive_suffix,
};
use crate::zmachinery::rt::render::num::Assoc;
use crate::zmachinery::rt::render::ops::require_slot;
use crate::zmachinery::rt::render::traits::{
    Variant,
    doc,
};
use crate::zmachinery::rt::rows::{
    CORE_ALIASES,
    CoreSlot,
    ROW_TRAITS,
    RowTrait,
    Wrapper,
    core_slots,
};
use crate::zmachinery::zz_forward::{
    Arg,
    CheckedForm,
    CoreFwd,
    Panics,
    Plain,
    Recv,
    Ret,
    RetEl,
};
use crate::zmachinery::zz_lib::Named as _;
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_values::Num;

/// `match Self::try_construct(value) { Ok(it) => it, Err(_) => fail }`.
fn built(value: TokenStream) -> TokenStream {
    return quote! {
        match Self::try_construct(#value) {
            ::core::result::Result::Ok(__it) => __it,
            ::core::result::Result::Err(_) => {
                crate::fail(Self::FAILURE_RESULT)
            }
        }
    };
}

/// `value` as an `Option<Self>`: `None` for an invalid value.
fn built_ok(value: TokenStream) -> TokenStream {
    return quote! {
        match Self::try_construct(#value) {
            ::core::result::Result::Ok(__it) => ::core::option::Option::Some(__it),
            ::core::result::Result::Err(_) => ::core::option::Option::None,
        }
    };
}

/// `value`, an `Option` of the raw type, as an `Option<Self>`: `None` also
/// for an invalid value.
fn built_option(value: TokenStream) -> TokenStream {
    let built = built_ok(quote! { __value });
    return quote! {
        match #value {
            ::core::option::Option::Some(__value) => {
                #built
            }
            ::core::option::Option::None => ::core::option::Option::None,
        }
    };
}

/// The bounds a method that builds `Self` needs in a `const trait`, where
/// dropping the rejection must be `const`, and `Copy` where it reads a
/// borrowed wrapper.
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

/// A row's method on the wrapper.
struct RowMethod<'a> {
    row: &'a CoreFwd,
    owner: &'static RowTrait,
    variant: Variant,
}

impl RowMethod<'_> {
    /// A type a row passes through, as the wrapper trait names it.
    fn plain(
        &self,
        it: Plain,
    ) -> TokenStream {
        let Some(assoc) = Assoc::of(it)
        else {
            return crate::zmachinery::rt::render::num::plain(it);
        };
        let owner =
            format_ident!("{}", self.owner.assoc_owner(assoc, self.variant));
        let assoc = assoc.ident();
        return quote! { <Self::Raw as crate::num::#owner>::#assoc };
    }

    fn params(&self) -> Vec<TokenStream> {
        let params = self.row.params(|it| self.plain(it));
        return params
            .into_iter()
            .map(|(name, ty)| quote! { #name: #ty })
            .collect();
    }

    /// Whether it reads a borrowed wrapper, which needs `Copy`.
    fn copies(&self) -> bool {
        return self.row.recv == Recv::Ref
            || self.row.args.iter().any(|it| matches!(it, Arg::Ref(_)));
    }

    /// The raw values of the wrapped arguments, bound to their names.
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

    /// The primitive trait's function on the raw values.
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
            <Self::Raw as crate::num::#prim>::#name(#(#receiver,)* #(#args),*)
        };
    }

    fn output(&self) -> TokenStream {
        return self.row.ret.output(|it| self.plain(it));
    }

    fn body(&self) -> TokenStream {
        let call = self.call();
        return match self.row.ret {
            Ret::Raw(_) => quote! { return #call; },
            Ret::Wrap => {
                let built = built(call);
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
                        (quote! { #name }, built(quote! { #name }))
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

    /// The method with its default body.
    fn method(&self) -> TokenStream {
        let name = format_ident!("{}", self.row.name.name());
        let builds = !matches!(self.row.ret, Ret::Raw(_));
        let panics = matches!(self.row.ret, Ret::Wrap | Ret::Pair(..))
            || self.row.panics != Panics::Never;
        return self.render(&name, self.output(), builds, panics, self.body());
    }

    /// `checked_{name}`, where the row has a generated checked form: `None`
    /// where the primitive function would panic or the result is invalid.
    fn checked(&self) -> Option<TokenStream> {
        if self.row.checked != CheckedForm::Generated {
            return None;
        }
        let name = format_ident!("checked_{}", self.row.name.name());
        let call = self.call();
        let int = quote! { <Self::Raw as crate::num::Int> };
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
        let konst = self.variant.nightly() && self.owner.konst;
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

/// The supertraits of `wrapper`, a wrapper trait of `it`: its parent's (or
/// `Typekin`), with the raw type bound to the primitive trait, `[const]` in
/// a `const trait`.
fn wrapper_bounds(
    it: &RowTrait,
    wrapper: &Wrapper,
    variant: Variant,
) -> TokenStream {
    let konst = it.konst && variant.nightly();
    let maybe = |bound: TokenStream| match konst {
        true => quote! { [const] #bound },
        false => bound,
    };
    let prim = format_ident!("{}", it.name);
    let raw = maybe(quote! { crate::num::#prim });
    let typekin = maybe(quote! { Typekin<Raw: #raw> });
    let parent = wrapper.supertrait.map(|parent| {
        let name = format_ident!("{parent}");
        return maybe(quote! { #name });
    });
    return match parent {
        Some(parent) => quote! { #parent + #typekin },
        None => typekin,
    };
}

/// The primitive's constants `wrapper`, a wrapper trait of `it`, repeats:
/// `BITS` of an integer (its `MIN` and `MAX` are the domain's).
fn wrapper_consts(
    it: &RowTrait,
    wrapper: &Wrapper,
) -> TokenStream {
    let prim = format_ident!("{}", it.name);
    return wrapper
        .consts
        .iter()
        .map(|(name, ty)| {
            let doc = doc(&format!("The primitive's `{name}`."));
            let (name, ty) = (format_ident!("{name}"), format_ident!("{ty}"));
            return quote! {
                #doc
                const #name: #ty = <Self::Raw as crate::num::#prim>::#name;
            };
        })
        .collect();
}

/// `wrapper`, a wrapper trait of `it`, under the runtime feature its
/// primitive trait needs.
fn row_wrapper(
    it: &'static RowTrait,
    wrapper: &Wrapper,
    variant: Variant,
) -> TokenStream {
    let name = format_ident!("{}", wrapper.name);
    let doc = doc(wrapper.doc);
    let konst = match it.konst {
        true => variant.konst(),
        false => TokenStream::new(),
    };
    let std = it
        .needs_std(variant.nightly())
        .then(|| quote! { #[cfg(feature = "std")] });
    let bounds = wrapper_bounds(it, wrapper, variant);
    let consts = wrapper_consts(it, wrapper);
    let methods =
        it.rows_of(wrapper.table, variant.nightly())
            .flat_map(|row| {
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

/// A boolean per target avoids generic const expressions in trait bounds.
/// Each `Supports` impl fixes just its own slot to `true`.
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

/// Both the descriptor and `Into` are required: a caller's own `From`
/// alone must not add a named method.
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
        doc(&format!(
            "A wrapper that converts losslessly to `{target}`."
        )),
        doc(""),
        doc(&format!(
            "Import `typekin::rt::prelude::*` to call `{method}`. \
            `Into<{target}>` needs no runtime import."
        )),
        doc("The method is not const on stable Rust. For const calls, \
            enable `rt_nightly` and use `konst = nightly`."),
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

/// `TryIntoPrim`: the wrapper's `try_into_*`, the raw value's conversions.
fn try_into_prim(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let raw = variant.bound(quote! { crate::num::TryIntoPrim });
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let methods = Num::items().map(|target| {
        let name = format_ident!("try_into_{}", target.name());
        let target = format_ident!("{}", target.name());
        return quote! {
            #[inline(always)]
            fn #name(self) -> ::core::result::Result<#target, ()> {
                return <Self::Raw as crate::num::TryIntoPrim>::#name(
                    Typekin::raw(self),
                );
            }
        };
    });
    let doc = doc("A wrapper as every primitive: `Ok` only where its value \
        converts exactly, the type's `try_into_*`.");
    return quote! {
        #doc
        #[allow(
            clippy::result_unit_err,
            reason = "the wrappers' `try_into_*` reject with `()` as well"
        )]
        pub #konst trait TryIntoPrim: #typekin {
            #(#methods)*
        }
    };
}

/// `Counter`: `next`, `saturating_next`, and `checked_next`, `self + 1`
/// checked and validated.
fn counter(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let raw = variant.bound(quote! { crate::num::Int });
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let int = quote! { <Self::Raw as crate::num::Int> };
    let successor = quote! { #int::checked_add(Typekin::raw(self), #int::ONE) };
    let builds = method_where(variant.nightly(), true, false);
    let copies = method_where(variant.nightly(), true, true);
    let built = built(quote! { __value });
    let checked = built_option(successor.clone());
    let doc = doc("A counter: the value after this one, which never wraps.");
    return quote! {
        #doc
        pub #konst trait Counter: #typekin {
            /// `self + 1`, validated: the type's `next`. Panics with
            /// `FAILURE_OVERFLOW` past the raw type's maximum and with
            /// `FAILURE_RESULT` on an invalid value.
            #[inline(always)]
            #[track_caller]
            fn next(self) -> Self
            #builds
            {
                let __value = match #successor {
                    ::core::option::Option::Some(__value) => __value,
                    ::core::option::Option::None => {
                        crate::fail(Self::FAILURE_OVERFLOW)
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
                let __value = match #successor {
                    ::core::option::Option::Some(__value) => __value,
                    ::core::option::Option::None => return self,
                };
                return match Self::try_construct(__value) {
                    ::core::result::Result::Ok(__it) => __it,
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

/// `Text`, `TextString`, and `TextEdit`: the text family's methods
/// (`text::methods`) as default methods, on the `&str` every owner lends
/// (`as_str`), and on the `String` a `String` text lends (`as_string`) or
/// gives up (`Typekin::raw`), rebuilt through `try_construct`, or after an
/// append through `try_construct_appended`. `Text` needs no feature; the
/// other two need `alloc`.
fn text(variant: Variant) -> TokenStream {
    let site = TextSite {
        take: quote! { Typekin::raw(self) },
        read: quote! { <Self as TextString>::as_string(self) },
        text: quote! { <Self as Text>::as_str(self) },
        build: quote! { Self::try_construct },
        appended: Some(
            quote! { Self::try_construct_appended(__value, __base) },
        ),
        error: quote! { Self::Error },
        visibility: None,
        konst: None,
        access_konst: None,
        vec: quote! { ::alloc::vec::Vec },
    };
    let group = |group: TextGroup| {
        return site.methods(
            |it| it == group,
            |form, name| format_ident!("{}{}", form.prefix(), name.name()),
        );
    };
    let (reads, string_reads, edits) = (
        group(TextGroup::Read),
        group(TextGroup::StringRead),
        group(TextGroup::Edit),
    );
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let text = variant.bound(quote! { Text });
    let string =
        variant.bound(quote! { Typekin<Raw = ::alloc::string::String> });
    let text_doc = doc("A text wrapper of any owner: its text, read.");
    let as_str_doc = doc("The text this wrapper holds.");
    let string_doc = doc("A text wrapper that holds a `String`: the \
        `String`, read.");
    let edit_doc = doc("A text wrapper's checked edits: each takes the \
        `String`, edits it, and validates the result through \
        `try_construct`, or after an append through \
        `try_construct_appended`.");
    let appended_doc = doc("`try_construct` of `__value`, a `String` whose \
        first `__appended_from` bytes are the text of a valid wrapper and the \
        rest was appended to it, with `try_construct`'s result and error. \
        The default validates the whole `String`; typekin overrides it where \
        the validation is only declarative constraints, checking the new \
        length and the characters from `__appended_from` on. `try_push` and \
        `try_push_str` call it; a hand-written override must agree with \
        `try_construct`.");
    let as_string_doc = doc("The `String` this text holds.");
    return quote! {
        #text_doc
        pub #konst trait Text: #typekin {
            #as_str_doc
            fn as_str(&self) -> &::core::primitive::str;

            #reads
        }

        #string_doc
        #[cfg(feature = "alloc")]
        pub #konst trait TextString: #text + #string {
            #as_string_doc
            fn as_string(&self) -> &::alloc::string::String;

            #string_reads
        }

        #edit_doc
        #[cfg(feature = "alloc")]
        pub trait TextEdit: TextString {
            #appended_doc
            #[inline(always)]
            fn try_construct_appended(
                __value: ::alloc::string::String,
                __appended_from: ::core::primitive::usize,
            ) -> ::core::result::Result<Self, Self::Error> {
                return Self::try_construct(__value);
            }

            #edits
        }
    };
}

/// Only empty impls come from `TypekinCore`. Match a single right by
/// equality so a direct impl with overrides is disjoint from the blanket.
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
                let raw = variant.bound(quote! { crate::num::TryIntoPrim });
                variant.bound(quote! { Typekin<Raw: #raw> })
            }
            CoreSlot::Forward(owner, wrapper) => {
                if !owner.konst {
                    konst = TokenStream::new();
                }
                std = owner
                    .needs_std(variant.nightly())
                    .then(|| quote! { #[cfg(feature = "std")] });
                wrapper_bounds(owner, wrapper, variant)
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

        /// The default wrapper traits selected by this type.
        pub trait TypekinCore: Typekin {
            /// The wrapper's `CoreOps` selection.
            type Operations;
        }

        #(#impls)*
    };
}

/// The wrapper traits of `zz_gen_stable.rs` or `zz_gen_nightly.rs`, and the
/// names the prelude re-exports, each with the runtime feature it needs.
pub(crate) fn wrappers(
    variant: Variant
) -> (TokenStream, Vec<(Ident, Option<&'static str>)>) {
    let rows = ROW_TRAITS.iter().flat_map(|it| {
        return it.wrappers.iter().map(|wrapper| {
            return row_wrapper(it, wrapper, variant);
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
            let std = it.needs_std(variant.nightly()).then_some("std");
            return it.wrappers.iter().map(move |wrapper| (wrapper.name, std));
        })
        .chain([
            ("TryIntoPrim", None),
            ("Counter", None),
            ("Text", None),
            ("TextString", Some("alloc")),
            ("TextEdit", Some("alloc")),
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
