//! The runtime traits (`with = rt`, ADR 0038): where they are found, the
//! failure messages they carry, the body of the base trait's impl that
//! every family shares, and the published domain constants (`MIN`, `MAX`,
//! `DOMAIN`) the inherent items and `Bounded` are both written from.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use syn::Path;

use crate::zmachinery::zz_hide::{
    Callers,
    Imports,
};
use crate::zmachinery::zz_lib::{
    Failure,
    Messages,
};
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::MkErr as _;
use crate::zmachinery::zz_values::{
    Width,
    by_width_grouped,
    pointer_width_cfg,
};

/// One of the base trait's failure constants: the failure kind whose literal
/// it holds, its name, and its documentation.
pub(crate) struct RuntimeFailure {
    pub(crate) failure: Failure,
    pub(crate) name: &'static str,
    /// Read by the generator alone (`rt::render`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) doc: &'static str,
}

/// The failure kinds runtime code panics with, each a `&'static str`
/// constant of the base trait (ADR 0038): the generator declares them from
/// this table and every impl defines them from the same rows.
pub(crate) const RUNTIME_FAILURES: &[RuntimeFailure] = &[
    RuntimeFailure {
        failure: Failure::Value,
        name: "FAILURE_VALUE",
        doc: "Validation rejected a raw value on ingress: \
            `Port: value not in 1..=1023`.",
    },
    RuntimeFailure {
        failure: Failure::Result,
        name: "FAILURE_RESULT",
        doc: "Validation rejected the result of a named operation: \
            `Port: operation result not in 1..=1023`.",
    },
    RuntimeFailure {
        failure: Failure::Map,
        name: "FAILURE_MAP",
        doc: "Validation rejected `map`'s value: \
            `Port: map result not in 1..=1023`.",
    },
    RuntimeFailure {
        failure: Failure::Overflow,
        name: "FAILURE_OVERFLOW",
        doc: "Checked arithmetic overflowed (`next`): \
            `Ticket: arithmetic overflow`.",
    },
    RuntimeFailure {
        failure: Failure::DivisionByZero,
        name: "FAILURE_DIVISION_BY_ZERO",
        doc: "Checked division had a zero divisor (`/` and `%` of \
            `sequential`): `Ticket: division by zero`.",
    },
    RuntimeFailure {
        failure: Failure::Syntax,
        name: "FAILURE_SYNTAX",
        doc: "A text did not have the type's form (Serde of a bitflag \
            value): `PermValue: text not Perm names and hex bits`.",
    },
];

/// The runtime a wrapper implements: `rt_path`, else `typekin`'s
/// re-export of `typekin-rt`.
#[derive(Clone)]
pub(crate) struct Rt {
    path: TokenStream,
    /// What the path needs from the caller's names ([`Callers::path`]).
    callers: Callers,
}

/// What a family supplies to the base trait's impl: the raw type, the error
/// of `try_construct`, and the bodies of `try_construct(it)` and
/// `raw(self)`, each with its `#[track_caller]` when it can panic.
pub(crate) struct BaseParts {
    pub(crate) raw: TokenStream,
    pub(crate) error: TokenStream,
    pub(crate) try_construct: (Option<TokenStream>, TokenStream),
    pub(crate) raw_body: TokenStream,
}

/// `MIN`, `MAX`, and `DOMAIN` (ADR 0023): the domain as written, where
/// there is one, and, per group of pointer widths that has them, the least
/// and the greatest valid value, built without validation. The inherent
/// constants and the runtime's `Bounded` are both written from it, so they
/// hold the same tokens.
pub(crate) struct DomainConsts {
    /// The domain as written; `None` without a domain.
    domain: Option<String>,
    /// `(cfg, least)` per group of pointer widths with the same least.
    least: Vec<(TokenStream, TokenStream)>,
    /// `(cfg, greatest)` per group of pointer widths with the same
    /// greatest.
    greatest: Vec<(TokenStream, TokenStream)>,
    /// The `cfg` of the pointer widths that have bounds; `None` for none.
    widths: Option<TokenStream>,
}

impl DomainConsts {
    /// Why an explicit `with = domain_consts` cannot publish `MIN` and
    /// `MAX`: `cause`, then the remedy. Without it the constants are left
    /// out.
    pub(crate) fn refusal(cause: &str) -> String {
        return format!(
            "`MIN` and `MAX` need the smallest and the largest valid value at \
            expansion time, but {cause}; replace `with = domain_consts` by \
            `without = domain_consts`"
        );
    }

    /// The constants of `domain` (`None` without one), with the least and
    /// the greatest valid value at each pointer width (`None` where nothing
    /// is valid there), each written by `build` once per distinct value.
    pub(crate) fn new<T: Copy + PartialEq>(
        domain: Option<String>,
        hulls: [Option<(T, T)>; Width::COUNT],
        build: impl Fn(T) -> TokenStream,
    ) -> Self {
        let widths = pointer_width_cfg(|width| hulls[width.index()].is_some());
        let grouped = |values| {
            return by_width_grouped(values)
                .into_iter()
                .filter_map(|(cfg, value)| Some((cfg, build(value?))))
                .collect();
        };
        return Self {
            domain,
            least: grouped(hulls.map(|it| it.map(|(least, _)| least))),
            greatest: grouped(hulls.map(|it| it.map(|(_, greatest)| greatest))),
            widths,
        };
    }

