//! The methods of a text type, such as `as_str`, `len` and `try_push`.
//!
//! Like those of a bitflag, they are needed twice: as methods of your own type,
//! and as traits in the facet crate (ADR 0038). They are written once here, and
//! `TextSite` says what differs.
//!
//! An edit such as `try_push` takes the text, changes the string, and checks it
//! again. If the result is not valid, you get an error, and the old text is
//! gone.

use proc_macro2::{
    Ident,
    TokenStream,
};

use crate::zmachinery::lib::{
    FnAttrs,
    Form,
    Output,
};
use crate::zmachinery::quote::{
    quote,
    quote_into,
};
use crate::zmachinery::values::FnName;

/// The methods in groups. Each group is a trait in the facet crate.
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

/// Where the methods are written, and what differs there.
pub(crate) struct TextSite {
    /// The code that takes the `String` out of `self`.
    pub(crate) take: TokenStream,
    /// The code that borrows the `String`.
    pub(crate) read: TokenStream,
    /// The code that returns the text as `&str`.
    pub(crate) text: TokenStream,
    /// The function that makes a checked text again.
    pub(crate) build: TokenStream,
    /// The same if something was only added at the end. Then the beginning is
    /// known to be valid, and only the new part is checked. `__base` is the old
    /// length. `None` if everything must be checked.
    pub(crate) appended: Option<TokenStream>,
    /// The error type.
    pub(crate) error: TokenStream,
    /// `pub`, or nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    /// `const` for `into_bytes`, or nothing.
    pub(crate) konst: Option<TokenStream>,
    /// `const` for all other methods that only read.
    pub(crate) access_konst: Option<TokenStream>,
    /// The path of `Vec`.
    pub(crate) vec: TokenStream,
}

impl TextSite {
    /// `#[track_caller]` for methods that can panic.
    fn track(panics: bool) -> Option<TokenStream> {
        return FnAttrs::of(panics, Output::MustUseType).track_caller;
    }

