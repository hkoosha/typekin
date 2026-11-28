use proc_macro2::{
    Span,
    TokenStream,
};
use quote::quote;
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
    parse_quote,
};

use crate::zz_runner::{
    MkErr,
    MySpanned,
};

#[derive(Clone)]
pub(crate) struct SelfConverter {
    pub(crate) conversion: Path,
    pub(crate) target: Type,
}

impl MySpanned for SelfConverter {
    fn my_span(&self) -> Span {
        return self.conversion.span();
    }
}

impl Default for SelfConverter {
    fn default() -> Self {
        return Self {
            conversion: parse_quote! { Self },
            target: parse_quote! { Self },
        };
    }
}

impl Parse for SelfConverter {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let conversion = input.parse::<Path>()?;
        if conversion.is_ident("Self") && !input.peek(syn::token::Paren) {
            return Ok(Self::default());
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

        return Ok(Self { conversion, target });
    }
}

impl SelfConverter {
    pub(crate) fn is_self(&self) -> bool {
        return self.conversion.is_ident("Self");
    }
}

#[derive(Clone)]
pub(crate) struct OperatorOutput {
    cfg: SelfConverter,
    ty: TokenStream,
    conversion: TokenStream,
    /// The error in the output when the operator's form passes a failure on
    /// instead of panicking: `Option<Raw>`.
    failure: Option<TokenStream>,
}

impl OperatorOutput {
    pub(crate) fn of(
        configuration: &SelfConverter,
        ty: TokenStream,
        conversion: TokenStream,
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

    /// The callback on `raw`, the operation's raw result, never validated as
    /// `Self`: the target validates. Where the form passes failures on,
    /// `raw` is an `Option`, and a missing result is the error `none`.
    pub(crate) fn produce(
        &self,
        raw: TokenStream,
        none: &TokenStream,
    ) -> TokenStream {
        let conversion = &self.conversion;
        if self.failure.is_none() {
            return quote! { #conversion(#raw) };
        }
        return quote! {
            match #raw {
                ::core::option::Option::Some(it) => {
                    ::core::result::Result::Ok(#conversion(it))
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
