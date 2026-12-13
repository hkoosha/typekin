//! The text family's methods (ADR 0038, phase 7; ADR 0031): the reads of
//! every owner (`as_str` … `is_empty`), a `String`'s own reads (`capacity`,
//! `into_bytes`), and its consuming checked edits (`try_push` …
//! `try_pop`), written once for both sites. A type without `rt` gets them as
//! inherent functions (`text/maker.rs`), as far as its owner has them;
//! `typekin-rt` holds them as the default methods of `Text`, `TextString`,
//! and `TextEdit` (`rt::render`).

use proc_macro2::{
    Ident,
    TokenStream,
};

use crate::zmachinery::zz_lib::{
    FnAttrs,
    Form,
    Output,
};
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_values::FnName;

/// The runtime trait a method belongs to.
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
    /// bytes were the text, giving the `Result`. `None` rebuilds by
    /// `build`.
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

/// One method, rendered under the name its site gives it.
pub(crate) struct TextMethod<'a> {
    pub(crate) form: Form,
    pub(crate) name: FnName,
    pub(crate) group: TextGroup,
    pub(crate) render: Box<dyn Fn(&Ident) -> TokenStream + 'a>,
}

impl TextSite {
    /// `#[track_caller]` where the `String` operation can panic.
    fn track(panics: bool) -> Option<TokenStream> {
        return FnAttrs::of(panics, Output::MustUseType).track_caller;
    }

