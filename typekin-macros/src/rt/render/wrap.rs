//! Renders the runtime's wrapper traits (ADR 0051) into its trait modules:
//! the wrapper side of each row trait (`CoreInt`, `CoreAscii`, …), whose
//! default methods call the raw type's primitive trait and validate every
//! `Self` result; `TryIntoPrim`; and `Counter`.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};

use crate::rt::render::num::Assoc;
use crate::rt::render::traits::{
    Variant,
    doc,
};
use crate::rt::rows::{
    Extras,
    ROW_TRAITS,
    RowTrait,
};
use crate::text::methods::{
    Precheck,
    TextGroup,
    TextSite,
};
use crate::zz_forward::{
    Arg,
    CORE_FLOAT_CONSTS,
    CheckedForm,
    CoreFwd,
    Panics,
    Plain,
    Recv,
    Ret,
    RetEl,
};
use crate::zz_hex_bytes;
use crate::zz_lib::Named as _;
use crate::zz_methods_duration::MathOp;
use crate::zz_values::Num;

/// `match Self::try_construct(value) { Ok(it) => it, Err(_) => fail }`.
fn built(value: TokenStream) -> TokenStream {
    return quote! {
        match Self::try_construct(#value) {
            ::core::result::Result::Ok(it) => it,
            ::core::result::Result::Err(_) => {
                crate::fail(Self::MESSAGES.result)
            }
        }
    };
}

/// `value` as an `Option<Self>`: `None` for an invalid value.
fn built_ok(value: TokenStream) -> TokenStream {
    return quote! {
        match Self::try_construct(#value) {
            ::core::result::Result::Ok(it) => ::core::option::Option::Some(it),
            ::core::result::Result::Err(_) => ::core::option::Option::None,
        }
    };
}

/// `value`, an `Option` of the raw type, as an `Option<Self>`: `None` also
/// for an invalid value.
fn built_option(value: TokenStream) -> TokenStream {
    let built = built_ok(quote! { value });
    return quote! {
        match #value {
            ::core::option::Option::Some(value) => {
                #built
            }
            ::core::option::Option::None => ::core::option::Option::None,
        }
    };
}

/// The bounds a method that builds `Self` needs in a `const trait`, where
/// dropping the rejection must be `const`, and `Copy` where it reads a
/// borrowed wrapper.
fn method_where(
    konst: bool,
    builds: bool,
    copies: bool,
) -> TokenStream {
    let destruct = (builds && konst).then(|| {
        return quote! {
            Self: [const] ::core::marker::Destruct,
            Self::Error: [const] ::core::marker::Destruct,
        };
    });
    let copy = copies.then(|| quote! { Self: ::core::marker::Copy, });
    if destruct.is_none() && copy.is_none() {
        return TokenStream::new();
    }
    return quote! { where #destruct #copy };
}

/// A row's method on the wrapper.
struct RowMethod<'a> {
    row: &'a CoreFwd,
    owner: &'static RowTrait,
    variant: Variant,
}

