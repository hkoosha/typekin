//! What a type needs to use the facet crate (ADR 0038).
//!
//! The facet crate has traits with ready-made methods. A type only has to say
//! what is special about it, for example how to check a value. It does that in
//! its impl of the trait `Typekin`, and this file writes what is in there.
//! Everything else comes from the crate, so much less code is generated for each
//! type.
//!
//! `without = external` turns this off. Then everything is generated for each
//! type.

use std::sync::LazyLock;

use proc_macro2::TokenStream;
use quote::format_ident;
use syn::Path;
use testable::testable;

use crate::zmachinery::hide::anchor_path;
use crate::zmachinery::lib::{
    Failure,
    Messages,
    Named as _,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::MkErr as _;
use crate::zmachinery::values::{
    F,
    N,
    Num,
    Width,
    by_width_grouped,
};

/// An error message that the methods of the facet crate need.
#[testable(level = 1)]
struct FacetFailure {
    /// What went wrong.
    pub(crate) failure: Failure,
    /// The name of the constant in `Typekin`.
    name: &'static str,
    /// Its documentation. Only the generator of the facet crate needs it.
    #[cfg_attr(not(test), allow(dead_code))]
    doc: &'static str,
}

/// All of these messages. The generator declares a constant for each of them,
/// and each type sets them to its own text.
#[testable]
const FACET_FAILURES: &[FacetFailure] = &[
    FacetFailure {
        failure: Failure::Value,
        name: "FAILURE_VALUE",
        doc: "Validation rejected a raw value on ingress: \
            `Port: value not in 1..=1023`.",
    },
    FacetFailure {
        failure: Failure::Result,
        name: "FAILURE_RESULT",
        doc: "Validation rejected the result of a named operation: \
            `Port: operation result not in 1..=1023`.",
    },
    FacetFailure {
        failure: Failure::Map,
        name: "FAILURE_MAP",
        doc: "Validation rejected `map`'s value: \
            `Port: map result not in 1..=1023`.",
    },
    FacetFailure {
        failure: Failure::Overflow,
        name: "FAILURE_OVERFLOW",
        doc: "Checked arithmetic overflowed (`next`): \
            `Ticket: arithmetic overflow`.",
    },
    FacetFailure {
        failure: Failure::DivisionByZero,
        name: "FAILURE_DIVISION_BY_ZERO",
        doc: "Checked division had a zero divisor (`/` and `%` of \
            `sequential`): `Ticket: division by zero`.",
    },
    FacetFailure {
        failure: Failure::Syntax,
        name: "FAILURE_SYNTAX",
        doc: "A text did not have the type's form (Serde of a bitflag \
            value): `PermValue: text not Perm names and hex bits`.",
    },
];

/// Where the facet crate is.
#[derive(Clone)]
pub(crate) struct Facet {
    /// The setting `external_path`. `None` for `::typekin::facet`.
    path: Option<Path>,
}

/// How many primitives there are.
const TARGET_COUNT: usize = N::TABLE.len() + F::TABLE.len();

/// To which primitives a type can always be converted, without losing anything.
/// A `usize` has a different size on each platform, so there is one list for
/// each size.
#[derive(PartialEq)]
pub(crate) struct Conversions([[bool; TARGET_COUNT]; Width::COUNT]);

impl Conversions {
    /// To none of them.
    pub(crate) const NONE: Self = Self([[false; TARGET_COUNT]; Width::COUNT]);

    /// To all primitives for which `selected` returns `true`.
    pub(crate) fn new(selected: impl Fn(Num, Width) -> bool) -> Self {
        return Self(Width::ALL.map(|width| {
            let mut slots = [false; TARGET_COUNT];
            for (slot, target) in slots.iter_mut().zip(Num::items()) {
                *slot = selected(target, width);
            }
            return slots;
        }));
    }

    /// Whether it can be converted to this primitive.
    pub(crate) fn has(
        &self,
        target: Num,
        width: Width,
    ) -> bool {
        let index = match target {
            Num::Int(it) => it.index(),
            Num::Float(it) => N::TABLE.len() + it.index(),
        };
        return self.0[width.index()][index];
    }

    /// The lists as code. Platforms with the same list share it, and the others
    /// get a `#[cfg(…)]`.
    #[testable]
    fn grouped(
        &self
    ) -> impl Iterator<Item = (TokenStream, [bool; TARGET_COUNT])> {
        return by_width_grouped(self.0).into_iter();
    }
}

/// The name of the primitive with a capital letter, for names such as
/// `IntoUsize`.
#[testable]
fn primitive_suffix(target: Num) -> String {
    let name = target.name();
    let first = char::from(name.as_bytes()[0]).to_ascii_uppercase();
    return format!("{first}{}", &name[1..]);
}

/// Short names for common lists. `conversions::U8` is easier to read than a
/// list of many `true` and `false`. The facet crate declares them, and the
/// generated code uses them.
#[testable]
static CONVERSION_ALIASES: LazyLock<Vec<(String, Conversions)>> =
    LazyLock::new(|| {
        let mut aliases = Vec::with_capacity(TARGET_COUNT + 2);
        aliases.push(("None".into(), Conversions::NONE));
        aliases.push(("All".into(), Conversions::new(|_, _| true)));
        aliases.extend(Num::items().map(|raw| {
            let targets = Conversions::new(|target, width| {
                return raw.can_safe_cast_to(target, width);
            });
            return (primitive_suffix(raw), targets);
        }));
        return aliases;
    });

/// What a type has to say about itself.
pub(crate) struct BaseParts<'a> {
    /// The primitive, or `String`.
    pub(crate) raw: TokenStream,
    /// The error for an invalid value.
    pub(crate) error: TokenStream,
    /// To which primitives it can be converted.
    pub(crate) conversions: &'a Conversions,
    /// The code that checks a value, and `#[track_caller]` if it can panic.
    pub(crate) try_construct: (Option<TokenStream>, TokenStream),
    /// The code that returns the value.
    pub(crate) raw_body: TokenStream,
}

