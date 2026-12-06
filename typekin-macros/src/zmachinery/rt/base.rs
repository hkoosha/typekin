//! The runtime traits (`with = rt`, ADR 0051): where they are found, the
//! failure messages they carry, the body of the base trait's impl that
//! every family shares, and the published domain constants (`MIN`, `MAX`,
//! `DOMAIN`) the inherent items and `Bounded` are both written from.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use syn::Path;

use crate::zmachinery::zz_flags::KonstFlags;
use crate::zmachinery::zz_lib::{
    Failure,
    Konsts,
    Messages,
};
use crate::zmachinery::zz_runner::MkErr as _;
use crate::zmachinery::zz_values::{
    Width,
    by_width_grouped,
    pointer_width_cfg,
};

/// The `konst_*` flags of the groups the runtime's traits provide under
/// `rt`: those are as `const` as the trait impls, which `konst_rt` decides.
pub(crate) const RUNTIME_KONSTS: &[Konsts] = &[
    Konsts::CoreInt,
    Konsts::CoreFloat,
    Konsts::Map,
    Konsts::TryInto,
    Konsts::TextAccess,
];

/// Under `rt`, an explicit `konst_*` among `konsts` of a group the runtime
/// provides (`RUNTIME_KONSTS`) that disagrees with `konst_rt` is an error
/// at the flag.
pub(crate) fn check_runtime_konsts(
    konsts: &KonstFlags,
    konst_rt: bool,
) -> syn::Result<()> {
    for konst in RUNTIME_KONSTS {
        if let Some((value, span)) = konsts.get(*konst)
            && value != konst_rt
        {
            return span.fail(format!(
                "under `rt`, the runtime's traits provide what `{}` makes \
                `const`, and they are `const` by `konst_rt`",
                konst.flag(),
            ));
        }
    }
    return Ok(());
}

/// One field of the runtime's `Messages`: the failure kind whose literal it
/// holds, its name, and its documentation.
pub(crate) struct RuntimeFailure {
    pub(crate) failure: Failure,
    pub(crate) field: &'static str,
    /// Read by the generator alone (`rt::render`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) doc: &'static str,
}

/// The failure kinds runtime code panics with, in the order of the
/// runtime's `Messages` fields: the generator writes the struct from this
/// table and every `MESSAGES` constant fills it from the same rows.
pub(crate) const RUNTIME_FAILURES: &[RuntimeFailure] = &[
    RuntimeFailure {
        failure: Failure::Value,
        field: "value",
        doc: "Validation rejected a raw value on ingress: \
            `Port: value not in 1..=1023`.",
    },
    RuntimeFailure {
        failure: Failure::Result,
        field: "result",
        doc: "Validation rejected the result of a named operation: \
            `Port: operation result not in 1..=1023`.",
    },
    RuntimeFailure {
        failure: Failure::Map,
        field: "map",
        doc: "Validation rejected `map`'s value: \
            `Port: map result not in 1..=1023`.",
    },
    RuntimeFailure {
        failure: Failure::Overflow,
        field: "overflow",
        doc: "Checked arithmetic overflowed (`next`): \
            `Ticket: arithmetic overflow`.",
    },
    RuntimeFailure {
        failure: Failure::TextIndex,
        field: "text_index",
        doc: "A text edit's index was out of bounds or inside a character, \
            under `enforcement = strict` (`TextEdit::STRICT`).",
    },
    RuntimeFailure {
        failure: Failure::Syntax,
        field: "syntax",
        doc: "A text did not have the type's form (Serde of `bytes`): \
            `DeviceUid: text not 24 hex digits`.",
    },
    RuntimeFailure {
        failure: Failure::HexDigit,
        field: "hex_digit",
        doc: "A character was no hex digit (Serde of `bytes`): \
            `DeviceUid: character not a hex digit`.",
    },
];

