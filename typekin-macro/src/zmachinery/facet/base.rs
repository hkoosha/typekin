//! The facet traits (ADR 0038, ADR 0041): where they are found, the
//! failure messages they carry, the body of the base trait's impl that
//! every family shares, and the published domain's extremes.

use std::sync::LazyLock;

use proc_macro2::TokenStream;
use quote::format_ident;
use syn::Path;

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

/// One of the base trait's failure constants: the failure kind whose literal
/// it holds, its name, and its documentation.
pub(crate) struct FacetFailure {
    pub(crate) failure: Failure,
    pub(crate) name: &'static str,
    /// Read by the generator alone (`facet::render`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) doc: &'static str,
}

/// The failure kinds facet code panics with, each a `&'static str`
/// constant of the base trait (ADR 0038): the generator declares them from
/// this table and every impl defines them from the same rows.
pub(crate) const FACET_FAILURES: &[FacetFailure] = &[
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

/// The path to the facet traits: `external_path`, else `typekin`'s
/// re-export of `typekin-facet`.
#[derive(Clone)]
pub(crate) struct Facet {
    /// `external_path` as written; `None` for `::typekin::facet`.
    path: Option<Path>,
}

/// Lossless primitive targets in `Num::items()` order at each pointer width.
/// `From` and the facet descriptor read the same selection.
const TARGET_COUNT: usize = N::TABLE.len() + F::TABLE.len();

#[derive(PartialEq)]
pub(crate) struct Conversions([[bool; TARGET_COUNT]; Width::COUNT]);

impl Conversions {
    pub(crate) const NONE: Self = Self([[false; TARGET_COUNT]; Width::COUNT]);

    pub(crate) fn new(selected: impl Fn(Num, Width) -> bool) -> Self {
        return Self(Width::ALL.map(|width| {
            let mut slots = [false; TARGET_COUNT];
            for (slot, target) in slots.iter_mut().zip(Num::items()) {
                *slot = selected(target, width);
            }
            return slots;
        }));
    }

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

    /// One descriptor per distinct selection, behind its pointer widths.
    pub(crate) fn grouped(
        &self
    ) -> impl Iterator<Item = (TokenStream, [bool; TARGET_COUNT])> {
        return by_width_grouped(self.0).into_iter();
    }
}

/// The shared suffix of `IntoUsize` and `conversions::Usize`.
pub(crate) fn primitive_suffix(target: Num) -> String {
    let name = target.name();
    let first = char::from(name.as_bytes()[0]).to_ascii_uppercase();
    return format!("{first}{}", &name[1..]);
}

/// Both the facet renderer and the macro use these exact sets. Match all
/// widths together so even a pointer-dependent alias costs just one path.
pub(crate) static CONVERSION_ALIASES: LazyLock<Vec<(String, Conversions)>> =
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

/// What a family supplies to the base trait's impl.
pub(crate) struct BaseParts<'a> {
    pub(crate) raw: TokenStream,
    pub(crate) error: TokenStream,
    pub(crate) conversions: &'a Conversions,
    pub(crate) try_construct: (Option<TokenStream>, TokenStream),
    pub(crate) raw_body: TokenStream,
}

/// The domain's extremes (ADR 0023). A width with no accepted
/// value contributes no builder call.
pub(crate) struct DomainConsts {
    builders: [TokenStream; Width::COUNT],
}

impl DomainConsts {
    /// Build each distinct pair only once, without validation.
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

    pub(crate) fn builder(
        &self,
        width: Width,
    ) -> TokenStream {
        return self.builders[width.index()].clone();
    }
}

impl Facet {
    fn new(path: Option<&Path>) -> Self {
        return Self {
            path: path.cloned(),
        };
    }

    /// Resolve the facet crate at `external_path` or `::typekin::facet`. Only the
    /// explicit inline mode has no facet to redirect.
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
        return Ok(enabled.then(|| Self::new(path)));
    }

    /// An item of `typekin-proof`. A custom `external_path` provides its own
    /// re-export; otherwise all modes use `::typekin::proof` directly.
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

    /// A module of `typekin-proof` that only expansions use, or an item in it.
    pub(crate) fn internal(
        facet: Option<&Self>,
        name: &str,
    ) -> TokenStream {
        let internal = Self::proof(facet, "internal");
        let name = format_ident!("{name}");
        return quote! { #internal::#name };
    }

    /// `{path}::{name}`, a relative `external_path` anchored where the code is
    /// hidden ([`anchor_path`]).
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

    /// The failure constants: one literal per `FACET_FAILURES` row.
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

    /// The items of the base trait's impl (`Typekin`), inside the family's
    /// impl header.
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
