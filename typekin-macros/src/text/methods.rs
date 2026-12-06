//! The text family's methods (ADR 0051, phase 7; ADR 0056): the reads of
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
use quote::quote;

use crate::zmachinery::zz_lib::{
    FnAttrs,
    Form,
    Output,
};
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
    /// The runtime trait that holds the group's methods.
    pub(crate) fn holder(self) -> &'static str {
        return match self {
            Self::Str | Self::Read => "Text",
            Self::StringRead => "TextString",
            Self::Edit => "TextEdit",
        };
    }

    /// Whether only a `String` has the group's methods.
    pub(crate) fn string_only(self) -> bool {
        return matches!(self, Self::StringRead | Self::Edit);
    }
}

/// What a failing index test does before the `String` operation would
/// panic on it: nothing, panic with typekin's message (`strict`, inline), or
/// what the runtime's associated constant `STRICT` asks for.
pub(crate) enum Precheck {
    None,
    Panic(TokenStream),
    #[cfg_attr(not(test), allow(dead_code))]
    Runtime,
}

/// Where the methods are written, and how they reach the value there.
pub(crate) struct TextSite {
    /// The `String`, moved out of `self`.
    pub(crate) take: TokenStream,
    /// The `String`, borrowed from `self` in an edit, which takes `self`.
    pub(crate) borrow: TokenStream,
    /// The `String`, borrowed in a read, which takes `&self`.
    pub(crate) read: TokenStream,
    /// The value as `&str`, in a read, which takes `&self`.
    pub(crate) text: TokenStream,
    /// The validated rebuild of a `String`: `Self::try_make`.
    pub(crate) build: TokenStream,
    /// The error of the edits.
    pub(crate) error: TokenStream,
    /// `pub` for an inherent function; nothing for a trait method.
    pub(crate) visibility: Option<TokenStream>,
    /// The `const` of `into_bytes` and of the other reads.
    pub(crate) konst: Option<TokenStream>,
    pub(crate) access_konst: Option<TokenStream>,
    /// `Vec`, from `std` or `alloc`.
    pub(crate) vec: TokenStream,
    pub(crate) precheck: Precheck,
}

/// One method, rendered under the name its site gives it.
pub(crate) struct TextMethod<'a> {
    pub(crate) form: Form,
    pub(crate) name: FnName,
    pub(crate) group: TextGroup,
    pub(crate) render: Box<dyn Fn(&Ident) -> TokenStream + 'a>,
}

