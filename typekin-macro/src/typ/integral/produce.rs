//! `produce = ...`: what an operator returns. Normally `a + b` returns the type
//! itself. With `produce = u32` it returns the plain number. It can also call
//! your function with the number and return the result.

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned;
use syn::{
    Path,
    Token,
    Type,
    parenthesized,
};

use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::{
    MkErr,
    MySpanned,
};
use crate::zmachinery::values::Num;

/// What an operator returns. Only `Self` is checked to be valid.
#[derive(Clone)]
pub(crate) enum Produce {
    /// The type itself. This is the default.
    Type(Span),
    /// The primitive of the type, such as `produce = u32`.
    Raw { num: Num, ty: Ident },
    /// The result of your function, such as
    /// `produce = Meters::new(_) -> Meters`.
    Callback {
        conversion: Box<Path>,
        target: Box<Type>,
    },
}

impl MySpanned for Produce {
    fn my_span(&self) -> Span {
        return match self {
            Self::Type(span) => *span,
            Self::Raw { ty, .. } => ty.span(),
            Self::Callback { conversion, .. } => conversion.span(),
        };
    }
}

impl Default for Produce {
    fn default() -> Self {
        return Self::Type(Span::call_site());
    }
}

impl Parse for Produce {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let conversion = input.parse::<Path>()?;
        if !input.peek(syn::token::Paren) {
            if conversion.is_ident("Self") {
                return Ok(Self::Type(conversion.span()));
            }
            let raw = conversion.get_ident().and_then(|ty| {
                let num = Num::of(ty.to_string())?;
                return Some(Self::Raw {
                    num,
                    ty: ty.clone(),
                });
            });
            return match raw {
                Some(raw) => Ok(raw),
                None => conversion.fail(
                    "produce takes `Self`, its primitive type, or \
                    `conversion(_) -> Type`",
                ),
            };
        }

        let content;
        let _ = parenthesized!(content in input);
        let source = content.parse::<Type>()?;

        if !content.is_empty() {
            return content
                .span()
                .fail("type conversion requires exactly one `_` argument");
        }
        else if !matches!(&source, Type::Infer(_)) {
            return source
                .span()
                .fail("type conversion requires a `_` argument");
        }

        input.parse::<Token![->]>()?;
        let target = input.parse::<Type>()?;

        // `Self(_) -> Self` spells the default and calls nothing.
        if conversion.is_ident("Self") {
            if !matches!(
                crate::zmachinery::lib::peeled(&target),
                Type::Path(it) if it.qself.is_none() && it.path.is_ident("Self")
            ) {
                return target.span().fail(
                    "`Self(_)` outputs the type, so its target is `Self`; \
                    name a conversion for another type: `conversion(_) -> \
                    Type`",
                );
            }
            return Ok(Self::Type(conversion.span()));
        }
        return Ok(Self::Callback {
            conversion: Box::new(conversion),
            target: Box::new(target),
        });
    }
}

impl Produce {
    /// Whether operators return the type itself.
    pub(crate) fn is_self(&self) -> bool {
        return matches!(self, Self::Type(_));
    }

    /// Stops the build if `produce` names another primitive than `raw`, the one
    /// of the type.
    pub(crate) fn check_raw(
        &self,
        raw: Num,
    ) -> syn::Result<()> {
        let Self::Raw { num, ty } = self
        else {
            return Ok(());
        };
        if *num == raw {
            return Ok(());
        }
        return ty.fail(format!(
            "produce = {} names a primitive other than the type's {}; \
            use a callback `conversion(_) -> {}` to convert",
            num.name(),
            raw.name(),
            num.name(),
        ));
    }
}

/// What one operator returns, as code.
pub(crate) struct OperatorOutput {
    /// The type that is returned if nothing fails.
    pub(crate) produced: TokenStream,
    /// Your function, if there is one.
    pub(crate) conversion: Option<TokenStream>,
    /// The error type, if the operator returns a `Result`.
    pub(crate) failure: Option<TokenStream>,
}

impl OperatorOutput {
    /// The return type of the operator.
    pub(crate) fn ty(&self) -> TokenStream {
        let ty = &self.produced;
        return match &self.failure {
            Some(failure) => quote! {
                ::core::result::Result<#ty, #failure>
            },
            None => ty.clone(),
        };
    }

    /// The code that returns the calculated number `raw`, by your function if
    /// there is one. If the operator returns a `Result`, then `raw` is an
    /// `Option`, and `none` is the error if there is no number.
    pub(crate) fn produce(
        &self,
        raw: TokenStream,
        none: &TokenStream,
    ) -> TokenStream {
        let convert = |it: TokenStream| match &self.conversion {
            Some(conversion) => quote! { #conversion(#it) },
            None => it,
        };
        if self.failure.is_none() {
            return convert(raw);
        }
        let produced = convert(quote! { __it });
        return quote! {
            match #raw {
                ::core::option::Option::Some(__it @ _) => {
                    ::core::result::Result::Ok(#produced)
                }
                ::core::option::Option::None => {
                    ::core::result::Result::Err(#none)
                }
            }
        };
    }
}
