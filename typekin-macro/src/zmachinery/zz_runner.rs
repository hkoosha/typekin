use std::collections::BTreeSet;
use std::fmt::Display;

use proc_macro2::Span;
use quote::ToTokens;
use syn::Error;
use syn::spanned::Spanned;

pub(crate) fn snake_case_of(it: &str) -> String {
    // AI generated, whatever.
    let it = it.strip_prefix("r#").unwrap_or(it);
    let mut result = String::with_capacity(it.len());
    let chars = it.chars().vec();

    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !chars[i - 1].is_uppercase() {
                result.push('_');
            }
            else if i > 0
                && chars[i - 1].is_uppercase()
                && let Some(&next) = chars.get(i + 1)
                && next.is_lowercase()
            {
                result.push('_');
            }

            result.push(c.to_lowercase().next().unwrap());
        }
        else {
            result.push(c);
        }
    }

    result
}

/// Tokens as written, without token spacing: `Option<u8>`, `a::B`.
pub(crate) fn spelled(tokens: impl ToTokens) -> String {
    return tokens.to_token_stream().to_string().replace(' ', "");
}

// -------------------------------------

pub(crate) trait MySpanned {
    fn my_span(&self) -> Span;
}

impl<S: Spanned> MySpanned for S {
    fn my_span(&self) -> Span {
        return self.span();
    }
}

pub(crate) trait MkErr {
    fn fail<T>(
        &self,
        msg: impl Display,
    ) -> Result<T, Error> {
        return Err(self.errorful(msg));
    }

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