impl TextSite {
    /// The test that panics where `rejects` holds, before the `String`
    /// operation would panic with its own message.
    fn precheck(
        &self,
        rejects: Option<TokenStream>,
    ) -> TokenStream {
        let Some(rejects) = rejects
        else {
            return TokenStream::new();
        };
        return match &self.precheck {
            Precheck::None => TokenStream::new(),
            Precheck::Panic(panic) => quote! {
                if #rejects {
                    #panic;
                }
            },
            // `rejects` may be a disjunction: it binds as one operand.
            Precheck::Runtime => quote! {
                if Self::STRICT && (#rejects) {
                    crate::fail(Self::MESSAGES.text_index);
                }
            },
        };
    }

    /// `#[track_caller]` where the `String` operation can panic.
    fn track(panics: bool) -> Option<TokenStream> {
        return FnAttrs::of(panics, Output::MustUseType).track_caller;
    }

    /// An edit: the `String` taken, `call` on it, then rebuilt. `rejects`:
    /// where `call` panics on its index.
    fn edit<'a>(
        &'a self,
        name: FnName,
        parameters: TokenStream,
        call: TokenStream,
        rejects: Option<TokenStream>,
    ) -> TextMethod<'a> {
        let track_caller = Self::track(rejects.is_some());
        let precheck = self.precheck(rejects);
        return TextMethod {
            form: Form::Try,
            name,
            group: TextGroup::Edit,
            render: Box::new(move |name| {
                let (take, build, error, visibility) =
                    (&self.take, &self.build, &self.error, &self.visibility);
                return quote! {
                    #[inline(always)]
                    #track_caller
                    #visibility fn #name(self #parameters) -> ::core::result::Result<Self, #error> {
                        #precheck
                        let mut value = #take;
                        value.#call;
                        return #build(value);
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

    /// `try_replace_range`'s test of its range: in order, and on character
    /// boundaries.
    fn range_rejects(&self) -> TokenStream {
        let borrow = &self.borrow;
        return quote! {
            !{
                let start = match range.start_bound() {
                    ::core::ops::Bound::Included(start) => ::core::option::Option::Some(*start),
                    ::core::ops::Bound::Excluded(start) => start.checked_add(1),
                    ::core::ops::Bound::Unbounded => ::core::option::Option::Some(0),
                };
                let end = match range.end_bound() {
                    ::core::ops::Bound::Included(end) => end.checked_add(1),
                    ::core::ops::Bound::Excluded(end) => ::core::option::Option::Some(*end),
                    ::core::ops::Bound::Unbounded => ::core::option::Option::Some(#borrow.len()),
                };
                match (start, end) {
                    (::core::option::Option::Some(start), ::core::option::Option::Some(end)) => {
                        start <= end
                            && #borrow.is_char_boundary(start)
                            && #borrow.is_char_boundary(end)
                    }
                    _ => false,
                }
            }
        };
    }

    /// The edits. Each `String` method is called in the function itself,
    /// not in a closure, so `#[track_caller]` reports the caller when it
    /// panics.
    fn edits(&self) -> Vec<TextMethod<'_>> {
        let borrow = &self.borrow;
        let take = &self.take;
        let build = &self.build;
        let error = &self.error;
        let visibility = &self.visibility;
        let replace_range = {
            let track_caller = Self::track(true);
            let precheck = self.precheck(Some(self.range_rejects()));
            TextMethod {
                form: Form::Try,
                name: FnName::ReplaceRange,
                group: TextGroup::Edit,
                render: Box::new(move |name| {
                    return quote! {
                        #[inline(always)]
                        #track_caller
                        #visibility fn #name<R>(self, range: R, text: &str) -> ::core::result::Result<Self, #error>
                        where
                            R: ::core::ops::RangeBounds<usize>,
                        {
                            #precheck
                            let mut value = #take;
                            value.replace_range(range, text);
                            return #build(value);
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
                    #visibility fn #name<F>(self, predicate: F) -> ::core::result::Result<Self, #error>
                    where
                        F: ::core::ops::FnMut(char) -> bool,
                    {
                        let mut value = #take;
                        value.retain(predicate);
                        return #build(value);
                    }
                };
            }),
        };
        return vec![
            self.edit(
                FnName::Push,
                quote! { , character: char },
                quote! { push(character) },
                None,
            ),
            self.edit(
                FnName::PushStr,
                quote! { , text: &str },
                quote! { push_str(text) },
                None,
            ),
            self.edit(
                FnName::Insert,
                quote! { , index: usize, character: char },
                quote! { insert(index, character) },
                Some(quote! { !#borrow.is_char_boundary(index) }),
            ),
            self.edit(
                FnName::InsertStr,
                quote! { , index: usize, text: &str },
                quote! { insert_str(index, text) },
                Some(quote! { !#borrow.is_char_boundary(index) }),
            ),
            replace_range,
            self.edit(
                FnName::Truncate,
                quote! { , length: usize },
                quote! { truncate(length) },
                Some(quote! {
                    length <= #borrow.len() && !#borrow.is_char_boundary(length)
                }),
            ),
            self.edit(FnName::Clear, quote! {}, quote! { clear() }, None),
            retain,
        ];
    }

    /// The edits that also return what they take out, and the reads.
    fn reads(&self) -> Vec<TextMethod<'_>> {
        let borrow = &self.borrow;
        let take = &self.take;
        let build = &self.build;
        let error = &self.error;
        let visibility = &self.visibility;
        let konst = &self.konst;
        let vec = &self.vec;
        // `String::remove` panics on an index out of bounds or inside a
        // character.
        let track_remove = Self::track(true);
        let remove_precheck = self.precheck(Some(quote! {
            index >= #borrow.len() || !#borrow.is_char_boundary(index)
        }));
        let remove = TextMethod {
            form: Form::Try,
            name: FnName::Remove,
            group: TextGroup::Edit,
            render: Box::new(move |name| {
                return quote! {
                    #[inline(always)]
                    #track_remove
                    #visibility fn #name(self, index: usize) -> ::core::result::Result<(Self, char), #error> {
                        #remove_precheck
                        let mut value = #take;
                        let removed = value.remove(index);
                        return match #build(value) {
                            ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, removed)),
                            ::core::result::Result::Err(error) => ::core::result::Result::Err(error),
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
                    #visibility fn #name(self) -> ::core::result::Result<(Self, ::core::option::Option<char>), #error> {
                        let mut value = #take;
                        let popped = value.pop();
                        return match #build(value) {
                            ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, popped)),
                            ::core::result::Result::Err(error) => ::core::result::Result::Err(error),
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
                    #visibility #konst fn #name(self) -> #vec<u8> {
                        return #take.#name();
                    }
                };
            }),
        };
        return vec![
            remove,
            pop,
            into_bytes,
            self.access(FnName::AsStr, quote! { &str }, TextGroup::Str),
            self.access(FnName::AsBytes, quote! { &[u8] }, TextGroup::Read),
            self.access(FnName::Len, quote! { usize }, TextGroup::Read),
            self.access(FnName::IsEmpty, quote! { bool }, TextGroup::Read),
            self.access(
                FnName::Capacity,
                quote! { usize },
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
