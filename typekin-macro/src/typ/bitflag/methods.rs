//! The methods of a bitflag, such as `contains_all`, `insert` and `iter`.
//!
//! They are needed in two places: as methods of your own type, and as traits in
//! the facet crate (ADR 0038). There, `Self::Raw` is used instead of `u8`, and
//! `Int::bit_and(a, b)` instead of `a & b`. So each method is written once, and
//! a few settings say what differs (`FlagSite`, `EnumSite`, `BitOps`).
//!
//! The text form and the iterators are here for the same reason.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use testable::testable;

use crate::machinery::lib::{
    Failure,
    Named,
    assert_in_order,
};
use crate::machinery::quote::{
    quote,
    quote_into,
};

/// How to write operators. Normally `a & b`. In the facet crate the type is not
/// known, so `int` is its trait for integers, and this becomes
/// `Int::bit_and(a, b)`.
pub(crate) struct BitOps {
    pub(crate) int: Option<TokenStream>,
}

impl BitOps {
    /// `a & b`
    fn and(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a & #b },
            Some(int) => quote! { #int::bit_and(#a, #b) },
        };
    }

    /// `a | b`
    fn or(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a | #b },
            Some(int) => quote! { #int::bit_or(#a, #b) },
        };
    }

    /// `a ^ b`
    fn xor(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a ^ #b },
            Some(int) => quote! { #int::bit_xor(#a, #b) },
        };
    }

    /// `!a`
    fn not(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { !#a },
            Some(int) => quote! { #int::bit_not(#a) },
        };
    }

    /// `a == 0`
    fn is_zero(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a == 0 },
            Some(int) => quote! { #int::is_zero(#a) },
        };
    }

    /// `a != 0`
    fn nonzero(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a != 0 },
            Some(int) => quote! { !#int::is_zero(#a) },
        };
    }

    /// `a == b`
    fn eq(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a == #b },
            Some(int) => quote! { #int::is_zero(#int::bit_xor(#a, #b)) },
        };
    }

    /// `target &= value;`
    fn and_assign(
        &self,
        target: &TokenStream,
        value: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #target &= #value; },
            Some(int) => quote! { #target = #int::bit_and(#target, #value); },
        };
    }

    /// `target |= value;`
    fn or_assign(
        &self,
        target: &TokenStream,
        value: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #target |= #value; },
            Some(int) => quote! { #target = #int::bit_or(#target, #value); },
        };
    }

    /// `a.count_ones()`
    fn count_ones(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a.count_ones() },
            Some(int) => quote! { #int::count_ones(#a) },
        };
    }
}

/// Where the methods of the value type are written, and what differs there.
pub(crate) struct FlagSite {
    /// `pub`, or nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    /// `const` for most methods, or nothing.
    pub(crate) konst: Option<TokenStream>,
    /// The same for `from_name`.
    pub(crate) konst_conversion: Option<TokenStream>,
    /// The same for the iterators.
    pub(crate) konst_iterator: Option<TokenStream>,
    /// `#[track_caller]` for methods that make a value, because they can panic.
    pub(crate) track_caller: Option<TokenStream>,
    /// `#[track_caller]` for `from_bits`, which returns `None` for invalid
    /// bits. It can only panic when it stores them.
    pub(crate) track_rejecting: Option<TokenStream>,
    /// The type of the bits.
    pub(crate) raw: TokenStream,
    /// The enum.
    pub(crate) flag: TokenStream,
    /// The code that returns the bits of `self`.
    pub(crate) bits: TokenStream,
    /// The code that makes a value of `__bits`.
    pub(crate) from_bits: TokenStream,
    /// The code that makes an `Option` of `__bits`: `None` if they are not
    /// valid.
    pub(crate) try_from_bits: TokenStream,
    /// The bits of all flags.
    pub(crate) known: TokenStream,
    /// The number 0.
    pub(crate) zero: TokenStream,
    /// The type of the iterator over flags.
    pub(crate) iter_flags: TokenStream,
    /// The type of the iterator over sets with one flag each.
    pub(crate) iter_values: TokenStream,
    /// An iterator over all flags of the enum.
    pub(crate) items: TokenStream,
    pub(crate) ops: BitOps,
}

