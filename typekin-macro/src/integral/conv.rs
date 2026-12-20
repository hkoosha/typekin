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

use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::{
    MkErr,
    MySpanned,
};
use crate::zmachinery::zz_values::Num;

/// What an operator outputs (`produce`): the wrapper, its primitive, or a
/// callback's type. The last two receive the operation's raw result, never
/// validated as `Self`.
#[derive(Clone)]
pub(crate) enum Produce {
    /// `Self`, the default: the result, validated as the wrapper.
    Wrapper(Span),
    /// The wrapper's primitive by name (`produce = f64`): the raw result
    /// itself.
    Raw { num: Num, ty: Ident },
    /// `conversion(_) -> target`: the callback on the raw result.
    Callback {
        conversion: Box<Path>,
        target: Box<Type>,
    },
}

impl MySpanned for Produce {
    fn my_span(&self) -> Span {
        return match self {
            Self::Wrapper(span) => *span,
            Self::Raw { ty, .. } => ty.span(),
            Self::Callback { conversion, .. } => conversion.span(),
        };
    }
}

impl Default for Produce {
    fn default() -> Self {
        return Self::Wrapper(Span::call_site());
    }
}

impl Parse for Produce {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let conversion = input.parse::<Path>()?;
        if !input.peek(syn::token::Paren) {
            if conversion.is_ident("Self") {
                return Ok(Self::Wrapper(conversion.span()));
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
                    "produce takes `Self`, the wrapper's primitive type, or \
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
                crate::zmachinery::zz_lib::peeled(&target),
                Type::Path(it) if it.qself.is_none() && it.path.is_ident("Self")
            ) {
                return target.span().fail(
                    "`Self(_)` outputs the wrapper, so its target is `Self`; \
                    name a conversion for another type: `conversion(_) -> \
                    Type`",
                );
            }
            return Ok(Self::Wrapper(conversion.span()));
        }
        return Ok(Self::Callback {
            conversion: Box::new(conversion),
            target: Box::new(target),
        });
    }
}

impl Produce {
    pub(crate) fn is_self(&self) -> bool {
        return matches!(self, Self::Wrapper(_));
    }

    /// Rejects a primitive other than the wrapper's own, `raw`.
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
            "produce = {} names a primitive other than the wrapper's {}; \
            use a callback `conversion(_) -> {}` to convert",
            num.name(),
            raw.name(),
            num.name(),
        ));
    }
}

#[derive(Clone)]
pub(crate) struct OperatorOutput {
    cfg: Produce,
    ty: TokenStream,
    /// The callback on the raw result; `None` outputs it as it is.
    conversion: Option<TokenStream>,
    /// The error in the output when the operator's form passes a failure on
    /// instead of panicking: `Option<Raw>`.
    failure: Option<TokenStream>,
}

impl OperatorOutput {
    pub(crate) fn of(
        configuration: &Produce,
        ty: TokenStream,
        conversion: Option<TokenStream>,
        failure: Option<TokenStream>,
    ) -> Self {
        return Self {
            cfg: configuration.clone(),
            ty,
            conversion,
            failure,
        };
    }

    /// The output type: the produced type, in a `Result` when operations
    /// report failure.
    pub(crate) fn ty(&self) -> TokenStream {
        let ty = &self.ty;
        return match &self.failure {
            Some(failure) => quote! {
                ::core::result::Result<#ty, #failure>
            },
            None => ty.clone(),
        };
    }

    /// `raw`, the operation's raw result, as it is or through the callback,
    /// never validated as `Self`: the target validates. Where the form
    /// passes failures on, `raw` is an `Option`, and a missing result is
    /// the error `none`.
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

impl MySpanned for OperatorOutput {
    fn my_span(&self) -> Span {
        return self.cfg.my_span();
    }
}
