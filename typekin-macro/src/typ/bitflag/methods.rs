//! The methods of a bitflag, such as `contains_all`, `insert` and `iter`.
//!
//! They are needed in two places: as traits in the facet module (ADR 0038), and
//! as methods of your own type, because only there they can be `const` on
//! stable. In the facet module, `Self::Raw` is used instead of `u8`, and
//! `Int::bit_and(a, b)` instead of `a & b`. So each method is written once, and
//! a few settings say what differs (`FlagSite`, `EnumSite`, `BitOps`).

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use testable::testable;

use crate::machinery::lib::{
    Failure,
    Named,
    assert_in_order,
};

/// How to write operators. Normally `a & b`. In the facet module the type is
/// not known, so `int` is its trait for integers, and this becomes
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
}

/// Where the methods of the value type are written, and what differs there.
pub(crate) struct FlagSite {
    /// `pub`, or nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    /// `const` for most methods, or nothing.
    pub(crate) konst: Option<TokenStream>,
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
    /// The code that makes a value of `bits`.
    pub(crate) from_bits: TokenStream,
    /// The code that makes an `Option` of `bits`: `None` if they are not
    /// valid.
    pub(crate) try_from_bits: TokenStream,
    /// The bits of all flags.
    pub(crate) known: TokenStream,
    /// The number 0.
    pub(crate) zero: TokenStream,
    pub(crate) ops: BitOps,
}

impl FlagSite {
    /// The methods of the value type that can be `const` on stable. The other
    /// ones are only in the facet module.
    pub(crate) fn methods(&self) -> TokenStream {
        let mut methods = TokenStream::new();
        self.construction(&mut methods);
        self.known_bits(&mut methods);
        self.flag_conversion(&mut methods);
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
        out.extend(quote! {
            #[must_use]
            #[inline(always)]
            #visibility #konst fn bits(self) -> #raw {
                return #bits;
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn from_bits_retain(bits: #raw) -> Self {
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
        });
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
        let input = quote! { bits };
        let retains_unknown =
            self.ops.nonzero(&self.ops.and(&input, &unknown_mask));
        let truncated = self.ops.and(&input, known_mask);
        out.extend(quote! {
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
            #visibility #konst fn from_bits(bits: #raw) -> ::core::option::Option<Self> {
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
            #visibility #konst fn from_bits_truncate(bits: #raw) -> Self {
                return Self::from_bits_retain(#truncated);
            }
        });
    }

    /// `into_flag`: the flag that has exactly these bits.
    fn flag_conversion(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, flag) =
            (&self.visibility, &self.konst, &self.flag);
        let same = self.ops.eq(&quote! { flag.raw() }, &quote! { self.bits() });
        out.extend(quote! {
            #[inline(always)]
            #visibility #konst fn into_flag(self) -> ::core::result::Result<#flag, Self> {
                let items = #flag::items();
                let max = items.len();
                let mut i = 0;

                while i < max {
                    let flag = items[i];
                    if #same {
                        return ::core::result::Result::Ok(flag);
                    }
                    i += 1;
                }

                return ::core::result::Result::Err(self);
            }
        });
    }

    /// Methods that return a `bool`.
    fn queries(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst) = (&self.visibility, &self.konst);
        let known = &self.known;
        let (this, that) = (quote! { self.bits() }, quote! { that.bits() });
        let empty = self.ops.is_zero(&this);
        let all = self.ops.eq(&self.ops.and(&this, known), known);
        let exactly_all = self.ops.eq(&this, known);
        let both = self.ops.and(&this, &that);
        let intersects = self.ops.nonzero(&both);
        let contains_all = self.ops.eq(&both, &that);
        out.extend(quote! {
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
            #visibility #konst fn intersects(self, that: Self) -> ::core::primitive::bool {
                return #intersects;
            }

            #[must_use]
            #[inline(always)]
            #visibility #konst fn contains_all(self, that: Self) -> ::core::primitive::bool {
                return #contains_all;
            }
        });
    }

    /// Methods that add and remove flags.
    fn algebra(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let (this, that) = (quote! { self.bits() }, quote! { that.bits() });
        let inserted = self.ops.or(&this, &that);
        let removed = self.ops.and(&this, &self.ops.not(&that));
        let toggled = self.ops.xor(&this, &that);
        out.extend(quote! {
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
            #visibility #konst fn inserted(self, that: Self) -> Self {
                return Self::from_bits_retain(#inserted);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn insert(&mut self, that: Self) {
                *self = self.inserted(that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn removed(self, that: Self) -> Self {
                return Self::from_bits_retain(#removed);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn remove(&mut self, that: Self) {
                *self = self.removed(that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn toggled(self, that: Self) -> Self {
                return Self::from_bits_retain(#toggled);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn toggle(&mut self, that: Self) {
                *self = self.toggled(that);
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn set(&mut self, that: Self, value: ::core::primitive::bool) {
                if value {
                    self.insert(that);
                }
                else {
                    self.remove(that);
                }
            }

            #[inline(always)]
            #track_caller
            #visibility #konst fn clear(&mut self) {
                *self = Self::empty();
            }
        });
    }

    /// `intersection`, `union` and the other operations on sets.
    fn operations(
        &self,
        out: &mut TokenStream,
    ) {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let bits = quote! { self.bits() };
        let intersection = self.ops.and(&bits, &quote! { that.bits() });
        let complemented = self.ops.and(&self.ops.not(&bits), &self.known);
        out.extend(quote! {
            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn intersection(self, that: Self) -> Self {
                return Self::from_bits_retain(#intersection);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn union(self, that: Self) -> Self {
                return self.inserted(that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn difference(self, that: Self) -> Self {
                return self.removed(that);
            }

            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn symmetric_difference(self, that: Self) -> Self {
                return self.toggled(that);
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
        });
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
    /// Whether the functions get documentation. Only in the facet module.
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
        out.extend(quote! {
            #doc
            #[must_use]
            #[inline(always)]
            #track_caller
            #visibility #konst fn #signature {
                #body
            }
        });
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
            quote! { inserted(self, that: Self) -> #output },
            &quote! { return self.into_value().inserted(that.into_value()); },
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
            quote! { from_bits_retain(bits: #raw) -> #output },
            &quote! { return #value::from_bits_retain(bits); },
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
                from_bits(bits: #raw) -> ::core::option::Option<#output>
            },
            &quote! { return #value::from_bits(bits); },
            &mut methods,
        );
        self.function(
            " `Value::from_bits_truncate`.",
            self.track_caller.as_ref(),
            quote! { from_bits_truncate(bits: #raw) -> #output },
            &quote! { return #value::from_bits_truncate(bits); },
            &mut methods,
        );
        return methods;
    }
}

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
    /// The name in the facet module.
    pub(crate) fn variant(self) -> Ident {
        let name = self.name();
        let (first, rest) = name.split_at(1);
        return format_ident!("{}{rest}", first.to_uppercase());
    }

    /// The code that decides if names are used.
    #[cfg(test)]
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