/// The smallest and the largest valid value, for the domain that other types
/// can see (ADR 0023). They can be different for each size of `usize`.
pub(crate) struct DomainConsts {
    /// The code for each size. Empty if no value is valid.
    builders: [TokenStream; Width::COUNT],
}

impl DomainConsts {
    /// Writes the code. `build` turns a number into a value of your type. Sizes
    /// with the same numbers get the same code.
    pub(crate) fn new<T: Copy + PartialEq>(
        hulls: [Option<(T, T)>; Width::COUNT],
        build: impl Fn(T) -> TokenStream,
    ) -> Self {
        let mut builders = Width::ALL.map(|_| TokenStream::new());
        for (index, hull) in hulls.iter().enumerate() {
            let Some((least, greatest)) = *hull
            else {
                continue;
            };
            builders[index] =
                match hulls[..index].iter().position(|it| it == hull) {
                    Some(previous) => builders[previous].clone(),
                    None => {
                        let min = build(least);
                        let max = build(greatest);
                        quote! { .with_extremes(#min, #max) }
                    }
                };
        }
        return Self { builders };
    }

    /// The code for this size.
    pub(crate) fn builder(
        &self,
        width: Width,
    ) -> TokenStream {
        return self.builders[width.index()].clone();
    }
}

impl Facet {
    /// The facet crate, if the type uses it. Without it, `external_path` makes
    /// no sense and is an error.
    pub(crate) fn of(
        enabled: bool,
        path: Option<&Path>,
    ) -> syn::Result<Option<Self>> {
        if let Some(path) = path
            && !enabled
        {
            return path.fail(
                "`external_path` requires `external`; remove `without = external`",
            );
        }
        return Ok(enabled.then(|| Self {
            path: path.cloned(),
        }));
    }

    /// The path of something in the crate `typekin-proof`.
    pub(crate) fn proof(
        facet: Option<&Self>,
        name: &str,
    ) -> TokenStream {
        let name = format_ident!("{name}");
        return match facet.and_then(|facet| facet.path.as_ref()) {
            Some(path) => {
                let path = anchor_path(path);
                quote! { #path::proof::#name }
            }
            None => quote! { ::typekin::proof::#name },
        };
    }

    /// The path of something in `typekin-proof` that is only meant for
    /// generated code.
    pub(crate) fn internal(
        facet: Option<&Self>,
        name: &str,
    ) -> TokenStream {
        let internal = Self::proof(facet, "internal");
        let name = format_ident!("{name}");
        return quote! { #internal::#name };
    }

    /// The path of something in the facet crate.
    pub(crate) fn item(
        &self,
        name: &str,
    ) -> TokenStream {
        let name = format_ident!("{name}");
        return match &self.path {
            Some(path) => {
                let path = anchor_path(path);
                quote! { #path::#name }
            }
            None => quote! { ::typekin::facet::#name },
        };
    }

    /// The constants with the error messages.
    fn failures(messages: &Messages) -> TokenStream {
        return FACET_FAILURES
            .iter()
            .map(|row| {
                let name = format_ident!("{}", row.name);
                let literal = messages.panic(row.failure);
                return quote! { const #name: &'static ::core::primitive::str = #literal; };
            })
            .collect();
    }

    /// The list of primitives, by its short name if it has one.
    fn conversions(
        &self,
        targets: &Conversions,
    ) -> TokenStream {
        if let Some((name, _)) =
            CONVERSION_ALIASES.iter().find(|(_, set)| set == targets)
        {
            let module = self.item("conversions");
            let name = format_ident!("{name}");
            return quote! { type Conversions = #module::#name; };
        }
        let descriptor = self.item("Targets");
        return targets
            .grouped()
            .map(|(cfg, slots)| {
                quote! {
                    #cfg
                    type Conversions = #descriptor<#(#slots),*>;
                }
            })
            .collect();
    }

    /// Everything that is in the impl of `Typekin`.
    pub(crate) fn base_items(
        &self,
        parts: BaseParts<'_>,
        messages: &Messages,
    ) -> TokenStream {
        let BaseParts {
            raw,
            error,
            conversions,
            try_construct: (track_caller, try_construct),
            raw_body,
        } = parts;
        let conversions = self.conversions(conversions);
        let messages = Self::failures(messages);
        return quote! {
            type Raw = #raw;
            type Error = #error;
            #conversions

            #messages

            #[inline(always)]
            #track_caller
            fn try_construct(
                __it: #raw,
            ) -> ::core::result::Result<Self, #error> {
                #try_construct
            }

            #[inline(always)]
            fn raw(self) -> #raw {
                #raw_body
            }
        };
    }
}