    /// One edit. `call` is the method of `String`. `panics` says whether it can
    /// panic, and `appends` whether it only adds something at the end.
    fn edit(
        &self,
        name: Ident,
        parameters: TokenStream,
        call: TokenStream,
        panics: bool,
        appends: bool,
        out: &mut TokenStream,
    ) {
        let track_caller = Self::track(panics);
        let (take, build, error, visibility) =
            (&self.take, &self.build, &self.error, &self.visibility);
        let body = match (appends, &self.appended) {
            (true, Some(appended)) => quote! {
                let __base = __value.len();
                __value.#call;
                return #appended;
            },
            _ => quote! {
                __value.#call;
                return #build(__value);
            },
        };
        quote_into! { out =>
            #[inline(always)]
            #track_caller
            #visibility fn #name(self #parameters) -> ::core::result::Result<Self, #error> {
                let mut __value = #take;
                #body
            }
        }
    }

    /// `try_push` and `try_push_str`.
    fn appending_edits(
        &self,
        name: impl Fn(FnName) -> Ident,
        out: &mut TokenStream,
    ) {
        self.edit(
            name(FnName::Push),
            quote! { , __character: ::core::primitive::char },
            quote! { push(__character) },
            false,
            true,
            out,
        );
        self.edit(
            name(FnName::PushStr),
            quote! { , __text: &::core::primitive::str },
            quote! { push_str(__text) },
            false,
            true,
            out,
        );
    }

    /// Only these two. A type can write them itself if it has a faster way than
    /// the facet crate.
    pub(crate) fn appends(
        &self,
        name: impl Fn(Form, FnName) -> Ident,
    ) -> TokenStream {
        let mut methods = TokenStream::new();
        self.appending_edits(|it| name(Form::Try, it), &mut methods);
        return methods;
    }

    /// All edits.
    fn edits(
        &self,
        name: impl Fn(FnName) -> Ident,
        out: &mut TokenStream,
    ) {
        let take = &self.take;
        let build = &self.build;
        let error = &self.error;
        let visibility = &self.visibility;
        self.appending_edits(&name, out);
        self.edit(
            name(FnName::Insert),
            quote! { , __index: ::core::primitive::usize, __character: ::core::primitive::char },
            quote! { insert(__index, __character) },
            true,
            false,
            out,
        );
        self.edit(
            name(FnName::InsertStr),
            quote! { , __index: ::core::primitive::usize, __text: &::core::primitive::str },
            quote! { insert_str(__index, __text) },
            true,
            false,
            out,
        );
        let replace_range = name(FnName::ReplaceRange);
        let track_caller = Self::track(true);
        quote_into! { out =>
            #[inline(always)]
            #track_caller
            #visibility fn #replace_range<__R>(self, __range: __R, __text: &::core::primitive::str) -> ::core::result::Result<Self, #error>
            where
                __R: ::core::ops::RangeBounds<::core::primitive::usize>,
            {
                let mut __value = #take;
                __value.replace_range(__range, __text);
                return #build(__value);
            }
        }
        self.edit(
            name(FnName::Truncate),
            quote! { , __length: ::core::primitive::usize },
            quote! { truncate(__length) },
            true,
            false,
            out,
        );
        self.edit(
            name(FnName::Clear),
            quote! {},
            quote! { clear() },
            false,
            false,
            out,
        );
        let retain = name(FnName::Retain);
        let remove = name(FnName::Remove);
        let pop = name(FnName::Pop);
        quote_into! { out =>
            #[inline(always)]
            #visibility fn #retain<__F>(self, __predicate: __F) -> ::core::result::Result<Self, #error>
            where
                __F: ::core::ops::FnMut(::core::primitive::char) -> ::core::primitive::bool,
            {
                let mut __value = #take;
                __value.retain(__predicate);
                return #build(__value);
            }

            #[inline(always)]
            #track_caller
            #visibility fn #remove(self, __index: ::core::primitive::usize) -> ::core::result::Result<(Self, ::core::primitive::char), #error> {
                let mut __value = #take;
                let __removed = __value.remove(__index);
                return match #build(__value) {
                    ::core::result::Result::Ok(__value @ _) => ::core::result::Result::Ok((__value, __removed)),
                    ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(__error),
                };
            }

            #[inline(always)]
            #visibility fn #pop(self) -> ::core::result::Result<(Self, ::core::option::Option<::core::primitive::char>), #error> {
                let mut __value = #take;
                let __popped = __value.pop();
                return match #build(__value) {
                    ::core::result::Result::Ok(__value @ _) => ::core::result::Result::Ok((__value, __popped)),
                    ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(__error),
                };
            }
        }
    }

    /// All methods of the groups for which `has` returns `true`.
    pub(crate) fn methods(
        &self,
        has: impl Fn(TextGroup) -> bool,
        name: impl Fn(Form, FnName) -> Ident,
    ) -> TokenStream {
        let mut methods = TokenStream::new();
        if has(TextGroup::Edit) {
            self.edits(|it| name(Form::Try, it), &mut methods);
        }
        let name = |it| name(Form::Regular, it);
        if has(TextGroup::StringRead) {
            let into_bytes = name(FnName::IntoBytes);
            let take = &self.take;
            let visibility = &self.visibility;
            let konst = &self.konst;
            let vec = &self.vec;
            quote_into! { &mut methods =>
                #[must_use]
                #[inline(always)]
                #visibility #konst fn #into_bytes(self) -> #vec<::core::primitive::u8> {
                    return #take.#into_bytes();
                }
            }
        }
        TextReads {
            read: &self.read,
            text: &self.text,
            visibility: self.visibility.as_ref(),
            konst: self.access_konst.as_ref(),
        }
        .emit(has, name, &mut methods);
        return methods;
    }
}

/// The methods that only read. They have their own type, because they can be
/// `const` on stable, but `into_bytes` can't.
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
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #visibility #konst fn #name(&self) -> #output {
                return #body;
            }
        }
    }
}
