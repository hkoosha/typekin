//! Small helpers for text, errors and lists, and for running a macro.

use std::collections::BTreeSet;
use std::fmt::Display;

use proc_macro2::Span;
use quote::ToTokens;
use syn::Error;
use syn::parse::Parse;
use syn::spanned::Spanned;

/// Parses `attr` and `item`, then expands them; an error becomes
/// `compile_error!`.
pub(crate) fn expand<C, I>(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    ekran: fn(C, I) -> syn::Result<proc_macro2::TokenStream>,
) -> proc_macro::TokenStream
where
    C: Parse,
    I: Parse,
{
    let attr = match syn::parse::<C>(attr) {
        Ok(it) => it,
        Err(error) => return error.into_compile_error().into(),
    };
    let item = match syn::parse::<I>(item) {
        Ok(it) => it,
        Err(error) => return error.into_compile_error().into(),
    };
    return ekran(attr, item)
        .unwrap_or_else(|it| it.to_compile_error())
        .into();
}

// -------------------------------------

/// The name in snake case: `HTTPServer` becomes `http_server`. An underscore
/// stays, so `My_Type` becomes `my__type`. That is intended.
pub(crate) fn snake_case_of(it: &str) -> String {
    // AI generated, whatever.
    let it = it.strip_prefix("r#").unwrap_or(it);
    let chars = it.chars().vec();
    let mut result = String::with_capacity(it.len());

    for (i, &c) in chars.iter().enumerate() {
        if !c.is_uppercase() {
            result.push(c);
            continue;
        }
        // In `HTTPServer`, the last letter of `HTTPS` starts a new word.
        let ends_capitals =
            chars.get(i + 1).is_some_and(|next| next.is_lowercase());
        if i > 0 && (!chars[i - 1].is_uppercase() || ends_capitals) {
            result.push('_');
        }
        result.extend(c.to_lowercase().next());
    }

    return result;
}

/// The code as text without spaces, such as `Option<u8>` or `a::B`.
pub(crate) fn spelled(tokens: impl ToTokens) -> String {
    return tokens.to_token_stream().to_string().replace(' ', "");
}

// -------------------------------------

/// Where something is in your code. It is like `Spanned` of `syn`, but that one
/// can't be implemented for our own types.
pub(crate) trait MySpanned {
    /// Its place in your code.
    fn my_span(&self) -> Span;
}

impl<S: Spanned> MySpanned for S {
    fn my_span(&self) -> Span {
        return self.span();
    }
}

/// Makes errors that point to your code: `name.fail("unknown flag")`.
pub(crate) trait MkErr {
    /// An error as `Err`, ready to be returned.
    fn fail<T>(
        &self,
        msg: impl Display,
    ) -> Result<T, Error> {
        return Err(self.errorful(msg));
    }

    /// The error itself.
    fn errorful(
        &self,
        msg: impl Display,
    ) -> Error;
}

impl<U: MySpanned> MkErr for U {
    fn errorful(
        &self,
        msg: impl Display,
    ) -> Error {
        return Error::new(self.my_span(), msg);
    }
}

// -------------------------------------

/// `it.vec()` is short for `it.collect::<Vec<_>>()`, and `it.set()` for a
/// `BTreeSet`.
pub(crate) trait ToCollection<T> {
    fn vec(self) -> Vec<T>;

    fn set(self) -> BTreeSet<T>
    where
        T: Ord;
}

impl<I, T> ToCollection<T> for I
where
    I: IntoIterator<Item = T>,
{
    fn vec(self) -> Vec<T> {
        return self.into_iter().collect();
    }

    fn set(self) -> BTreeSet<T>
    where
        T: Ord,
    {
        return self.into_iter().collect();
    }
}
