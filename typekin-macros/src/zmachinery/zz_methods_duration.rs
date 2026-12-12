//! The arithmetic of `duration` (ADR 0035): its operations and the body of
//! their `checked_*` forms, which a type's inherent functions and the
//! runtime's `UnitDuration` defaults (ADR 0038) both are.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};

use crate::zmachinery::zz_lib::Named;

/// An arithmetic operation a `math_*` flag opts into: the operator, its
/// assignment, and its `checked_*` form.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum MathOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl Named for MathOp {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Add, "add"),
        (Self::Sub, "sub"),
        (Self::Mul, "mul"),
        (Self::Div, "div"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = MathOp::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl MathOp {
    /// `Add` and `Sub` take another duration of the type, `Mul` and `Div`
    /// a `u64` factor.
    pub(crate) fn counts_rhs(self) -> bool {
        return matches!(self, Self::Mul | Self::Div);
    }

    /// The operator trait: `Add`.
    pub(crate) fn operator(self) -> Ident {
        let name = match self {
            Self::Add => "Add",
            Self::Sub => "Sub",
            Self::Mul => "Mul",
            Self::Div => "Div",
        };
        return format_ident!("{name}");
    }

    /// The type of the right-hand side: `Self`, or the `u64` factor.
    pub(crate) fn rhs_ty(self) -> TokenStream {
        return match self.counts_rhs() {
            true => quote! { ::core::primitive::u64 },
            false => quote! { Self },
        };
    }

    /// `u64::checked_{op}` of the counts, where `count` is the path of the
    /// function reading a duration's count (`Self::count`).
    pub(crate) fn computed(
        self,
        count: &TokenStream,
    ) -> TokenStream {
        let primitive = format_ident!("checked_{}", self.name());
        let rhs = match self.counts_rhs() {
            true => quote! { __rhs },
            false => quote! { #count(__rhs) },
        };
        return quote! { ::core::primitive::u64::#primitive(#count(self), #rhs) };
    }

    /// The body of `checked_{op}(self, rhs) -> Option<Self>`: `None` where
    /// the count operation has no result or `try_from_count` (a path)
    /// rejects it.
    pub(crate) fn checked_body(
        self,
        count: &TokenStream,
        try_from_count: &TokenStream,
    ) -> TokenStream {
        let computed = self.computed(count);
        return quote! {
            return match #computed {
                ::core::option::Option::Some(__count) => {
                    match #try_from_count(__count) {
                        ::core::result::Result::Ok(__it) => {
                            ::core::option::Option::Some(__it)
                        }
                        ::core::result::Result::Err(_) => {
                            ::core::option::Option::None
                        }
                    }
                }
                ::core::option::Option::None => {
                    ::core::option::Option::None
                }
            };
        };
    }

    /// The doc of `checked_{op}`.
    pub(crate) fn checked_doc(self) -> String {
        return format!(
            " `{}`, or `None` where the count operation has no result or the \
            domain rejects it.",
            self.name()
        );
    }
}
