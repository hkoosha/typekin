//! The runtime traits (`with = rt`, ADR 0051): where they are found, the
//! failure messages they carry, and the body of the base trait's impl that
//! every family shares.

use proc_macro2::TokenStream;
use quote::{
    format_ident,
    quote,
};
use syn::Path;

use crate::zz_flags::KonstFlags;
use crate::zz_lib::{
    Failure,
    Konsts,
    Messages,
};
use crate::zz_runner::MkErr as _;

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
    /// Read by the generator alone (`zz_rt_gen`).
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

impl Rt {
    pub(crate) fn new(path: Option<&Path>) -> Self {
        let path = match path {
            Some(path) => quote! { #path },
            None => quote! { ::typekin::rt },
        };
        return Self { path };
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
}