/// Which methods to write.
pub(crate) enum FlagMethods<'a> {
    /// All of them, as methods of the type.
    Inline,
    /// As methods of the type, but only those that can be `const` on stable.
    /// The others come from the facet crate.
    Stable,
    /// `FlagSet`, with `FlagSetNonConst`'s methods written separately.
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "only the test renderer writes facet traits"
        )
    )]
    /// All of them, for the traits of the facet crate. Those that can't be
    /// `const` go into a trait of their own.
    Facet(&'a mut TokenStream),
}

impl FlagSite {
    /// The methods of the value type.
    pub(crate) fn methods(
        &self,
        target: FlagMethods<'_>,
    ) -> TokenStream {
        let mut methods = TokenStream::new();
        self.construction(&mut methods);
        self.known_bits(&mut methods);
        if !matches!(target, FlagMethods::Stable) {
            self.name_conversion(&mut methods);
        }
        self.flag_conversion(&mut methods);
        match target {
            FlagMethods::Inline => self.non_const(&mut methods),
            FlagMethods::Stable => {}
            FlagMethods::Facet(out) => self.non_const(out),
        }
        self.queries(&mut methods);
        self.algebra(&mut methods);
        self.operations(&mut methods);
        return methods;
    }

    /// `bits`, `from_bits_retain`, `empty`, `all` and `all_unknown`.
    fn construction(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let (raw, bits, from_bits, known, zero) = (
            &self.raw,
            &self.bits,
            &self.from_bits,
            &self.known,
            &self.zero,
        );
        let all_unknown = self.ops.not(known);
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #visibility #konst fn bits(self) -> #raw {
                return #bits;
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn from_bits_retain(__bits: #raw) -> Self {
                return #from_bits;
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn empty() -> Self {
                return Self::from_bits_retain(#zero);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn all() -> Self {
                return Self::from_bits_retain(#known);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn all_unknown() -> Self {
                return Self::from_bits_retain(#all_unknown);
            }
        };
    }

    /// Methods about bits that belong to a flag (known) or to none (unknown).
    fn known_bits(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller, raw) =
            (&self.visibility, &self.konst, &self.track_caller, &self.raw);
        let (track_rejecting, try_from_bits) =
            (&self.track_rejecting, &self.try_from_bits);
        let known_mask = &self.known;
        let unknown_mask = self.ops.not(known_mask);
        let bits = quote! { self.bits() };
        let known = self.ops.and(&bits, known_mask);
        let unknown = self.ops.and(&bits, &unknown_mask);
        let contains_unknown =
            self.ops.nonzero(&quote! { self.unknown_bits() });
        let input = quote! { __bits };
        let retains_unknown =
            self.ops.nonzero(&self.ops.and(&input, &unknown_mask));
        let truncated = self.ops.and(&input, known_mask);
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #visibility #konst fn known_bits(self) -> #raw {
                return #known;
            }

            #[must_use]
            #[inline(always)]
            #visibility #konst fn unknown_bits(self) -> #raw {
                return #unknown;
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn into_known_bits(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn into_unknown_bits(self) -> Self {
                return Self::from_bits_retain(self.unknown_bits());
            }

            #[must_use]
            #[inline(always)]
            #visibility #konst fn contains_unknown_bits(self) -> ::core::primitive::bool {
                return #contains_unknown;
            }

            #[must_use]
            #[inline(always)]
            #track_rejecting
            #visibility #konst fn from_bits(__bits: #raw) -> ::core::option::Option<Self> {
                return if #retains_unknown {
                    ::core::option::Option::None
                }
                else {
                    #try_from_bits
                };
            }