/// The runtime a wrapper implements: `rt_path`, else `typekin`'s
/// re-export of `typekin-rt`.
#[derive(Clone)]
pub(crate) struct Rt {
    path: TokenStream,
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

/// `MIN`, `MAX`, and `DOMAIN` (ADR 0043, ADR 0054): the domain as written
/// and, per group of pointer widths that has them, the least and the
/// greatest valid value, built without validation. The inherent constants
/// and the runtime's `Bounded` are both written from it, so they hold the
/// same tokens.
pub(crate) struct DomainConsts {
    domain: String,
    /// `(cfg, least)` per group of pointer widths with the same least.
    least: Vec<(TokenStream, TokenStream)>,
    /// `(cfg, greatest)` per group of pointer widths with the same
    /// greatest.
    greatest: Vec<(TokenStream, TokenStream)>,
    /// The `cfg` of the pointer widths that have bounds; `None` for none.
    widths: Option<TokenStream>,
}

impl DomainConsts {
    /// Why an explicit `with = domain_consts` has nothing to publish.
    pub(crate) const NO_DOMAIN: &str = "`domain_consts` publishes the \
        domain, but there is none; add a `domain` or remove `with = \
        domain_consts`";

    /// Why `MIN` and `MAX` cannot be found: `cause`, then the remedy for
    /// the flag as set (`explicit`: `with = domain_consts`).
    pub(crate) fn refusal(
        cause: &str,
        explicit: bool,
    ) -> String {
        let remedy = match explicit {
            true => {
                "replace `with = domain_consts` by `without = domain_consts`"
            }
            false => "add `without = domain_consts`",
        };
        return format!(
            "`MIN` and `MAX` need the smallest and the largest valid value at \
            expansion time, but {cause}; {remedy}"
        );
    }

    /// The constants of `domain`, with the least and the greatest valid
    /// value at each pointer width (`None` where the domain admits nothing
    /// there), each written by `build` once per distinct value.
    pub(crate) fn new<T: Copy + PartialEq>(
        domain: String,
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

    /// The inherent constants, under the family's names.
    pub(crate) fn inherent(
        &self,
        domain: &Ident,
        min: &Ident,
        max: &Ident,
    ) -> TokenStream {
        let text = &self.domain;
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
            /// The domain, as written.
            pub const #domain: &'static str = #text;
            #bounds
        };
    }
}

impl Rt {
    fn new(path: Option<&Path>) -> Self {
        let path = match path {
            Some(path) => quote! { #path },
            None => quote! { ::typekin::rt },
        };
        return Self { path };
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

    /// The `MESSAGES` constant: one literal per `RUNTIME_FAILURES` row.
    fn messages(
        &self,
        messages: &Messages,
    ) -> TokenStream {
        let ty = self.item("Messages");
        let fields = RUNTIME_FAILURES.iter().map(|row| {
            let field = format_ident!("{}", row.field);
            let literal = messages.panic(row.failure);
            return quote! { #field: #literal };
        });
        return quote! {
            const MESSAGES: #ty = #ty {
                #(#fields,)*
            };
        };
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
        let messages = self.messages(messages);
        return quote! {
            type Raw = #raw;
            type Error = #error;

            #messages

            #[inline(always)]
            #track_caller
            fn try_construct(
                it: #raw,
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
    /// have bounds: `header(path, items)` writes the family's impl of the
    /// trait at `path`. Never a `const impl`: the trait has no function.
    pub(crate) fn bounded(
        &self,
        consts: &DomainConsts,
        header: impl FnOnce(TokenStream, TokenStream) -> TokenStream,
    ) -> TokenStream {
        let Some(widths) = &consts.widths
        else {
            return TokenStream::new();
        };
        let text = &consts.domain;
        let bounds = consts.bounds(
            [
                TokenStream::new(),
                TokenStream::new(),
            ],
            &format_ident!("MIN"),
            &format_ident!("MAX"),
        );
        let items = quote! {
            const DOMAIN: &'static str = #text;
            #bounds
        };
        let implementation = header(self.item("Bounded"), items);
        return quote! {
            #widths
            #implementation
        };
    }
}