    /// `MIN` and `MAX`, each behind its pointer widths, introduced by
    /// `lead` (attributes and visibility).
    fn bounds(
        &self,
        lead: [TokenStream; 2],
        min: &Ident,
        max: &Ident,
    ) -> TokenStream {
        let [
            min_lead,
            max_lead,
        ] = lead;
        let least = self.least.iter().map(|(cfg, value)| {
            return quote! {
                #cfg
                #min_lead const #min: Self = #value;
            };
        });
        let greatest = self.greatest.iter().map(|(cfg, value)| {
            return quote! {
                #cfg
                #max_lead const #max: Self = #value;
            };
        });
        return quote! {
            #(#least)*
            #(#greatest)*
        };
    }

    /// The inherent constants, under the family's names: `DOMAIN` only
    /// where there is a domain.
    pub(crate) fn inherent(
        &self,
        domain: &Ident,
        min: &Ident,
        max: &Ident,
    ) -> TokenStream {
        let text = self.domain.as_ref().map(|text| {
            return quote! {
                /// The domain, as written.
                pub const #domain: &'static ::core::primitive::str = #text;
            };
        });
        let bounds = self.bounds(
            [
                quote! {
                    #[doc = " The smallest valid value."]
                    pub
                },
                quote! {
                    #[doc = " The largest valid value."]
                    pub
                },
            ],
            min,
            max,
        );
        return quote! {
            #text
            #bounds
        };
    }
}

impl Rt {
    fn new(path: Option<&Path>) -> Self {
        return match path {
            Some(path) => Self {
                path: quote! { #path },
                callers: Callers::path(path),
            },
            None => Self {
                path: quote! { ::typekin::rt },
                callers: Callers::default(),
            },
        };
    }

    /// What reaching the runtime needs from the caller's names: a relative
    /// `rt_path` resolves where it was written.
    pub(crate) fn imports(&self) -> Imports {
        return self.callers().imports();
    }

    /// The caller's names a relative `rt_path` needs.
    pub(crate) fn callers(&self) -> Callers {
        return self.callers.clone();
    }

    /// The runtime of `with = rt` (`enabled`), at `path` (`rt_path`) or
    /// `::typekin::rt`; `rt_path` without `with = rt` is an error at it.
    pub(crate) fn of(
        enabled: bool,
        path: Option<&Path>,
    ) -> syn::Result<Option<Self>> {
        if let Some(path) = path
            && !enabled
        {
            return path.fail("`rt_path` needs `with = rt`");
        }
        return Ok(enabled.then(|| Self::new(path)));
    }

    /// `{path}::{name}`.
    pub(crate) fn item(
        &self,
        name: &str,
    ) -> TokenStream {
        let path = &self.path;
        let name = format_ident!("{name}");
        return quote! { #path::#name };
    }

    /// The failure constants: one literal per `RUNTIME_FAILURES` row.
    fn failures(messages: &Messages) -> TokenStream {
        return RUNTIME_FAILURES
            .iter()
            .map(|row| {
                let name = format_ident!("{}", row.name);
                let literal = messages.panic(row.failure);
                return quote! { const #name: &'static ::core::primitive::str = #literal; };
            })
            .collect();
    }

    /// The items of the base trait's impl (`Typekin`), inside the family's
    /// impl header.
    pub(crate) fn base_items(
        &self,
        parts: BaseParts,
        messages: &Messages,
    ) -> TokenStream {
        let BaseParts {
            raw,
            error,
            try_construct: (track_caller, try_construct),
            raw_body,
        } = parts;
        let messages = Self::failures(messages);
        return quote! {
            type Raw = #raw;
            type Error = #error;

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

    /// The runtime's `Bounded` over `consts`, at the pointer widths that
    /// have bounds, where there is a domain (the trait requires `DOMAIN`):
    /// `header(path, items)` writes the family's impl of the trait at
    /// `path`. Never a `const impl`: the trait has no function.
    pub(crate) fn bounded(
        &self,
        consts: &DomainConsts,
        header: impl FnOnce(TokenStream, TokenStream) -> TokenStream,
    ) -> TokenStream {
        let (Some(widths), Some(text)) = (&consts.widths, &consts.domain)
        else {
            return TokenStream::new();
        };
        let bounds = consts.bounds(
            [
                TokenStream::new(),
                TokenStream::new(),
            ],
            &format_ident!("MIN"),
            &format_ident!("MAX"),
        );
        let items = quote! {
            const DOMAIN: &'static ::core::primitive::str = #text;
            #bounds
        };
        let implementation = header(self.item("Bounded"), items);
        return quote! {
            #widths
            #implementation
        };
    }
}
