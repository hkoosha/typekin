//! The methods of a text type, such as `as_str`, `len` and `try_push`.
//!
//! They are traits in the facet module (ADR 0038). Some of them are also
//! written into your own type: those that read, because only there they can be
//! `const` on stable, and `try_push` and `try_push_str`, if they can check only
//! what they add. So they are written once here, and `TextReads` and `TextSite`
//! say what differs.
//!
//! An edit such as `try_push` takes the text, changes the string, and checks it
//! again. If the result is not valid, you get an error, and the old text is
//! gone.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};

use crate::machinery::lib::{
    FnAttrs,
    Named as _,
    Output,
};
#[cfg(test)]
use crate::machinery::names::generated;
use crate::machinery::values::FnName;

/// The methods in groups. Each group is a trait in the facet module.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum TextGroup {
    /// `as_str`.
    Str,
    /// What you can read from any text, such as `len`.
    Read,
    /// What only a `String` has: `capacity` and `into_bytes`.
    StringRead,
    /// The edits, such as `try_push`. Only for a `String`.
    Edit,
}

impl TextGroup {
    /// Whether only a `String` has these methods.
    pub(crate) fn string_only(self) -> bool {
        return matches!(self, Self::StringRead | Self::Edit);
    }
}

/// Where the edits are written, and what differs there.
pub(crate) struct TextSite {
    /// The code that takes the `String` out of `self`.
    pub(crate) take: TokenStream,
    /// The function that makes a checked text again.
    pub(crate) build: TokenStream,
    /// The same if something was only added at the end. Then the beginning is
    /// known to be valid, and only the new part is checked. `base` is the old
    /// length. `None` if everything must be checked.
    pub(crate) appended: Option<TokenStream>,
    /// The error type.
    pub(crate) error: TokenStream,
}

impl TextSite {
    /// `#[track_caller]` for methods that can panic.
    fn track(panics: bool) -> Option<TokenStream> {
        return FnAttrs::of(panics, Output::MustUseType).track_caller;
    }

    /// The name of the edit for a method of `String`: `try_push` for `push`.
    fn name(function: FnName) -> Ident {
        return format_ident!("try_{}", function.name());
    }

    /// One edit. `call` is the method of `String`. `panics` says whether it can
    /// panic, and `appends` whether it only adds something at the end.
    fn edit(
        &self,
        function: FnName,
        parameters: TokenStream,
        call: TokenStream,
        panics: bool,
        appends: bool,
        out: &mut TokenStream,
    ) {
        let name = Self::name(function);
        let track_caller = Self::track(panics);
        let (take, build, error) = (&self.take, &self.build, &self.error);
        let body = match (appends, &self.appended) {
            (true, Some(appended)) => quote! {
                let base = value.len();
                value.#call;
                return #appended;
            },
            _ => quote! {
                value.#call;
                return #build(value);
            },
        };
        out.extend(quote! {
            #[inline(always)]
            #track_caller
            fn #name(self #parameters) -> ::core::result::Result<Self, #error> {
                let mut value = #take;
                #body
            }
        });
    }

    /// Only `try_push` and `try_push_str`. A type can write them itself if it has
    /// a faster way than the facet module.
    pub(crate) fn appends(&self) -> TokenStream {
        let mut out = TokenStream::new();
        self.edit(
            FnName::Push,
            quote! { , character: ::core::primitive::char },
            quote! { push(character) },
            false,
            true,
            &mut out,
        );
        self.edit(
            FnName::PushStr,
            quote! { , text: &::core::primitive::str },
            quote! { push_str(text) },
            false,
            true,
            &mut out,
        );
        return out;
    }

    /// All edits. Only the facet module has them.
    #[cfg(test)]
    pub(crate) fn edits(&self) -> TokenStream {
        let take = &self.take;
        let build = &self.build;
        let error = &self.error;
        let mut out = self.appends();
        self.edit(
            FnName::Insert,
            quote! { , index: ::core::primitive::usize, character: ::core::primitive::char },
            quote! { insert(index, character) },
            true,
            false,
            &mut out,
        );
        self.edit(
            FnName::InsertStr,
            quote! { , index: ::core::primitive::usize, text: &::core::primitive::str },
            quote! { insert_str(index, text) },
            true,
            false,
            &mut out,
        );
        let replace_range = Self::name(FnName::ReplaceRange);
        let range = generated("__R");
        let track_caller = Self::track(true);
        out.extend(quote! {
            #[inline(always)]
            #track_caller
            fn #replace_range<#range>(self, range: #range, text: &::core::primitive::str) -> ::core::result::Result<Self, #error>
            where
                #range: ::core::ops::RangeBounds<::core::primitive::usize>,
            {
                let mut value = #take;
                value.replace_range(range, text);
                return #build(value);
            }
        });
        self.edit(
            FnName::Truncate,
            quote! { , length: ::core::primitive::usize },
            quote! { truncate(length) },
            true,
            false,
            &mut out,
        );
        self.edit(
            FnName::Clear,
            quote! {},
            quote! { clear() },
            false,
            false,
            &mut out,
        );
        let retain = Self::name(FnName::Retain);
        let callback = generated("__F");
        let remove = Self::name(FnName::Remove);
        let pop = Self::name(FnName::Pop);
        out.extend(quote! {
            #[inline(always)]
            fn #retain<#callback>(self, predicate: #callback) -> ::core::result::Result<Self, #error>
            where
                #callback: ::core::ops::FnMut(::core::primitive::char) -> ::core::primitive::bool,
            {
                let mut value = #take;
                value.retain(predicate);
                return #build(value);
            }

            #[inline(always)]
            #track_caller
            fn #remove(self, index: ::core::primitive::usize) -> ::core::result::Result<(Self, ::core::primitive::char), #error> {
                let mut value = #take;
                let removed = value.remove(index);
                return match #build(value) {
                    ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, removed)),
                    ::core::result::Result::Err(error) => ::core::result::Result::Err(error),
                };
            }

            #[inline(always)]
            fn #pop(self) -> ::core::result::Result<(Self, ::core::option::Option<::core::primitive::char>), #error> {
                let mut value = #take;
                let popped = value.pop();
                return match #build(value) {
                    ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, popped)),
                    ::core::result::Result::Err(error) => ::core::result::Result::Err(error),
                };
            }
        });
        return out;
    }
}

