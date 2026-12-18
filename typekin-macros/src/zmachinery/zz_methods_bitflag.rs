//! The value-type methods of `bitflag` as one table, with the bodies of its
//! text grammar and iterators: a type's inherent functions and generated
//! helpers are one instance, the facet crate's `FlagSet`, `FlagSetNonConst`,
//! `facet::flags::format`, `facet::flags::parse`, and iterators (ADR 0038) the
//! other.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;

use crate::zmachinery::zz_lib::{
    Failure,
    Named,
};
use crate::zmachinery::zz_quote::{
    quote,
    quote_into,
};

/// How a site combines bits: the primitive's operators (a type's own
/// code), or the facet crate's `num::Int` methods at `int`, which generic code
/// needs.
pub(crate) struct BitOps {
    pub(crate) int: Option<TokenStream>,
}

impl BitOps {
    pub(crate) fn and(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a & #b },
            Some(int) => quote! { #int::bit_and(#a, #b) },
        };
    }

    pub(crate) fn or(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a | #b },
            Some(int) => quote! { #int::bit_or(#a, #b) },
        };
    }

    pub(crate) fn xor(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a ^ #b },
            Some(int) => quote! { #int::bit_xor(#a, #b) },
        };
    }

    pub(crate) fn not(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { !#a },
            Some(int) => quote! { #int::bit_not(#a) },
        };
    }

    /// `a == 0`.
    pub(crate) fn is_zero(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a == 0 },
            Some(int) => quote! { #int::is_zero(#a) },
        };
    }

    /// `a != 0`.
    pub(crate) fn nonzero(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a != 0 },
            Some(int) => quote! { !#int::is_zero(#a) },
        };
    }

    /// `a == b`.
    pub(crate) fn eq(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a == #b },
            Some(int) => quote! { #int::is_zero(#int::bit_xor(#a, #b)) },
        };
    }

    /// The statement `target &= value;`.
    pub(crate) fn and_assign(
        &self,
        target: &TokenStream,
        value: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #target &= #value; },
            Some(int) => quote! { #target = #int::bit_and(#target, #value); },
        };
    }

    /// The statement `target |= value;`.
    pub(crate) fn or_assign(
        &self,
        target: &TokenStream,
        value: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #target |= #value; },
            Some(int) => quote! { #target = #int::bit_or(#target, #value); },
        };
    }

    /// `a.count_ones()`.
    pub(crate) fn count_ones(
        &self,
        a: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a.count_ones() },
            Some(int) => quote! { #int::count_ones(#a) },
        };
    }
}

/// One instance of the value-type methods: the inline inherent functions,
/// or the facet trait's defaults.
pub(crate) struct FlagSite {
    /// `pub` inline, nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    /// The value functions' `const`, `from_name`'s, and the iterators'.
    pub(crate) konst: Option<TokenStream>,
    pub(crate) konst_conversion: Option<TokenStream>,
    pub(crate) konst_iterator: Option<TokenStream>,
    /// `#[track_caller]` on functions that build a value through
    /// `from_bits_retain`, which validates; the masks and queries read raw
    /// bits and build none.
    pub(crate) track_caller: Option<TokenStream>,
    /// The bits' type: the repr, or `Self::Raw`.
    pub(crate) raw: TokenStream,
    /// The flag enum: its name, or `Self::Flag`.
    pub(crate) flag: TokenStream,
    /// `bits()`'s body, an expression of `self`.
    pub(crate) bits: TokenStream,
    /// `from_bits_retain(bits)`'s body, an expression of `bits`.
    pub(crate) from_bits: TokenStream,
    /// The variants' union as raw bits, a constant every mask reads, so no
    /// mask builds `all()`: `KNOWN`, or `Self::ALL`.
    pub(crate) known: TokenStream,
    /// Zero bits.
    pub(crate) zero: TokenStream,
    /// The flag and value iterators' paths, which take `source`,
    /// `remaining`, and `index`.
    pub(crate) iter_flags: TokenStream,
    pub(crate) iter_values: TokenStream,
    /// An iterator over the flag enum's variants: `Flag::iter()`, or the
    /// facet's `IterItems`.
    pub(crate) items: TokenStream,
    pub(crate) ops: BitOps,
}

/// Which parts of the table to write. The facet crate supplies every method
/// to generic callers, even where a concrete type keeps a const method.
pub(crate) enum FlagMethods<'a> {
    /// No facet: all methods are inherent.
    Inline,
    /// Inherent methods alongside the facet crate: only the stable const group.
    Stable,
    /// `FlagSet`, with `FlagSetNonConst`'s methods written separately.
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "only the test renderer writes facet traits"
        )
    )]
    Facet(&'a mut TokenStream),
}

impl FlagSite {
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