impl RowMethod<'_> {
    /// A type a row passes through, as the wrapper trait names it.
    fn plain(
        &self,
        it: Plain,
    ) -> TokenStream {
        let Some(assoc) = Assoc::of(it)
        else {
            return crate::rt::render::num::plain(it);
        };
        let owner =
            format_ident!("{}", self.owner.assoc_owner(assoc, self.variant));
        let assoc = assoc.ident();
        return quote! { <Self::Raw as crate::num::#owner>::#assoc };
    }

    fn receiver(&self) -> Option<TokenStream> {
        return match self.row.recv {
            Recv::Value => Some(quote! { self }),
            Recv::Ref => Some(quote! { &self }),
            Recv::Assoc => None,
        };
    }

    fn params(&self) -> Vec<TokenStream> {
        return self
            .row
            .args
            .iter()
            .map(|it| {
                return match it {
                    Arg::Wrapped(name) => {
                        let name = format_ident!("{name}");
                        quote! { #name: Self }
                    }
                    Arg::Ref(name) => {
                        let name = format_ident!("{name}");
                        quote! { #name: &Self }
                    }
                    Arg::Plain(name, it) => {
                        let name = format_ident!("{name}");
                        let ty = self.plain(*it);
                        quote! { #name: #ty }
                    }
                };
            })
            .collect();
    }

    /// Whether it reads a borrowed wrapper, which needs `Copy`.
    fn copies(&self) -> bool {
        return self.row.recv == Recv::Ref
            || self.row.args.iter().any(|it| matches!(it, Arg::Ref(_)));
    }

    /// The raw values of the wrapped arguments, bound to their names.
    fn bindings(&self) -> TokenStream {
        return self
            .row
            .args
            .iter()
            .filter_map(|it| {
                return match it {
                    Arg::Wrapped(name) => {
                        let name = format_ident!("{name}");
                        Some(quote! { let #name = Typekin::raw(#name); })
                    }
                    Arg::Ref(name) => {
                        let name = format_ident!("{name}");
                        Some(quote! { let #name = Typekin::raw(*#name); })
                    }
                    Arg::Plain(..) => None,
                };
            })
            .collect();
    }

    /// The primitive trait's function on the raw values.
    fn call(&self) -> TokenStream {
        let prim = format_ident!("{}", self.owner.name);
        let name = format_ident!("{}", self.row.name.name());
        let receiver = match self.row.recv {
            Recv::Value => Some(quote! { Typekin::raw(self) }),
            Recv::Ref => Some(quote! { &Typekin::raw(*self) }),
            Recv::Assoc => None,
        }
        .into_iter();
        let args = self.row.args.iter().map(|it| {
            return match it {
                Arg::Wrapped(name) | Arg::Plain(name, _) => {
                    let name = format_ident!("{name}");
                    quote! { #name }
                }
                Arg::Ref(name) => {
                    let name = format_ident!("{name}");
                    quote! { &#name }
                }
            };
        });
        return quote! {
            <Self::Raw as crate::num::#prim>::#name(#(#receiver,)* #(#args),*)
        };
    }

    fn output(&self) -> TokenStream {
        let el = |it: RetEl| match it {
            RetEl::Wrap(_) => quote! { Self },
            RetEl::Bool(_) => quote! { bool },
        };
        return match self.row.ret {
            Ret::Raw(it) => self.plain(it),
            Ret::Wrap => quote! { Self },
            Ret::Opt => quote! { ::core::option::Option<Self> },
            Ret::Pair(first, second) => {
                let (first, second) = (el(first), el(second));
                quote! { (#first, #second) }
            }
        };
    }

    fn body(&self) -> TokenStream {
        let call = self.call();
        return match self.row.ret {
            Ret::Raw(_) => quote! { return #call; },
            Ret::Wrap => {
                let built = built(call);
                quote! { return #built; }
            }
            Ret::Opt => {
                let built = built_option(call);
                quote! { return #built; }
            }
            Ret::Pair(first, second) => {
                let element = |it: RetEl| match it {
                    RetEl::Wrap(name) => {
                        let name = format_ident!("{name}");
                        (quote! { #name }, built(quote! { #name }))
                    }
                    RetEl::Bool(name) => {
                        let name = format_ident!("{name}");
                        (quote! { #name }, quote! { #name })
                    }
                };
                let ((first, built_first), (second, built_second)) =
                    (element(first), element(second));
                quote! {
                    let (#first, #second) = #call;
                    return (#built_first, #built_second);
                }
            }
        };
    }

    /// The method with its default body.
    fn method(&self) -> TokenStream {
        let name = format_ident!("{}", self.row.name.name());
        let builds = !matches!(self.row.ret, Ret::Raw(_));
        let panics = matches!(self.row.ret, Ret::Wrap | Ret::Pair(..))
            || self.row.panics != Panics::Never;
        return self.render(&name, self.output(), builds, panics, self.body());
    }

    /// `checked_{name}`, where the row has a generated checked form: `None`
    /// where the primitive function would panic or the result is invalid.
    fn checked(&self) -> Option<TokenStream> {
        if self.row.checked != CheckedForm::Generated {
            return None;
        }
        let name = format_ident!("checked_{}", self.row.name.name());
        let call = self.call();
        let int = quote! { <Self::Raw as crate::num::Int> };
        let fails = match self.row.panics {
            Panics::Never => None,
            Panics::RhsZero => Some(quote! { #int::is_zero(rhs) }),
            Panics::AmountPastBits => Some(quote! { n >= #int::BITS }),
            Panics::Twin(_) | Panics::Unchecked => {
                unreachable!(
                    "a twin or an unchecked panic has no generated form"
                )
            }
        };
        let guard = fails.map(|test| {
            return quote! {
                if #test {
                    return ::core::option::Option::None;
                }
            };
        });
        let built = built_ok(call);
        let output = quote! { ::core::option::Option<Self> };
        let body = quote! {
            #guard
            return #built;
        };
        return Some(self.render(&name, output, true, false, body));
    }

    fn render(
        &self,
        name: &Ident,
        output: TokenStream,
        builds: bool,
        panics: bool,
        body: TokenStream,
    ) -> TokenStream {
        let receiver = self.receiver().into_iter();
        let params = self.params();
        let bindings = self.bindings();
        let konst = self.variant.nightly() && self.owner.konst;
        let bounds = method_where(konst, builds, self.copies());
        let track_caller = panics.then(|| quote! { #[track_caller] });
        return quote! {
            #[inline(always)]
            #track_caller
            fn #name(#(#receiver,)* #(#params),*) -> #output
            #bounds
            {
                #bindings
                #body
            }
        };
    }
}

/// The supertraits of a wrapper trait: its parent's (or `Typekin`), with the
/// raw type bound to the primitive trait, `[const]` in a `const trait`.
fn wrapper_bounds(
    it: &RowTrait,
    variant: Variant,
) -> TokenStream {
    let konst = it.konst && variant.nightly();
    let maybe = |bound: TokenStream| match konst {
        true => quote! { [const] #bound },
        false => bound,
    };
    let prim = format_ident!("{}", it.name);
    let raw = maybe(quote! { crate::num::#prim });
    let typekin = maybe(quote! { Typekin<Raw: #raw> });
    let parent = it.supertrait().map(|parent| {
        let name = format_ident!("{}", parent.wrapper.name);
        return maybe(quote! { #name });
    });
    return match parent {
        Some(parent) => quote! { #parent + #typekin },
        None => typekin,
    };
}

/// The primitive's constants a wrapper trait repeats: `BITS` of an integer
/// (its `MIN` and `MAX` are the domain's), and a float's.
fn wrapper_consts(it: &RowTrait) -> TokenStream {
    let consts: &[(&str, &str)] = match it.extras {
        Extras::None => &[],
        Extras::Int => &[("BITS", "u32")],
        Extras::Float => CORE_FLOAT_CONSTS,
    };
    let prim = format_ident!("{}", it.name);
    return consts
        .iter()
        .map(|(name, ty)| {
            let doc = doc(&format!("The primitive's `{name}`."));
            let (name, ty) = (format_ident!("{name}"), format_ident!("{ty}"));
            return quote! {
                #doc
                const #name: #ty = <Self::Raw as crate::num::#prim>::#name;
            };
        })
        .collect();
}

/// One wrapper trait of a row trait, under the runtime feature its
/// primitive trait needs.
fn row_wrapper(
    it: &'static RowTrait,
    variant: Variant,
) -> TokenStream {
    let name = format_ident!("{}", it.wrapper.name);
    let doc = doc(it.wrapper.doc);
    let konst = match it.konst {
        true => variant.konst(),
        false => TokenStream::new(),
    };
    let std = it
        .needs_std(variant.nightly())
        .then(|| quote! { #[cfg(feature = "std")] });
    let bounds = wrapper_bounds(it, variant);
    let consts = wrapper_consts(it);
    let methods = it.rows(variant.nightly()).flat_map(|row| {
        let method = RowMethod {
            row,
            owner: it,
            variant,
        };
        return [
            Some(method.method()),
            method.checked(),
        ]
        .into_iter()
        .flatten();
    });
    return quote! {
        #doc
        #std
        pub #konst trait #name: #bounds {
            #consts
            #(#methods)*
        }
    };
}

/// `TryIntoPrim`: the wrapper's `try_into_*`, the raw value's conversions.
fn try_into_prim(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let raw = variant.bound(quote! { crate::num::TryIntoPrim });
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let methods = Num::items().map(|target| {
        let name = format_ident!("try_into_{}", target.name());
        let target = format_ident!("{}", target.name());
        return quote! {
            #[inline(always)]
            fn #name(self) -> ::core::result::Result<#target, ()> {
                return <Self::Raw as crate::num::TryIntoPrim>::#name(
                    Typekin::raw(self),
                );
            }
        };
    });
    let doc = doc("A wrapper as every primitive: `Ok` only where its value \
        converts exactly, the type's `try_into_*`.");
    return quote! {
        #doc
        #[allow(
            clippy::result_unit_err,
            reason = "the wrappers' `try_into_*` reject with `()` as well"
        )]
        pub #konst trait TryIntoPrim: #typekin {
            #(#methods)*
        }
    };
}

/// `Counter`: `next`, `saturating_next`, and `checked_next`, `self + 1`
/// checked and validated.
fn counter(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let raw = variant.bound(quote! { crate::num::Int });
    let typekin = variant.bound(quote! { Typekin<Raw: #raw> });
    let int = quote! { <Self::Raw as crate::num::Int> };
    let successor = quote! { #int::checked_add(Typekin::raw(self), #int::ONE) };
    let builds = method_where(variant.nightly(), true, false);
    let copies = method_where(variant.nightly(), true, true);
    let built = built(quote! { value });
    let checked = built_option(successor.clone());
    let doc = doc("A counter: the value after this one, which never wraps.");
    return quote! {
        #doc
        pub #konst trait Counter: #typekin {
            /// `self + 1`, validated: the type's `next`. Panics with
            /// `MESSAGES.overflow` past the raw type's maximum and with
            /// `MESSAGES.result` on an invalid value.
            #[inline(always)]
            #[track_caller]
            fn next(self) -> Self
            #builds
            {
                let value = match #successor {
                    ::core::option::Option::Some(value) => value,
                    ::core::option::Option::None => {
                        crate::fail(Self::MESSAGES.overflow)
                    }
                };
                return #built;
            }

            /// `next`, or `self` where `next` fails: the type's
            /// `saturating_next`.
            #[inline(always)]
            fn saturating_next(self) -> Self
            #copies
            {
                let value = match #successor {
                    ::core::option::Option::Some(value) => value,
                    ::core::option::Option::None => return self,
                };
                return match Self::try_construct(value) {
                    ::core::result::Result::Ok(it) => it,
                    ::core::result::Result::Err(_) => self,
                };
            }

            /// `next`, or `None` where it fails: the type's `checked_next`.
            #[inline(always)]
            fn checked_next(self) -> ::core::option::Option<Self>
            #builds
            {
                return #checked;
            }
        }
    };
}

/// `UnitDuration`: a `Duration` held as a whole number of one unit, with
/// its count and the `checked_*` operations on counts
/// (`zz_methods_duration`) as defaults.
fn unit_duration(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let typekin =
        variant.bound(quote! { Typekin<Raw = ::core::time::Duration> });
    let drops = variant.nightly().then(|| {
        return quote! {
            where
                Self: [const] ::core::marker::Destruct,
                Self::CountError: [const] ::core::marker::Destruct,
        };
    });
    let count = quote! { Self::count };
    let try_from_count = quote! { Self::try_from_count };
    let methods = MathOp::items().map(|op| {
        let name = format_ident!("checked_{}", op.name());
        let doc = op.checked_doc();
        let rhs_ty = op.rhs_ty();
        let body = op.checked_body(&count, &try_from_count);
        return quote! {
            #[doc = #doc]
            #[inline(always)]
            fn #name(
                self,
                rhs: #rhs_ty,
            ) -> ::core::option::Option<Self>
            #drops
            {
                #body
            }
        };
    });
    let doc = doc("A `Duration` held as a whole number of one unit, whose \
        count the type validates (`duration`).");
    return quote! {
        #doc
        pub #konst trait UnitDuration: #typekin {
            /// `try_from_count`'s error: the count, or the type's
            /// `{Type}CountError`.
            type CountError;

            /// The number of units this duration holds.
            fn count(self) -> u64;

            /// The duration of `count` units, when the type's domain admits
            /// the count.
            fn try_from_count(
                count: u64,
            ) -> ::core::result::Result<Self, Self::CountError>;

            #(#methods)*
        }
    };
}

/// `HexBytes<N>` and the codec it calls, `hex` (`zz_hex_bytes`): `N` bytes
/// written as `2N` hex digits in the type's case, read in either.
fn hex_bytes() -> TokenStream {
    let lower = zz_hex_bytes::table(false);
    let upper = zz_hex_bytes::table(true);
    let encode = zz_hex_bytes::encode_loop(
        &quote! { digits },
        &quote! { text },
        &quote! { bytes },
    );
    let decode = zz_hex_bytes::decode_body(
        &quote! { N },
        &quote! { 2 * N },
        &quote! { Rejection },
    );
    let pad = zz_hex_bytes::pad_body(
        &quote! { let text = self.0.as_ref(); },
        &quote! { text },
    );
    let doc = doc("Fixed-width bytes written as hex digits (`bytes`).");
    return quote! {
        #doc
        pub trait HexBytes<const N: usize>: Typekin<Raw = [u8; N]> {
            /// The hex digits of `N` bytes, `[u8; 2 * N]`, which stable Rust
            /// cannot name from `N`.
            type Text: ::core::marker::Copy
                + ::core::convert::AsRef<[u8]>
                + ::core::convert::AsMut<[u8]>;

            /// `Text`, zeroed: the buffer `encode` writes.
            const BLANK: Self::Text;

            /// Whether the digits are upper case (`fmt = hex_upper`).
            const UPPER: bool;

            /// `bytes` as `2N` hex digits in the type's case.
            #[inline]
            fn encode(bytes: &[u8; N]) -> Self::Text {
                let mut text = Self::BLANK;
                hex::encode(bytes, Self::UPPER, text.as_mut());
                return text;
            }

            /// The bytes of `2N` hex digits of either case.
            #[inline]
            fn decode(
                text: &str,
            ) -> ::core::result::Result<[u8; N], hex::Rejection> {
                return hex::decode(text);
            }
        }

        /// The hex codec of [`HexBytes`]: writing and reading never
        /// allocates.
        pub mod hex {
            /// Why a text is not the hex digits of `N` bytes.
            #[derive(
                ::core::clone::Clone,
                ::core::marker::Copy,
                ::core::fmt::Debug,
                ::core::cmp::PartialEq,
                ::core::cmp::Eq,
            )]
            pub enum Rejection {
                /// This many characters, all hex digits, not `2N`.
                Length(usize),
                /// The first character that is not a hex digit.
                Digit(char),
            }

            /// `bytes` as hex digits into `text`, which holds two per byte,
            /// most significant nibble first.
            #[inline]
            #[allow(
                clippy::chunks_exact_to_as_chunks,
                reason = "the loop is the one `bytes` emits inline, whose \
                    text is an array"
            )]
            pub fn encode(bytes: &[u8], upper: bool, text: &mut [u8]) {
                let digits: &[u8; 16] = match upper {
                    true => #upper,
                    false => #lower,
                };
                #encode
            }

            /// The bytes of `2N` hex digits of either case. The first
            /// character that is not a hex digit is reported before the
            /// length.
            #[inline]
            pub fn decode<const N: usize>(
                text: &str,
            ) -> ::core::result::Result<[u8; N], Rejection> {
                #decode
            }

            /// Hex digits (`HexBytes::Text`) as `Display` and `Debug`,
            /// padded as the formatter asks.
            #[derive(::core::clone::Clone, ::core::marker::Copy)]
            pub struct HexText<T>(pub T);

            impl<T: ::core::convert::AsRef<[u8]>> ::core::fmt::Display for HexText<T> {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    #pad
                }
            }

            impl<T: ::core::convert::AsRef<[u8]>> ::core::fmt::Debug for HexText<T> {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(self, formatter);
                }
            }
        }
    };
}
/// `Text`, `TextString`, and `TextEdit`: the text family's methods
/// (`text::methods`) as default methods, on the `&str` every owner lends
/// (`as_str`), and on the `String` a `String` text lends (`as_string`) or
/// gives up (`Typekin::raw`), rebuilt through `try_construct`. `Text` needs
/// no feature; the other two need `alloc`.
fn text(variant: Variant) -> TokenStream {
    let site = TextSite {
        take: quote! { Typekin::raw(self) },
        borrow: quote! { <Self as TextString>::as_string(&self) },
        read: quote! { <Self as TextString>::as_string(self) },
        text: quote! { <Self as Text>::as_str(self) },
        build: quote! { Self::try_construct },
        error: quote! { Self::Error },
        visibility: None,
        konst: None,
        access_konst: None,
        vec: quote! { ::alloc::vec::Vec },
        precheck: Precheck::Runtime,
    };
    let methods = site.methods();
    let group = |group: TextGroup| {
        return methods
            .iter()
            .filter(move |it| it.group == group)
            .map(|it| {
                let name =
                    format_ident!("{}{}", it.form.prefix(), it.name.name());
                return (it.render)(&name);
            })
            .collect::<TokenStream>();
    };
    let (reads, string_reads, edits) = (
        group(TextGroup::Read),
        group(TextGroup::StringRead),
        group(TextGroup::Edit),
    );
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let text = variant.bound(quote! { Text });
    let string =
        variant.bound(quote! { Typekin<Raw = ::alloc::string::String> });
    let text_doc = doc("A text wrapper of any owner: its text, read.");
    let as_str_doc = doc("The text this wrapper holds.");
    let string_doc = doc("A text wrapper that holds a `String`: the \
        `String`, read.");
    let edit_doc = doc("A text wrapper's checked edits: each takes the \
        `String`, edits it, and validates the result through \
        `try_construct`.");
    let as_string_doc = doc("The `String` this text holds.");
    let strict_doc = doc("Whether the edits test an index argument first and \
        panic with `MESSAGES.text_index` (`enforcement = strict`), before \
        the `String` operation would panic with its own message.");
    return quote! {
        #text_doc
        pub #konst trait Text: #typekin {
            #as_str_doc
            fn as_str(&self) -> &str;

            #reads
        }

        #string_doc
        #[cfg(feature = "alloc")]
        pub #konst trait TextString: #text + #string {
            #as_string_doc
            fn as_string(&self) -> &::alloc::string::String;

            #string_reads
        }

        #edit_doc
        #[cfg(feature = "alloc")]
        pub trait TextEdit: TextString {
            #strict_doc
            const STRICT: bool = false;

            #edits
        }
    };
}

/// The wrapper traits of `zz_gen_stable.rs` or `zz_gen_nightly.rs`, and the
/// names the prelude re-exports, each with the runtime feature it needs.
pub(crate) fn wrappers(
    variant: Variant
) -> (TokenStream, Vec<(Ident, Option<&'static str>)>) {
    let rows = ROW_TRAITS.iter().map(|it| row_wrapper(it, variant));
    let try_into = try_into_prim(variant);
    let counter = counter(variant);
    let text = text(variant);
    let unit_duration = unit_duration(variant);
    let hex_bytes = hex_bytes();
    let names = ROW_TRAITS
        .iter()
        .map(|it| {
            let std = it.needs_std(variant.nightly()).then_some("std");
            return (it.wrapper.name, std);
        })
        .chain([
            ("TryIntoPrim", None),
            ("Counter", None),
            ("Text", None),
            ("TextString", Some("alloc")),
            ("TextEdit", Some("alloc")),
            ("UnitDuration", None),
            ("HexBytes", None),
        ])
        .map(|(name, feature)| (format_ident!("{name}"), feature))
        .collect();
    let tokens = quote! {
        #(#rows)*

        #try_into

        #counter

        #text

        #unit_duration

        #hex_bytes
    };
    return (tokens, names);
}
