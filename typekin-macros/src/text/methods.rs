//! The text family's methods (ADR 0038, phase 7; ADR 0031): the reads of
//! every owner (`as_str` … `is_empty`), a `String`'s own reads (`capacity`,
//! `into_bytes`), and its consuming checked edits (`try_push` …
//! `try_pop`), written once for both sites. A type without `external` gets them as
//! inherent functions (`text/maker.rs`), as far as its owner has them.
//! `typekin-facet` holds them as the default methods of `Text`, `TextString`,
//! and `TextEdit` (`facet::render`). The stable facet mode also keeps the
//! borrowed reads inherent wherever they are const (ADR 0041).

use proc_macro2::{
    Ident,
    TokenStream,
};

use crate::zmachinery::zz_lib::{
    FnAttrs,
    Form,
    Output,
};
use crate::zmachinery::zz_quote::{
    quote,
    quote_into,
};
use crate::zmachinery::zz_values::FnName;

/// The facet trait a method belongs to.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum TextGroup {
    /// `as_str`, which `Text` requires.
    Str,
    /// `Text`: the reads of every owner.
    Read,
    /// `TextString`: the reads only a `String` has.
    StringRead,
    /// `TextEdit`: the consuming checked edits of a `String`.
    Edit,
}

impl TextGroup {
    /// Whether only a `String` has the group's methods.
    pub(crate) fn string_only(self) -> bool {
        return matches!(self, Self::StringRead | Self::Edit);
    }
}

/// Where the methods are written, and how they reach the value there.
pub(crate) struct TextSite {
    /// The `String`, moved out of `self`.
    pub(crate) take: TokenStream,
    /// The `String`, borrowed in a read, which takes `&self`.
    pub(crate) read: TokenStream,
    /// The value as `&str`, in a read, which takes `&self`.
    pub(crate) text: TokenStream,
    /// The validated rebuild of a `String`: `Self::try_make`.
    pub(crate) build: TokenStream,
    /// The rebuild after an append where it checks only the appended part:
    /// an expression over `__value`, the `String`, whose first `__base`
    /// bytes were the text of `self`, giving the `Result`. `None` rebuilds
    /// by `build`. Only an appending edit, which consumed a valid `self`
    /// and measured `__base` itself, may use it.
    pub(crate) appended: Option<TokenStream>,
    /// The error of the edits.
    pub(crate) error: TokenStream,
    /// `pub` for an inherent function; nothing for a trait method.
    pub(crate) visibility: Option<TokenStream>,
    /// The `const` of `into_bytes` and of the other reads.
    pub(crate) konst: Option<TokenStream>,
    pub(crate) access_konst: Option<TokenStream>,
    /// `Vec`, from `std` or `alloc`.
    pub(crate) vec: TokenStream,
}

impl TextSite {
    /// `#[track_caller]` where the `String` operation can panic.
    fn track(panics: bool) -> Option<TokenStream> {
        return FnAttrs::of(panics, Output::MustUseType).track_caller;
    }

    /// An edit: the `String` taken, `call` on it, then rebuilt. `panics`:
    /// whether `call` panics on its index; `appends`: whether `call` only
    /// appends, so the site's `appended` rebuild applies.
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

    /// The appending edits (`try_push`, `try_push_str`), which rebuild
    /// through the site's `appended` where it has one.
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

    /// The appending edits alone, for a wrapper that overrides the
    /// facet's defaults with its own `appended` rebuild.
    pub(crate) fn appends(
        &self,
        name: impl Fn(Form, FnName) -> Ident,
    ) -> TokenStream {
        let mut methods = TokenStream::new();
        self.appending_edits(|it| name(Form::Try, it), &mut methods);
        return methods;
    }

    /// The edits. Each `String` method is called in the function itself,
    /// not in a closure, so `#[track_caller]` reports the caller when it
    /// panics.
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

    /// The site's groups in output order: the edits, then the reads.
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

/// Only the reads that borrow `self`. In particular, `capacity` can be
/// const on stable even though the same trait's `into_bytes` cannot.
pub(crate) struct TextReads<'a> {
    pub(crate) read: &'a TokenStream,
    pub(crate) text: &'a TokenStream,
    pub(crate) visibility: Option<&'a TokenStream>,
    pub(crate) konst: Option<&'a TokenStream>,
}

impl TextReads<'_> {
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

    /// A read by the `str` (`Str`, `Read`) or `String` (`StringRead`)
    /// method of the same name; `as_str` is the `&str` itself.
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