            #[inline(always)]
            #visibility #konst fn try_as_known_bits_only(
                self,
            ) -> ::core::result::Result<Self, Self> {
                return if self.contains_unknown_bits() {
                    ::core::result::Result::Err(self)
                }
                else {
                    ::core::result::Result::Ok(self)
                };
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn from_bits_truncate(__bits: #raw) -> Self {
                return Self::from_bits_retain(#truncated);
            }
        };
    }

    /// `from_name`. It compares text, which is only `const` on nightly.
    fn name_conversion(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, from_konst, track_caller, flag) = (
            &self.visibility,
            &self.konst_conversion,
            &self.track_caller,
            &self.flag,
        );
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #from_konst fn from_name(
                __name: &::core::primitive::str,
            ) -> ::core::option::Option<Self> {
                return match #flag::from_name(__name) {
                    ::core::option::Option::Some(__flag @ _) => {
                        ::core::option::Option::Some(__flag.into_value())
                    }
                    ::core::option::Option::None => ::core::option::Option::None,
                };
            }
        };
    }

    /// `into_flag`: the flag that has exactly these bits.
    fn flag_conversion(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, flag) =
            (&self.visibility, &self.konst, &self.flag);
        let same = self
            .ops
            .eq(&quote! { __flag.raw() }, &quote! { self.bits() });
        quote_into! { out =>
            #[inline(always)]
            #visibility #konst fn into_flag(self) -> ::core::result::Result<#flag, Self> {
                let __items = #flag::items();
                let __max = __items.len();
                let mut __i = 0;

                while __i < __max {
                    let __flag = __items[__i];
                    if #same {
                        return ::core::result::Result::Ok(__flag);
                    }
                    __i += 1;
                }

                return ::core::result::Result::Err(self);
            }
        };
    }

    /// Methods that can't be `const` on stable: the iterators and `contains`.
    fn non_const(
        &self,
        out: &mut TokenStream,
    ) {
        self.iteration(out);
        let (visibility, track_caller) = (&self.visibility, &self.track_caller);
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility fn contains<__T>(self, __that: __T) -> ::core::primitive::bool
            where
                __T: ::core::convert::Into<Self>,
            {
                return self.contains_all(__that.into());
            }
        };
    }

    /// The iterators.
    fn iteration(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, flag) = (&self.visibility, &self.flag);
        let items = &self.items;
        let iterator_konst = &self.konst_iterator;
        let (iter_flags, iter_values) = (&self.iter_flags, &self.iter_values);
        let same = self
            .ops
            .eq(&quote! { __flag.raw() }, &quote! { self.bits() });
        quote_into! { out =>
            #[inline(always)]
            #visibility #iterator_konst fn iter_known_flags(
                self,
            ) -> impl ::core::iter::Iterator<Item = #flag> {
                return #iter_flags {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }

            #[inline(always)]
            #visibility #iterator_konst fn iter(
                self,
            ) -> impl ::core::iter::Iterator<Item = Self> {
                return #iter_values {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }

            #[inline(always)]
            #visibility fn iter_names(
                self,
            ) -> impl ::core::iter::Iterator<Item = (&'static ::core::primitive::str, Self)> {
                return self
                    .iter_known_flags()
                    .map(|__flag| (__flag.name(), __flag.into_value()));
            }

            #[inline(always)]
            #visibility fn iter_defined_names(
            ) -> impl ::core::iter::Iterator<Item = (&'static ::core::primitive::str, Self)> {
                return #items.map(|__flag| (__flag.name(), __flag.into_value()));
            }

            #[inline(always)]
            #visibility fn iter_equal_names(
                self,
            ) -> impl ::core::iter::Iterator<Item = &'static ::core::primitive::str> {
                return #items
                    .filter(move |__flag| {
                        return #same;
                    })
                    .map(|__flag| __flag.name());
            }
        };
    }

    /// Methods that return a `bool`.
    fn queries(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst) = (&self.visibility, &self.konst);
        let known = &self.known;
        let (this, that) = (quote! { self.bits() }, quote! { __that.bits() });
        let empty = self.ops.is_zero(&this);
        let all = self.ops.eq(&self.ops.and(&this, known), known);
        let exactly_all = self.ops.eq(&this, known);
        let both = self.ops.and(&this, &that);
        let intersects = self.ops.nonzero(&both);
        let contains_all = self.ops.eq(&both, &that);
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #visibility #konst fn is_empty(self) -> ::core::primitive::bool {
                return #empty;
            }

            #[must_use]
            #[inline(always)]
            #visibility #konst fn is_all(self) -> ::core::primitive::bool {
                return #all;
            }

            #[must_use]
            #[inline(always)]
            #visibility #konst fn is_exactly_all_known_bits(self) -> ::core::primitive::bool {
                return #exactly_all;
            }

            #[must_use]
            #[inline(always)]
            #visibility #konst fn intersects(self, __that: Self) -> ::core::primitive::bool {
                return #intersects;
            }

            #[must_use]
            #[inline(always)]
            #visibility #konst fn contains_all(self, __that: Self) -> ::core::primitive::bool {
                return #contains_all;
            }
        };
    }

    /// Methods that add and remove flags.
    fn algebra(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let (this, that) = (quote! { self.bits() }, quote! { __that.bits() });
        let inserted = self.ops.or(&this, &that);
        let removed = self.ops.and(&this, &self.ops.not(&that));
        let toggled = self.ops.xor(&this, &that);
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn truncated(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn truncate(&mut self) {
                *self = self.truncated();
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn inserted(self, __that: Self) -> Self {
                return Self::from_bits_retain(#inserted);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn insert(&mut self, __that: Self) {
                *self = self.inserted(__that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn removed(self, __that: Self) -> Self {
                return Self::from_bits_retain(#removed);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn remove(&mut self, __that: Self) {
                *self = self.removed(__that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn toggled(self, __that: Self) -> Self {
                return Self::from_bits_retain(#toggled);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn toggle(&mut self, __that: Self) {
                *self = self.toggled(__that);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn set(&mut self, __that: Self, __value: ::core::primitive::bool) {
                if __value {
                    self.insert(__that);
                }
                else {
                    self.remove(__that);
                }
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn clear(&mut self) {
                *self = Self::empty();
            }
        };
    }

    /// `intersection`, `union` and the other operations on sets.
    fn operations(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let bits = quote! { self.bits() };
        let intersection = self.ops.and(&bits, &quote! { __that.bits() });
        let complemented = self.ops.and(&self.ops.not(&bits), &self.known);
        quote_into! { out =>
            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn intersection(self, __that: Self) -> Self {
                return Self::from_bits_retain(#intersection);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn union(self, __that: Self) -> Self {
                return self.inserted(__that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn difference(self, __that: Self) -> Self {
                return self.removed(__that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn symmetric_difference(self, __that: Self) -> Self {
                return self.toggled(__that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn complemented(self) -> Self {
                return Self::from_bits_retain(#complemented);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn complement(&mut self) {
                *self = self.complemented();
            }
        };
    }
}

/// The same as `FlagSite` for the functions of the enum that return a set.
pub(crate) struct EnumSite {
    /// `pub`, or nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    /// `const`, or nothing.
    pub(crate) konst: Option<TokenStream>,
    /// `#[track_caller]`, because they can panic.
    pub(crate) track_caller: Option<TokenStream>,
    /// The same for `from_bits`, which returns `None` for invalid bits.
    pub(crate) track_rejecting: Option<TokenStream>,
    /// Whether the functions get documentation. Only in the facet crate.
    pub(crate) docs: bool,
    /// The value type, for calling its functions.
    pub(crate) value: TokenStream,
    /// The value type, as the type of a result.
    pub(crate) output: TokenStream,
    /// The type of the bits.
    pub(crate) raw: TokenStream,
    /// The body of `all()`.
    pub(crate) all: TokenStream,
    /// What `all_unknown()` returns.
    pub(crate) all_unknown: TokenStream,
}

impl EnumSite {
    /// Writes one function.
    fn function(
        &self,
        doc: &'static str,
        track_caller: Option<&TokenStream>,
        signature: TokenStream,
        body: &TokenStream,
        out: &mut TokenStream,
    ) {
        let (visibility, konst) = (&self.visibility, &self.konst);
        let doc = self.docs.then(|| quote! { #[doc = #doc] });
        quote_into! { out =>
            #doc
            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn #signature {
                #body
            }
        };
    }

    /// `all()`: every flag.
    pub(crate) fn all(&self) -> TokenStream {
        let output = &self.output;
        let mut method = TokenStream::new();
        self.function(
            " Every variant.",
            self.track_caller.as_ref(),
            quote! { all() -> #output },
            &self.all,
            &mut method,
        );
        return method;
    }

    /// `a.inserted(b)`: both flags.
    pub(crate) fn inserted(&self) -> TokenStream {
        let output = &self.output;
        let mut method = TokenStream::new();
        self.function(
            " Both variants.",
            self.track_caller.as_ref(),
            quote! { inserted(self, __that: Self) -> #output },
            &quote! { return self.into_value().inserted(__that.into_value()); },
            &mut method,
        );
        return method;
    }

    /// Functions that only call the one of the value type with the same name.
    pub(crate) fn delegates(&self) -> TokenStream {
        let (value, output, raw) = (&self.value, &self.output, &self.raw);
        let all_unknown = &self.all_unknown;
        let mut methods = TokenStream::new();
        self.function(
            " `Value::from_bits_retain`.",
            self.track_caller.as_ref(),
            quote! { from_bits_retain(__bits: #raw) -> #output },
            &quote! { return #value::from_bits_retain(__bits); },
            &mut methods,
        );
        self.function(
            " `Value::empty`.",
            self.track_caller.as_ref(),
            quote! { empty() -> #output },
            &quote! { return #value::empty(); },
            &mut methods,
        );
        self.function(
            " `Value::all_unknown`.",
            self.track_caller.as_ref(),
            quote! { all_unknown() -> #output },
            &quote! { return #all_unknown; },
            &mut methods,
        );
        self.function(
            " `Value::from_bits`.",
            self.track_rejecting.as_ref(),
            quote! {
                from_bits(__bits: #raw) -> ::core::option::Option<#output>
            },
            &quote! { return #value::from_bits(__bits); },
            &mut methods,
        );
        self.function(
            " `Value::from_bits_truncate`.",
            self.track_caller.as_ref(),
            quote! { from_bits_truncate(__bits: #raw) -> #output },
            &quote! { return #value::from_bits_truncate(__bits); },
            &mut methods,
        );
        return methods;
    }
}

/// Whether a flag is part of a set, and the code that marks its bits as done.
/// It works like in the crate `bitflags`: all bits of the flag must be there,
/// and at least one of them must be new. So a flag that is 0 is never listed,
/// and `AB = 3` is not listed after `A` and `B`.
fn named_flag(
    ops: &BitOps,
    source: &TokenStream,
    remaining: &TokenStream,
) -> (TokenStream, TokenStream) {
    let bits = quote! { __bits };
    let held = ops.eq(&ops.and(source, &bits), &bits);
    let fresh = ops.nonzero(&ops.and(remaining, &bits));
    let clear = ops.and_assign(remaining, &ops.not(&bits));
    return (quote! { #held && #fresh }, clear);
}

/// The code that writes a set as text, such as `Read | Write | 0x80`. `hex`
/// turns the rest into a number that can be written like that.
pub(crate) fn format_body(
    flag: &TokenStream,
    bits: &TokenStream,
    ops: &BitOps,
    hex: impl Fn(&TokenStream) -> TokenStream,
) -> TokenStream {
    let remaining = quote! { __remaining };
    let (named, clear) = named_flag(ops, &quote! { __source }, &remaining);
    let left = ops.nonzero(&remaining);
    let hex = hex(&remaining);
    return quote! {
        let __source = #bits;
        let mut __remaining = __source;
        let mut __first = true;
        let __items = #flag::items();
        let mut __index = 0;

        while __index < __items.len() {
            let __flag = __items[__index];
            let __bits = __flag.raw();
            __index += 1;

            if #named {
                if !__first {
                    __formatter.write_str(" | ")?;
                }
                __formatter.write_str(__flag.name())?;
                __first = false;
                #clear
            }
        }

        if #left {
            if !__first {
                __formatter.write_str(" | ")?;
            }
            return ::core::fmt::Write::write_fmt(
                __formatter,
                ::core::format_args!(
                    "0x{:x}",
                    #hex,
                ),
            );
        }

        return ::core::result::Result::Ok(());
    };
}

/// What can be wrong with a text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ParseFailure {
    Empty,
    InvalidHex,
    UnknownName,
}

impl Named for ParseFailure {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Empty, "empty flag"),
        (Self::InvalidHex, "invalid hexadecimal flag bits"),
        (Self::UnknownName, "unknown flag name"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(ParseFailure::TABLE, 0);

impl ParseFailure {
    /// The name in the facet crate.
    #[cfg_attr(not(test), allow(dead_code))]
    #[testable]
    fn variant(self) -> Ident {
        let name = match self {
            Self::Empty => "Empty",
            Self::InvalidHex => "InvalidHex",
            Self::UnknownName => "UnknownName",
        };
        return format_ident!("{name}");
    }
}

/// What Serde says it expects for a flag.
pub(crate) const SERDE_FLAG_EXPECTED: &str = "a declared flag name";
/// What Serde says it expects for a set.
pub(crate) const SERDE_FLAGS_EXPECTED: &str =
    "a string of flag names and hexadecimal bits separated by |";

/// An error when Serde reads a flag (ADR 0007), and the name of the constant
/// that holds its message.
#[testable(level = 1)]
pub(crate) struct EnumFailure {
    pub(crate) failure: Failure,
    pub(crate) name: &'static str,
    #[cfg_attr(not(test), allow(dead_code))]
    doc: &'static str,
}

/// There is no flag with this name, or with this number.
pub(crate) const ENUM_FAILURES: [EnumFailure; 2] = [
    EnumFailure {
        failure: Failure::FlagName,
        name: "FAILURE_FLAG_NAME",
        doc: "Serde read a name no variant has: \
            `Perm: unknown flag name`.",
    },
    EnumFailure {
        failure: Failure::FlagValue,
        name: "FAILURE_FLAG_VALUE",
        doc: "Serde read a raw value no variant has: \
            `Perm: unknown flag value`.",
    },
];

/// How Serde writes flags: `serde = auto`, `name` or `value`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SerdeRepr {
    /// As names in formats for people, such as JSON. Otherwise as a number.
    Auto,
    /// Always as names.
    Name,
    /// Always as a number.
    Value,
}

impl Named for SerdeRepr {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Auto, "auto"),
        (Self::Name, "name"),
        (Self::Value, "value"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(<SerdeRepr as Named>::TABLE, 0);

impl SerdeRepr {
    /// The name in the facet crate.
    pub(crate) fn variant(self) -> Ident {
        let name = self.name();
        let (first, rest) = name.split_at(1);
        return format_ident!("{}{rest}", first.to_uppercase());
    }

    /// The code that decides if names are used.
    pub(crate) fn names(
        self,
        human_readable: TokenStream,
    ) -> TokenStream {
        return match self {
            Self::Auto => human_readable,
            Self::Name => quote! { true },
            Self::Value => quote! { false },
        };
    }
}

/// The code that reads a text such as `Read | Write | 0x80`, exactly as it is
/// written. Other spaces are an error. `fail` is the error to return, and `hex`
/// reads the number.
pub(crate) fn parse_body(
    flag: &TokenStream,
    raw: &TokenStream,
    zero: &TokenStream,
    ops: &BitOps,
    fail: impl Fn(ParseFailure) -> TokenStream,
    hex: impl Fn(&TokenStream, &TokenStream) -> TokenStream,
) -> TokenStream {
    let empty = fail(ParseFailure::Empty);
    let invalid_hex = fail(ParseFailure::InvalidHex);
    let unknown = fail(ParseFailure::UnknownName);
    // `from_str_radix` accepts `+5`, but `0x+5` is no number.
    let parsed_hex = hex(&quote! { __hex }, &invalid_hex);
    let add = ops.or_assign(&quote! { __bits }, &quote! { __value });
    return quote! {
        let mut __bits: #raw = #zero;

        if !__source.is_empty() {
            for __part in __source.split(" | ") {
                if __part.is_empty() {
                    return ::core::result::Result::Err(#empty);
                }

                let __value = if let ::core::option::Option::Some(__hex @ _) =
                    __part.strip_prefix("0x")
                {
                    if __hex.is_empty() || __hex.starts_with('+') {
                        return ::core::result::Result::Err(#invalid_hex);
                    }
                    #parsed_hex
                }
                else {
                    match #flag::from_name(__part) {
                        ::core::option::Option::Some(__flag @ _) => {
                            __flag.raw()
                        }
                        ::core::option::Option::None => {
                            return ::core::result::Result::Err(#unknown);
                        }
                    }
                };

                #add
            }
        }
    };
}

/// The three iterators: over all flags of the enum, over the flags of a set,
/// and over a set as smaller sets. Only the last one also returns bits that
/// belong to no flag, if they are a valid set by themselves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IterKind {
    Items,
    Flags,
    Values,
}

/// The code of an iterator. `try_make` is the function that checks bits and
/// makes a set of them.
pub(crate) fn iter_fns(
    kind: IterKind,
    flag: &TokenStream,
    zero: &TokenStream,
    ops: &BitOps,
    try_make: &TokenStream,
) -> TokenStream {
    let remaining = quote! { self.remaining };
    let (named, clear) = named_flag(ops, &quote! { self.source }, &remaining);
    let left = ops.nonzero(&remaining);
    let named_items = |item: TokenStream| {
        return quote! {
            let __items = #flag::items();
            while self.index < __items.len() && #left {
                let __flag = __items[self.index];
                let __bits = __flag.raw();
                self.index += 1;
                if #named {
                    #clear
                    return ::core::option::Option::Some(#item);
                }
            }
        };
    };
    let next = match kind {
        IterKind::Items => quote! {
            fn next(&mut self) -> ::core::option::Option<Self::Item> {
                let __items = #flag::items();
                if self.index < __items.len() {
                    let __next = __items[self.index];
                    self.index += 1;
                    return ::core::option::Option::Some(__next);
                }

                return ::core::option::Option::None;
            }
        },
        IterKind::Flags => {
            let named = named_items(quote! { __flag });
            quote! {
                fn next(&mut self) -> ::core::option::Option<Self::Item> {
                    #named

                    return ::core::option::Option::None;
                }
            }
        }
        IterKind::Values => {
            let named = named_items(quote! { __flag.into_value() });
            quote! {
                fn next(&mut self) -> ::core::option::Option<Self::Item> {
                    #named

                    if #left {
                        let __unknown = self.remaining;
                        self.remaining = #zero;
                        return match #try_make(__unknown) {
                            ::core::result::Result::Ok(__it @ _) => {
                                ::core::option::Option::Some(__it)
                            }
                            ::core::result::Result::Err(_) => {
                                ::core::option::Option::None
                            }
                        };
                    }

                    return ::core::option::Option::None;
                }
            }
        }
    };
    // Each step uses at least one bit, so there can't be more steps than bits.
    let count = ops.count_ones(&remaining);
    let size_hint = match kind {
        IterKind::Items => quote! {
            #[inline(always)]
            fn size_hint(
                &self,
            ) -> (::core::primitive::usize, ::core::option::Option<::core::primitive::usize>) {
                let __left = #flag::items().len() - self.index;

                return (__left, ::core::option::Option::Some(__left));
            }
        },
        // The bits that are left may be no valid set, and then nothing follows.
        IterKind::Flags | IterKind::Values => quote! {
            #[inline(always)]
            fn size_hint(
                &self,
            ) -> (::core::primitive::usize, ::core::option::Option<::core::primitive::usize>) {
                return (0, ::core::option::Option::Some(#count as ::core::primitive::usize));
            }
        },
    };
    return quote! {
        #next

        #size_hint
    };
}