/// The methods that only read. They have their own type, because they can be
/// `const` on stable, where the type has them besides the facet module.
pub(crate) struct TextReads<'a> {
    pub(crate) read: &'a TokenStream,
    pub(crate) text: &'a TokenStream,
    pub(crate) visibility: Option<&'a TokenStream>,
    pub(crate) konst: Option<&'a TokenStream>,
}

impl TextReads<'_> {
    /// Writes these methods.
    pub(crate) fn emit(
        &self,
        has: impl Fn(TextGroup) -> bool,
        name: impl Fn(FnName) -> Ident,
        methods: &mut TokenStream,
    ) {
        if has(TextGroup::Str) {
            self.access(
                name(FnName::AsStr),
                quote! { &::core::primitive::str },
                TextGroup::Str,
                methods,
            );
        }
        if has(TextGroup::Read) {
            self.access(
                name(FnName::AsBytes),
                quote! { &[::core::primitive::u8] },
                TextGroup::Read,
                methods,
            );
            self.access(
                name(FnName::Len),
                quote! { ::core::primitive::usize },
                TextGroup::Read,
                methods,
            );
            self.access(
                name(FnName::IsEmpty),
                quote! { ::core::primitive::bool },
                TextGroup::Read,
                methods,
            );
        }
        if has(TextGroup::StringRead) {
            self.access(
                name(FnName::Capacity),
                quote! { ::core::primitive::usize },
                TextGroup::StringRead,
                methods,
            );
        }
    }

    /// One of them. It calls the method of `str` or `String` with the same
    /// name.
    fn access(
        &self,
        name: Ident,
        output: TokenStream,
        group: TextGroup,
        out: &mut TokenStream,
    ) {
        let (read, text, konst, visibility) =
            (self.read, self.text, self.konst, self.visibility);
        let body = match group {
            TextGroup::Str => quote! { #text },
            TextGroup::Read => quote! { (#text).#name() },
            TextGroup::StringRead | TextGroup::Edit => {
                quote! { #read.#name() }
            }
        };
        out.extend(quote! {
            #[must_use]
            #[inline(always)]
            #visibility #konst fn #name(&self) -> #output {
                return #body;
            }
        });
    }
}