    /// `bits`, `from_bits_retain`, `empty`, and the `all*` values.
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

    /// Splitting bits into the declared (known) and the other ones.
    fn known_bits(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller, raw) =
            (&self.visibility, &self.konst, &self.track_caller, &self.raw);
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
            #track_caller
            #visibility #konst fn from_bits(__bits: #raw) -> ::core::option::Option<Self> {
                return if #retains_unknown {
                    ::core::option::Option::None
                }
                else {
                    ::core::option::Option::Some(Self::from_bits_retain(__bits))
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

    /// `from_name`: the enum's string match needs nightly for `const`.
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

    /// `into_flag`: a search by raw bits, const on stable.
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

    /// The iterators and generic `contains` (`Into`), never const on stable.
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

    /// The iterators over flags, values and names.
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

    /// `is_empty` … `contains_all`.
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

    /// The set algebra: `truncated` … `clear`.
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

    /// The set algebra, continued: `intersection` … `complement`.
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

/// One instance of the flag enum's functions that build its value type:
/// the inline enum's, or the facet crate `FlagEnum`'s defaults.
pub(crate) struct EnumSite {
    /// `pub` inline, nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    pub(crate) konst: Option<TokenStream>,
    /// `#[track_caller]` on the functions, which build through
    /// `from_bits_retain`.
    pub(crate) track_caller: Option<TokenStream>,
    /// Whether each function carries its documentation (the facet crate's).
    pub(crate) docs: bool,
    /// Where the value type's functions are: its name, or `<Self::Value as
    /// FlagSet>`.
    pub(crate) value: TokenStream,
    /// The value type: its name, or `Self::Value`.
    pub(crate) output: TokenStream,
    /// The bits' type: the repr, or `<Self::Value as Typekin>::Raw`.
    pub(crate) raw: TokenStream,
    /// `all()`'s statements: the value of the variants' union, or
    /// `FlagSet::all()`.
    pub(crate) all: TokenStream,
    /// `all_unknown()`'s value.
    pub(crate) all_unknown: TokenStream,
}

impl EnumSite {
    /// One function of `signature`, documented by `doc` where the site
    /// documents.
    fn function(
        &self,
        doc: &'static str,
        signature: TokenStream,
        body: &TokenStream,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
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

    /// `all()`: every variant.
    pub(crate) fn all(&self) -> TokenStream {
        let output = &self.output;
        let mut method = TokenStream::new();
        self.function(
            " Every variant.",
            quote! { all() -> #output },
            &self.all,
            &mut method,
        );
        return method;
    }

    /// `inserted`: both variants.
    pub(crate) fn inserted(&self) -> TokenStream {
        let output = &self.output;
        let mut method = TokenStream::new();
        self.function(
            " Both variants.",
            quote! { inserted(self, __that: Self) -> #output },
            &quote! { return self.into_value().inserted(__that.into_value()); },
            &mut method,
        );
        return method;
    }

    /// The value type's constructors, delegated: `from_bits_retain`,
    /// `empty`, the `all*` values, `from_bits`, and `from_bits_truncate`.
    pub(crate) fn delegates(&self) -> TokenStream {
        let (value, output, raw) = (&self.value, &self.output, &self.raw);
        let all_unknown = &self.all_unknown;
        let mut methods = TokenStream::new();
        self.function(
            " `Value::from_bits_retain`.",
            quote! { from_bits_retain(__bits: #raw) -> #output },
            &quote! { return #value::from_bits_retain(__bits); },
            &mut methods,
        );
        self.function(
            " `Value::empty`.",
            quote! { empty() -> #output },
            &quote! { return #value::empty(); },
            &mut methods,
        );
        self.function(
            " `Value::all_unknown`.",
            quote! { all_unknown() -> #output },
            &quote! { return #all_unknown; },
            &mut methods,
        );
        self.function(
            " `Value::from_bits`.",
            quote! {
                from_bits(__bits: #raw) -> ::core::option::Option<#output>
            },
            &quote! { return #value::from_bits(__bits); },
            &mut methods,
        );
        self.function(
            " `Value::from_bits_truncate`.",
            quote! { from_bits_truncate(__bits: #raw) -> #output },
            &quote! { return #value::from_bits_truncate(__bits); },
            &mut methods,
        );
        return methods;
    }
}

/// The `bitflags` rule for a flag of raw bits `bits` in a value of bits
/// `source`, of which `remaining` are not named yet: the flag is named
/// while `source` holds all of it and `remaining` some of it, so a zero
/// flag is never named and a flag that only repeats named ones is skipped.
/// The condition, and the statement that clears `bits` from `remaining`.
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

/// The body of a `Display` for flag bits `bits`: the names of the flags of
/// `flag` the bits hold (`named_flag`) joined by ` | `, then the remaining
/// bits in hexadecimal, `hex(remaining)` (a `LowerHex` value of the
/// unsigned bits).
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

/// Why a text is not flag names and hexadecimal bits.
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

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = ParseFailure::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl ParseFailure {
    /// The facet crate's `Rejection` variant.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn variant(self) -> Ident {
        let name = match self {
            Self::Empty => "Empty",
            Self::InvalidHex => "InvalidHex",
            Self::UnknownName => "UnknownName",
        };
        return format_ident!("{name}");
    }
}

/// What a flag's `Deserialize` expects: its name.
pub(crate) const SERDE_FLAG_EXPECTED: &str = "a declared flag name";
/// What a value's `Deserialize` expects.
pub(crate) const SERDE_FLAGS_EXPECTED: &str =
    "a string of flag names and hexadecimal bits separated by |";

/// A failure of the flag enum's `Deserialize`, worded for the enum (ADR
/// 0007), and the facet crate's `FlagEnum` constant holding its message.
pub(crate) struct EnumFailure {
    pub(crate) failure: Failure,
    pub(crate) name: &'static str,
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) doc: &'static str,
}

/// The flag enum's failures: a name, or a raw value, no variant has.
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

/// How bitflag serde represents the enum and the value type:
/// `serde = auto | name | value`, the facet crate's `FlagRepr`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SerdeRepr {
    /// `auto`: names in human-readable formats, the raw value otherwise.
    Auto,
    /// `name`: always names.
    Name,
    /// `value`: always the raw value.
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

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = <SerdeRepr as Named>::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl SerdeRepr {
    /// The facet crate's `FlagRepr` variant: the name, capitalized.
    pub(crate) fn variant(self) -> Ident {
        let name = self.name();
        let (first, rest) = name.split_at(1);
        return format_ident!("{}{rest}", first.to_uppercase());
    }

    /// Whether to use names, where a format's `human_readable` tells.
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

/// The statements that parse `source`, `|`-separated names of `flag` and
/// hexadecimal bits, into `bits` (of `raw`, from `zero`); `fail` builds the
/// error of each failure, and `hex(hex, invalid)` is the expression of the
/// bits of the digits `hex`, which returns `invalid` where they are none.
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
    let parsed_hex = hex(&quote! { __hex }, &invalid_hex);
    let add = ops.or_assign(&quote! { __bits }, &quote! { __value });
    return quote! {
        let mut __bits: #raw = #zero;

        if !__source.is_empty() {
            for __part in __source.split('|') {
                let __part = __part.trim();
                if __part.is_empty() {
                    return ::core::result::Result::Err(#empty);
                }

                let __value = if let ::core::option::Option::Some(__hex @ _) =
                    __part.strip_prefix("0x")
                {
                    if __hex.is_empty() {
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

/// The iterators over a flag enum's items (`IterItems`), a value's flags
/// (`IterFlags`), and its values (`IterValues`). The last two hold raw
/// bits, `source` and the `remaining` bits not named yet, and follow the
/// rule of `Display` (`named_flag`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IterKind {
    Items,
    Flags,
    Values,
}

/// `next` and `size_hint` of the iterator `kind` over the items of `flag`:
/// `zero` is zero bits, and `track_caller` marks the `next` that builds
/// values (`IterValues`).
pub(crate) fn iter_fns(
    kind: IterKind,
    flag: &TokenStream,
    zero: &TokenStream,
    ops: &BitOps,
    track_caller: Option<&TokenStream>,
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
                #track_caller
                fn next(&mut self) -> ::core::option::Option<Self::Item> {
                    #named

                    if #left {
                        let __unknown = self.remaining;
                        self.remaining = #zero;
                        return ::core::option::Option::Some(
                            <Self::Item>::from_bits_retain(__unknown),
                        );
                    }

                    return ::core::option::Option::None;
                }
            }
        }
    };
    // Each item clears at least one remaining bit; `IterValues` yields one
    // while any is left.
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
        IterKind::Flags => quote! {
            #[inline(always)]
            fn size_hint(
                &self,
            ) -> (::core::primitive::usize, ::core::option::Option<::core::primitive::usize>) {
                return (0, ::core::option::Option::Some(#count as ::core::primitive::usize));
            }
        },
        IterKind::Values => quote! {
            #[inline(always)]
            fn size_hint(
                &self,
            ) -> (::core::primitive::usize, ::core::option::Option<::core::primitive::usize>) {
                let __most = #count as ::core::primitive::usize;
                let __least = if __most == 0 { 0 } else { 1 };
                return (__least, ::core::option::Option::Some(__most));
            }
        },
    };
    return quote! {
        #next

        #size_hint
    };
}
