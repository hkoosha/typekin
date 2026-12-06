//! The value-type methods of `bitflag` as one table, with the bodies of its
//! text grammar and iterators: a type's inherent functions and generated
//! helpers are one instance, the runtime's `FlagSet`, `FlagSetNonConst`,
//! `rt::flags::format`, `rt::flags::parse`, and iterators (ADR 0051) the
//! other.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};

use crate::zmachinery::zz_lib::Named;

/// How a site combines bits: the primitive's operators (a type's own
/// code), or the runtime's `num::Int` methods at `int`, which generic code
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

    /// `a != b`.
    pub(crate) fn ne(
        &self,
        a: &TokenStream,
        b: &TokenStream,
    ) -> TokenStream {
        return match &self.int {
            None => quote! { #a != #b },
            Some(int) => quote! { !#int::is_zero(#int::bit_xor(#a, #b)) },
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

/// Where a value-type method lives in the runtime: `FlagSet` (`const`
/// under `rt_nightly`), or `FlagSetNonConst` (iterators, and `contains`,
/// generic over `Into`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FlagTrait {
    Set,
    SetNonConst,
}

/// One value-type method, rendered.
pub(crate) struct FlagMethod {
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) holder: FlagTrait,
    pub(crate) tokens: TokenStream,
}

/// One instance of the value-type methods: the inline inherent functions,
/// or the runtime trait's defaults.
pub(crate) struct FlagSite {
    /// `pub` inline, nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    /// The value functions' `const`, `from_name`'s, and the iterators'.
    pub(crate) konst: Option<TokenStream>,
    pub(crate) konst_conversion: Option<TokenStream>,
    pub(crate) konst_iterator: Option<TokenStream>,
    /// `#[track_caller]` on functions that build through
    /// `from_bits_retain`.
    pub(crate) track_caller: Option<TokenStream>,
    /// The bits' type: the repr, or `Self::Raw`.
    pub(crate) raw: TokenStream,
    /// The flag enum: its name, or `Self::Flag`.
    pub(crate) flag: TokenStream,
    /// `bits()`'s body, an expression of `self`.
    pub(crate) bits: TokenStream,
    /// `from_bits_retain(bits)`'s body, an expression of `bits`.
    pub(crate) from_bits: TokenStream,
    /// `all()`'s body.
    pub(crate) all: TokenStream,
    /// Zero bits.
    pub(crate) zero: TokenStream,
    /// The flag and value iterators' paths.
    pub(crate) iter_flags: TokenStream,
    pub(crate) iter_values: TokenStream,
    /// An iterator over the flag enum's variants: `Flag::iter()`, or the
    /// runtime's `IterItems`.
    pub(crate) items: TokenStream,
    pub(crate) ops: BitOps,
}

impl FlagSite {
    /// The methods, in the order of the inline value type's impl.
    pub(crate) fn methods(&self) -> Vec<FlagMethod> {
        let mut methods = self.construction();
        methods.extend(self.known_bits());
        methods.extend(self.names());
        methods.extend(self.iteration());
        methods.extend(self.queries());
        methods.extend(self.algebra());
        methods.extend(self.operations());
        return methods;
    }

    fn set(tokens: TokenStream) -> FlagMethod {
        return FlagMethod {
            holder: FlagTrait::Set,
            tokens,
        };
    }

    fn set_non_const(tokens: TokenStream) -> FlagMethod {
        return FlagMethod {
            holder: FlagTrait::SetNonConst,
            tokens,
        };
    }

    /// `bits`, `from_bits_retain`, `empty`, and the `all*` values.
    fn construction(&self) -> Vec<FlagMethod> {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let (raw, bits, from_bits, all, zero) = (
            &self.raw,
            &self.bits,
            &self.from_bits,
            &self.all,
            &self.zero,
        );
        let all_unknown = self.ops.not(&quote! { Self::all().bits() });
        return [
            quote! {
                #[must_use]
                #[inline(always)]
                #visibility #konst fn bits(self) -> #raw {
                    return #bits;
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn from_bits_retain(bits: #raw) -> Self {
                    return #from_bits;
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn empty() -> Self {
                    return Self::from_bits_retain(#zero);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn all() -> Self {
                    return #all;
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn all_named() -> Self {
                    return Self::all();
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn all_known() -> Self {
                    return Self::all();
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn all_unknown() -> Self {
                    return Self::from_bits_retain(#all_unknown);
                }
            },
        ]
        .into_iter()
        .map(Self::set)
        .collect();
    }

    /// Splitting bits into the declared (known) and the other ones.
    fn known_bits(&self) -> Vec<FlagMethod> {
        let (visibility, konst, track_caller, raw) =
            (&self.visibility, &self.konst, &self.track_caller, &self.raw);
        let all_bits = quote! { Self::all().bits() };
        let known = self.ops.and(&quote! { self.bits() }, &all_bits);
        let unknown = self
            .ops
            .and(&quote! { self.bits() }, &self.ops.not(&all_bits));
        let contains_unknown = self.ops.ne(
            &quote! { self.unknown_bits() },
            &quote! { Self::empty().bits() },
        );
        return [
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn known_bits(self) -> #raw {
                    return #known;
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn unknown_bits(self) -> #raw {
                    return #unknown;
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn into_known_bits(self) -> Self {
                    return Self::from_bits_retain(self.known_bits());
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn into_unknown_bits(self) -> Self {
                    return Self::from_bits_retain(self.unknown_bits());
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn contains_unknown_bits(self) -> bool {
                    return #contains_unknown;
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn from_bits(bits: #raw) -> ::core::option::Option<Self> {
                    let value = Self::from_bits_retain(bits);
                    return if value.contains_unknown_bits() {
                        ::core::option::Option::None
                    }
                    else {
                        ::core::option::Option::Some(value)
                    };
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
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
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn from_bits_truncate(bits: #raw) -> Self {
                    return Self::from_bits_retain(bits).truncated();
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn truncated_into_known_bits(self) -> Self {
                    return self.truncated();
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn truncate_into_known_bits(&mut self) {
                    self.truncate();
                }
            },
        ]
        .into_iter()
        .map(Self::set)
        .collect();
    }

    /// `from_name` and `into_flag`: between flag names, flags and values.
    fn names(&self) -> Vec<FlagMethod> {
        let (visibility, konst, track_caller, flag) = (
            &self.visibility,
            &self.konst,
            &self.track_caller,
            &self.flag,
        );
        let from_konst = &self.konst_conversion;
        let same = self.ops.eq(
            &quote! { flag.into_value().bits() },
            &quote! { self.bits() },
        );
        return [
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #from_konst fn from_name(
                    name: &str,
                ) -> ::core::option::Option<Self> {
                    return match #flag::from_name(name) {
                        ::core::option::Option::Some(flag) => {
                            ::core::option::Option::Some(flag.into_value())
                        }
                        ::core::option::Option::None => ::core::option::Option::None,
                    };
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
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
            },
        ]
        .into_iter()
        .map(Self::set)
        .collect();
    }

    /// The iterators over flags, values and names.
    fn iteration(&self) -> Vec<FlagMethod> {
        let (visibility, flag) = (&self.visibility, &self.flag);
        let items = &self.items;
        let iterator_konst = &self.konst_iterator;
        let (iter_flags, iter_values) = (&self.iter_flags, &self.iter_values);
        return [
            quote! {
                #[inline(always)]
                #visibility #iterator_konst fn iter_known_flags(
                    self,
                ) -> impl ::core::iter::Iterator<Item = #flag> {
                    return #iter_flags {
                        value: self,
                        index: 0,
                    };
                }
            },
            quote! {
                #[inline(always)]
                #visibility #iterator_konst fn iter(
                    self,
                ) -> impl ::core::iter::Iterator<Item = Self> {
                    return #iter_values {
                        value: self,
                        index: 0,
                    };
                }
            },
            quote! {
                #[inline(always)]
                #visibility fn iter_names(
                    self,
                ) -> impl ::core::iter::Iterator<Item = (&'static str, Self)> {
                    return self
                        .iter_known_flags()
                        .map(|flag| (flag.name(), flag.into_value()));
                }
            },
            quote! {
                #[inline(always)]
                #visibility fn iter_defined_names(
                ) -> impl ::core::iter::Iterator<Item = (&'static str, Self)> {
                    return #items.map(|flag| (flag.name(), flag.into_value()));
                }
            },
            quote! {
                #[inline(always)]
                #visibility fn iter_equal_names(
                    self,
                ) -> impl ::core::iter::Iterator<Item = &'static str> {
                    return #items
                        .filter(move |flag| flag.into_value() == self)
                        .map(|flag| flag.name());
                }
            },
        ]
        .into_iter()
        .map(Self::set_non_const)
        .collect();
    }

    /// `is_empty` … `contains_any`.
    fn queries(&self) -> Vec<FlagMethod> {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let empty = self.ops.is_zero(&quote! { self.bits() });
        let exactly_all = self
            .ops
            .eq(&quote! { self.bits() }, &quote! { Self::all().bits() });
        let both = self
            .ops
            .and(&quote! { self.bits() }, &quote! { that.bits() });
        let intersects = self.ops.nonzero(&both);
        let contains_all = self.ops.eq(&both, &quote! { that.bits() });
        return vec![
            Self::set(quote! {
                #[must_use]
                #[inline(always)]
                #visibility #konst fn is_empty(self) -> bool {
                    return #empty;
                }
            }),
            Self::set(quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn is_all(self) -> bool {
                    return self.contains_all(Self::all());
                }
            }),
            Self::set(quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn is_exactly_all_known_bits(self) -> bool {
                    return #exactly_all;
                }
            }),
            Self::set(quote! {
                #[must_use]
                #[inline(always)]
                #visibility #konst fn intersects(self, that: Self) -> bool {
                    return #intersects;
                }
            }),
            Self::set_non_const(quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility fn contains<T>(self, that: T) -> bool
                where
                    T: ::core::convert::Into<Self>,
                {
                    return self.contains_all(that.into());
                }
            }),
            Self::set(quote! {
                #[must_use]
                #[inline(always)]
                #visibility #konst fn contains_all(self, that: Self) -> bool {
                    return #contains_all;
                }
            }),
            Self::set(quote! {
                #[must_use]
                #[inline(always)]
                #visibility #konst fn contains_any(self, that: Self) -> bool {
                    return self.intersects(that);
                }
            }),
        ];
    }

    /// The set algebra: `truncated` … `clear`.
    fn algebra(&self) -> Vec<FlagMethod> {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let (this, that) = (quote! { self.bits() }, quote! { that.bits() });
        let inserted = self.ops.or(&this, &that);
        let removed = self.ops.and(&this, &self.ops.not(&that));
        let toggled = self.ops.xor(&this, &that);
        return [
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn truncated(self) -> Self {
                    return Self::from_bits_retain(self.known_bits());
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn truncate(&mut self) {
                    *self = self.truncated();
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn inserted(self, that: Self) -> Self {
                    return Self::from_bits_retain(#inserted);
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn insert(&mut self, that: Self) {
                    *self = self.inserted(that);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn removed(self, that: Self) -> Self {
                    return Self::from_bits_retain(#removed);
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn remove(&mut self, that: Self) {
                    *self = self.removed(that);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn toggled(self, that: Self) -> Self {
                    return Self::from_bits_retain(#toggled);
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn toggle(&mut self, that: Self) {
                    *self = self.toggled(that);
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn set(&mut self, that: Self, value: bool) {
                    if value {
                        self.insert(that);
                    }
                    else {
                        self.remove(that);
                    }
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn clear(&mut self) {
                    *self = Self::empty();
                }
            },
        ]
        .into_iter()
        .map(Self::set)
        .collect();
    }

    /// The set algebra, continued: `with` … `complement`.
    fn operations(&self) -> Vec<FlagMethod> {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let intersection = self
            .ops
            .and(&quote! { self.bits() }, &quote! { that.bits() });
        let complemented = self.ops.and(
            &self.ops.not(&quote! { self.bits() }),
            &quote! { Self::all().bits() },
        );
        return [
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn with(self, that: Self) -> Self {
                    return self.inserted(that);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn without(self, that: Self) -> Self {
                    return self.removed(that);
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn unset(&mut self, that: Self) {
                    self.remove(that);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn intersection(self, that: Self) -> Self {
                    return Self::from_bits_retain(#intersection);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn union(self, that: Self) -> Self {
                    return self.inserted(that);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn difference(self, that: Self) -> Self {
                    return self.removed(that);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn symmetric_difference(self, that: Self) -> Self {
                    return self.toggled(that);
                }
            },
            quote! {
                #[must_use]
                #[inline(always)]
                #track_caller
                #visibility #konst fn complemented(self) -> Self {
                    return Self::from_bits_retain(#complemented);
                }
            },
            quote! {
                #[inline(always)]
                #track_caller
                #visibility #konst fn complement(&mut self) {
                    *self = self.complemented();
                }
            },
        ]
        .into_iter()
        .map(Self::set)
        .collect();
    }
}

/// One instance of the flag enum's functions that build its value type:
/// the inline enum's, or the runtime `FlagEnum`'s defaults.
pub(crate) struct EnumSite {
    /// `pub` inline, nothing in a trait.
    pub(crate) visibility: Option<TokenStream>,
    pub(crate) konst: Option<TokenStream>,
    /// `#[track_caller]` on the functions, which build through
    /// `from_bits_retain`.
    pub(crate) track_caller: Option<TokenStream>,
    /// Whether each function carries its documentation (the runtime's).
    pub(crate) docs: bool,
    /// Where the value type's functions are: its name, or `<Self::Value as
    /// FlagSet>`.
    pub(crate) value: TokenStream,
    /// The value type: its name, or `Self::Value`.
    pub(crate) output: TokenStream,
    /// The bits' type: the repr, or `<Self::Value as Typekin>::Raw`.
    pub(crate) raw: TokenStream,
    /// `all()`'s statements: the variants' bits ORed, or `FlagSet::all()`.
    pub(crate) all: TokenStream,
    /// `all_unknown()`'s value.
    pub(crate) all_unknown: TokenStream,
}

impl EnumSite {
    /// One function of `signature`, documented by `doc` where the site
    /// documents.
    fn function(
        &self,
        doc: TokenStream,
        signature: TokenStream,
        body: TokenStream,
    ) -> TokenStream {
        let (visibility, konst, track_caller) =
            (&self.visibility, &self.konst, &self.track_caller);
        let doc = self.docs.then_some(doc);
        return quote! {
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
        return self.function(
            quote! {
                /// Every variant.
            },
            quote! { all() -> #output },
            self.all.clone(),
        );
    }

    /// `inserted`: both variants.
    pub(crate) fn inserted(&self) -> TokenStream {
        let output = &self.output;
        return self.function(
            quote! {
                /// Both variants.
            },
            quote! { inserted(self, that: Self) -> #output },
            quote! { return self.into_value().inserted(that.into_value()); },
        );
    }

    /// The value type's constructors, delegated: `from_bits_retain`,
    /// `empty`, the `all*` values, `from_bits`, and `from_bits_truncate`.
    pub(crate) fn delegates(&self) -> TokenStream {
        let (value, output, raw) = (&self.value, &self.output, &self.raw);
        let all_unknown = &self.all_unknown;
        return [
            self.function(
                quote! {
                    /// `Value::from_bits_retain`.
                },
                quote! { from_bits_retain(bits: #raw) -> #output },
                quote! { return #value::from_bits_retain(bits); },
            ),
            self.function(
                quote! {
                    /// `Value::empty`.
                },
                quote! { empty() -> #output },
                quote! { return #value::empty(); },
            ),
            self.function(
                quote! {
                    /// `Value::all`.
                },
                quote! { all_named() -> #output },
                quote! { return #value::all(); },
            ),
            self.function(
                quote! {
                    /// `Value::all`.
                },
                quote! { all_known() -> #output },
                quote! { return #value::all(); },
            ),
            self.function(
                quote! {
                    /// `Value::all_unknown`.
                },
                quote! { all_unknown() -> #output },
                quote! { return #all_unknown; },
            ),
            self.function(
                quote! {
                    /// `Value::from_bits`.
                },
                quote! {
                    from_bits(bits: #raw) -> ::core::option::Option<#output>
                },
                quote! { return #value::from_bits(bits); },
            ),
            self.function(
                quote! {
                    /// `Value::from_bits_truncate`.
                },
                quote! { from_bits_truncate(bits: #raw) -> #output },
                quote! { return #value::from_bits_truncate(bits); },
            ),
        ]
        .into_iter()
        .collect();
    }
}

/// The body of a `Display` for flag bits `bits`: the names of the set
/// flags of `flag` joined by ` | `, then the remaining bits in hexadecimal,
/// `hex(remaining)` (a `LowerHex` value of the unsigned bits).
pub(crate) fn format_body(
    flag: &TokenStream,
    bits: &TokenStream,
    ops: &BitOps,
    hex: impl Fn(&TokenStream) -> TokenStream,
) -> TokenStream {
    let (remaining, flag_bits) = (quote! { remaining }, quote! { bits });
    let named = ops.nonzero(&flag_bits);
    let held = ops.eq(&ops.and(&remaining, &flag_bits), &flag_bits);
    let clear = ops.and_assign(&remaining, &ops.not(&flag_bits));
    let left = ops.nonzero(&remaining);
    let hex = hex(&remaining);
    return quote! {
        let mut remaining = #bits;
        let mut first = true;
        let items = #flag::items();
        let mut index = 0;

        while index < items.len() {
            let flag = items[index];
            let bits = flag.raw();
            index += 1;

            if #named && #held {
                if !first {
                    formatter.write_str(" | ")?;
                }
                formatter.write_str(flag.name())?;
                first = false;
                #clear
            }
        }

        if #left {
            if !first {
                formatter.write_str(" | ")?;
            }
            return ::core::fmt::Write::write_fmt(
                formatter,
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
    /// The runtime's `Rejection` variant.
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
/// A name no flag has, before the name read (a format string).
pub(crate) const SERDE_UNKNOWN_NAME: &str = "unknown flag name: {}";
/// A raw value no flag has, before the value read (a format string).
pub(crate) const SERDE_UNDECLARED_RAW: &str =
    "raw value is not a declared flag: {}";
/// What a value's `Deserialize` expects.
pub(crate) const SERDE_FLAGS_EXPECTED: &str =
    "a string of flag names and hexadecimal bits separated by |";

/// How bitflag serde represents the enum and the value type:
/// `serde = auto | name | value`, the runtime's `FlagRepr`.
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
    /// The runtime's `FlagRepr` variant: the name, capitalized.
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
    let parsed_hex = hex(&quote! { hex }, &invalid_hex);
    let add = ops.or_assign(&quote! { bits }, &quote! { value });
    return quote! {
        let mut bits: #raw = #zero;

        if !source.is_empty() {
            for part in source.split('|') {
                let part = part.trim();
                if part.is_empty() {
                    return ::core::result::Result::Err(#empty);
                }

                let value = if let ::core::option::Option::Some(hex) =
                    part.strip_prefix("0x")
                {
                    if hex.is_empty() {
                        return ::core::result::Result::Err(#invalid_hex);
                    }
                    #parsed_hex
                }
                else {
                    match #flag::from_name(part) {
                        ::core::option::Option::Some(flag) => {
                            flag.raw()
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
/// (`IterFlags`), and its values (`IterValues`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IterKind {
    Items,
    Flags,
    Values,
}

/// `next` and `size_hint` of the iterator `kind` over the items of `flag`:
/// `value_bits` reads the bits of `self.value`, and `track_caller` marks
/// a `next` that builds values.
pub(crate) fn iter_fns(
    kind: IterKind,
    flag: &TokenStream,
    value_bits: &TokenStream,
    ops: &BitOps,
    track_caller: Option<&TokenStream>,
) -> TokenStream {
    let next = match kind {
        IterKind::Items => quote! {
            fn next(&mut self) -> ::core::option::Option<Self::Item> {
                let items = #flag::items();
                let max = items.len();

                while self.index < max {
                    let next = items[self.index];
                    self.index += 1;
                    return ::core::option::Option::Some(next);
                }

                return ::core::option::Option::None;
            }
        },
        IterKind::Flags => quote! {
            #track_caller
            fn next(&mut self) -> ::core::option::Option<Self::Item> {
                let items = #flag::items();
                let max = items.len();

                while self.index < max {
                    let next = items[self.index];
                    self.index += 1;
                    if self.value.contains_all(next.into_value()) {
                        self.value = self.value.without(next.into_value());
                        return ::core::option::Option::Some(next);
                    }
                }

                return ::core::option::Option::None;
            }
        },
        IterKind::Values => quote! {
            #track_caller
            fn next(&mut self) -> ::core::option::Option<Self::Item> {
                let items = #flag::items();
                let max = items.len();

                while self.index < max {
                    let next = items[self.index].into_value();
                    self.index += 1;
                    if self.value.contains_all(next) {
                        self.value = self.value.without(next);
                        return ::core::option::Option::Some(next);
                    }
                }

                if !self.value.is_empty() {
                    let it = self.value;
                    self.value = Self::Item::empty();
                    return ::core::option::Option::Some(it);
                }

                return ::core::option::Option::None;
            }
        },
    };
    let count = ops.count_ones(value_bits);
    let size_hint = match kind {
        IterKind::Items => quote! {
            #[inline(always)]
            fn size_hint(
                &self,
            ) -> (usize, ::core::option::Option<usize>) {
                let max = #flag::items().len();

                return (max, ::core::option::Option::Some(max));
            }
        },
        IterKind::Flags => quote! {
            #[inline]
            fn size_hint(
                &self,
            ) -> (usize, ::core::option::Option<usize>) {
                let bound = #count as usize;
                return (bound, ::core::option::Option::Some(bound));
            }
        },
        IterKind::Values => quote! {
            #[inline]
            fn size_hint(
                &self,
            ) -> (usize, ::core::option::Option<usize>) {
                let bound = (#count + 1) as usize;
                return (bound, ::core::option::Option::Some(bound));
            }
        },
    };
    return quote! {
        #next

        #size_hint
    };
}