    /// An edit: the `String` taken, `call` on it, then rebuilt. `panics`:
    /// whether `call` panics on its index; `appends`: whether `call` only
    /// appends, so the site's `appended` rebuild applies.
    fn edit<'a>(
        &'a self,
        name: FnName,
        parameters: TokenStream,
        call: TokenStream,
        panics: bool,
        appends: bool,
    ) -> TextMethod<'a> {
        let track_caller = Self::track(panics);
        return TextMethod {
            form: Form::Try,
            name,
            group: TextGroup::Edit,
            render: Box::new(move |name| {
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
                return quote! {
                    #[inline(always)]
                    #track_caller
                    #visibility fn #name(self #parameters) -> ::core::result::Result<Self, #error> {
                        let mut __value = #take;
                        #body
                    }
                };
            }),
        };
    }

    /// A read by the `str` (`Str`, `Read`) or `String` (`StringRead`)
    /// method of the same name; `as_str` is the `&str` itself.
    fn access<'a>(
        &'a self,
        name: FnName,
        output: TokenStream,
        group: TextGroup,
    ) -> TextMethod<'a> {
        return TextMethod {
            form: Form::Regular,
            name,
            group,
            render: Box::new(move |name| {
                let (read, text, konst, visibility) = (
                    &self.read,
                    &self.text,
                    &self.access_konst,
                    &self.visibility,
                );
                let body = match group {
                    TextGroup::Str => quote! { #text },
                    TextGroup::Read => quote! { (#text).#name() },
                    TextGroup::StringRead | TextGroup::Edit => {
                        quote! { #read.#name() }
                    }
                };
                return quote! {
                    #[must_use]
                    #[inline(always)]
                    #visibility #konst fn #name(&self) -> #output {
                        return #body;
                    }
                };
            }),
        };
    }

    /// The edits. Each `String` method is called in the function itself,
    /// not in a closure, so `#[track_caller]` reports the caller when it
    /// panics.
    fn edits(&self) -> Vec<TextMethod<'_>> {
        let take = &self.take;
        let build = &self.build;
        let error = &self.error;
        let visibility = &self.visibility;
        let replace_range = {
            let track_caller = Self::track(true);
            TextMethod {
                form: Form::Try,
                name: FnName::ReplaceRange,
                group: TextGroup::Edit,
                render: Box::new(move |name| {
                    return quote! {
                        #[inline(always)]
                        #track_caller
                        #visibility fn #name<__R>(self, __range: __R, __text: &::core::primitive::str) -> ::core::result::Result<Self, #error>
                        where
                            __R: ::core::ops::RangeBounds<::core::primitive::usize>,
                        {
                            let mut __value = #take;
                            __value.replace_range(__range, __text);
                            return #build(__value);
                        }
                    };
                }),
            }
        };
        let retain = TextMethod {
            form: Form::Try,
            name: FnName::Retain,
            group: TextGroup::Edit,
            render: Box::new(move |name| {
                return quote! {
                    #[inline(always)]
                    #visibility fn #name<__F>(self, __predicate: __F) -> ::core::result::Result<Self, #error>
                    where
                        __F: ::core::ops::FnMut(::core::primitive::char) -> ::core::primitive::bool,
                    {
                        let mut __value = #take;
                        __value.retain(__predicate);
                        return #build(__value);
                    }
                };
            }),
        };
        return vec![
            self.edit(
                FnName::Push,
                quote! { , __character: ::core::primitive::char },
                quote! { push(__character) },
                false,
                true,
            ),
            self.edit(
                FnName::PushStr,
                quote! { , __text: &::core::primitive::str },
                quote! { push_str(__text) },
                false,
                true,
            ),
            self.edit(
                FnName::Insert,
                quote! { , __index: ::core::primitive::usize, __character: ::core::primitive::char },
                quote! { insert(__index, __character) },
                true,
                false,
            ),
            self.edit(
                FnName::InsertStr,
                quote! { , __index: ::core::primitive::usize, __text: &::core::primitive::str },
                quote! { insert_str(__index, __text) },
                true,
                false,
            ),
            replace_range,
            self.edit(
                FnName::Truncate,
                quote! { , __length: ::core::primitive::usize },
                quote! { truncate(__length) },
                true,
                false,
            ),
            self.edit(
                FnName::Clear,
                quote! {},
                quote! { clear() },
                false,
                false,
            ),
            retain,
        ];
    }

    /// The edits that also return what they take out, and the reads.
    fn reads(&self) -> Vec<TextMethod<'_>> {
        let take = &self.take;
        let build = &self.build;
        let error = &self.error;
        let visibility = &self.visibility;
        let konst = &self.konst;
        let vec = &self.vec;
        // `String::remove` panics on an index out of bounds or inside a
        // character.
        let track_remove = Self::track(true);
        let remove = TextMethod {
            form: Form::Try,
            name: FnName::Remove,
            group: TextGroup::Edit,
            render: Box::new(move |name| {
                return quote! {
                    #[inline(always)]
                    #track_remove
                    #visibility fn #name(self, __index: ::core::primitive::usize) -> ::core::result::Result<(Self, ::core::primitive::char), #error> {
                        let mut __value = #take;
                        let __removed = __value.remove(__index);
                        return match #build(__value) {
                            ::core::result::Result::Ok(__value @ _) => ::core::result::Result::Ok((__value, __removed)),
                            ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(__error),
                        };
                    }
                };
            }),
        };
        let pop = TextMethod {
            form: Form::Try,
            name: FnName::Pop,
            group: TextGroup::Edit,
            render: Box::new(move |name| {
                return quote! {
                    #[inline(always)]
                    #visibility fn #name(self) -> ::core::result::Result<(Self, ::core::option::Option<::core::primitive::char>), #error> {
                        let mut __value = #take;
                        let __popped = __value.pop();
                        return match #build(__value) {
                            ::core::result::Result::Ok(__value @ _) => ::core::result::Result::Ok((__value, __popped)),
                            ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(__error),
                        };
                    }
                };
            }),
        };
        let into_bytes = TextMethod {
            form: Form::Regular,
            name: FnName::IntoBytes,
            group: TextGroup::StringRead,
            render: Box::new(move |name| {
                return quote! {
                    #[must_use]
                    #[inline(always)]
                    #visibility #konst fn #name(self) -> #vec<::core::primitive::u8> {
                        return #take.#name();
                    }
                };
            }),
        };
        return vec![
            remove,
            pop,
            into_bytes,
            self.access(
                FnName::AsStr,
                quote! { &::core::primitive::str },
                TextGroup::Str,
            ),
            self.access(
                FnName::AsBytes,
                quote! { &[::core::primitive::u8] },
                TextGroup::Read,
            ),
            self.access(
                FnName::Len,
                quote! { ::core::primitive::usize },
                TextGroup::Read,
            ),
            self.access(
                FnName::IsEmpty,
                quote! { ::core::primitive::bool },
                TextGroup::Read,
            ),
            self.access(
                FnName::Capacity,
                quote! { ::core::primitive::usize },
                TextGroup::StringRead,
            ),
        ];
    }

    /// Every method, in output order: the edits, then the reads.
    pub(crate) fn methods(&self) -> Vec<TextMethod<'_>> {
        let mut methods = self.edits();
        methods.extend(self.reads());
        return methods;
    }
}
