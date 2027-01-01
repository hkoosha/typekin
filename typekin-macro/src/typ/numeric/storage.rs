//! How a type stores its value, and which storage it gets.
//!
//! A `Percent` with `domain = ..=100` never holds 101 to 255. If the compiler
//! knows that, it can use one of those values for `None`, and `Option<Percent>`
//! stays 1 byte. So typekin doesn't always store the plain primitive (`Base`).
//!
//! Every read and write of the value goes through `StoragePlan`. Labels such as
//! U2 name the permitted kinds of `unsafe` (ADR 0011).

use proc_macro2::{
    Ident,
    Literal,
    Span,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use testable::testable;

use crate::domain::int::ResolvedDomain;
use crate::machinery::facet::base::Facet;
use crate::machinery::flags::Flag as _;
use crate::machinery::lib::{
    Failure,
    NIGHTLY,
    Named as _,
    UNSAFE_POLICY,
    UnsafePolicy,
    derive_attr,
    panic_with,
    unsafe_block,
};
use crate::machinery::names::Names;
use crate::machinery::runner::MkErr;
use crate::machinery::values::{
    Int,
    N,
    Num,
    Width,
    by_width,
};
use crate::typ::numeric::cfg::{
    Cfg,
    Kind,
    Storage,
};
use crate::typ::numeric::flags::{
    NumericFlag,
    NumericName,
};
use crate::typ::numeric::target::NumericTarget;

/// The most values that enum storage can have (ADR 0012).
const ENUM_STORAGE_MAX: u128 = 256;

/// How many values there are from `lo` to `hi`. `None` if the number doesn't
/// fit a `u128`.
fn hull_values((lo, hi): (Int, Int)) -> Option<u128> {
    let span = match (lo, hi) {
        (Int::NonNegative(lo), Int::NonNegative(hi)) => hi.checked_sub(lo),
        (Int::Negative(lo), Int::NonNegative(hi)) => lo.checked_add(hi),
        (Int::Negative(lo), Int::Negative(hi)) => lo.checked_sub(hi),
        (Int::NonNegative(_), Int::Negative(_)) => None,
    };
    return span?.checked_add(1);
}

/// How niche storage turns a value that is not in the domain into 0, at one
/// pointer width. It looks for such a value in this order:
///
/// 1. the largest value of an unsigned type;
/// 2. the smallest value of a signed type, then -1;
/// 3. the value right after the domain, or right before it;
/// 4. the value closest to 0 in a gap inside the domain.
///
/// `Err` says what the domain is missing.
fn niche_code(
    domain: &ResolvedDomain,
    subject: N,
    width: Width,
) -> Result<Niche, String> {
    let (min, max) = subject.bounds_for_pointer_width(width);
    let excluded = |it: &Int| !domain.contains(*it, width);
    let minus_one = Int::Negative(1);
    if !subject.is_signed() && excluded(&max) {
        return Ok(Niche::Not);
    }
    if subject.is_signed() && excluded(&min) {
        return Ok(Niche::Flip);
    }
    if subject.is_signed() && excluded(&minus_one) {
        return Ok(Niche::Not);
    }
    let form = domain.values(width).map_err(|_| {
        return "an excluded `MAX`, `MIN` or `-1`, or a domain typekin can \
            list at every pointer width"
            .to_string();
    })?;
    let (lo, hi) = form.hull().unzip();
    if let Some(past) = hi.filter(|it| *it < max).and_then(Int::successor) {
        return Ok(Niche::Shift(past));
    }
    if let Some(below) = lo.filter(|it| min < *it).and_then(Int::predecessor) {
        return Ok(Niche::Shift(below));
    }
    // The numbers next to a piece, or one step away from it, are the ones that
    // can be missing.
    let modulus = Int::NonNegative(form.modulus);
    let hole = form
        .pieces
        .iter()
        .flat_map(|it| {
            return [
                it.lo.predecessor(),
                it.hi.successor(),
                it.lo.checked_sub(modulus),
                it.hi.checked_add(modulus),
            ];
        })
        .flatten()
        .filter(|it| min <= *it && *it <= max && excluded(it))
        .min_by_key(|it| (it.magnitude(), it.is_negative()));
    return hole.map(Niche::Shift).ok_or_else(|| {
        return "a domain that excludes a value at every pointer width"
            .to_string();
    });
}

/// Chooses the storage: first what an overlay asks for, then an enum if the
/// domain is small enough, then `NonZero`, and otherwise the primitive.
///
/// With `unsafe`, writes skip the second check, and reads tell the compiler the
/// range of the domain where the storage doesn't already show it.
pub(crate) fn storage_plan(
    cfg: &mut Cfg,
    target: &NumericTarget,
    raw: Num,
) -> syn::Result<StoragePlan> {
    let narrow = cfg.settle_narrow_storage(raw)?;
    let pattern = cfg.settle_pattern_storage(raw)?;
    let niche = cfg.settle_niche_storage(raw)?;
    let hull = cfg.settle_enum_storage(raw)?;
    let plan = match (narrow, pattern, niche, hull) {
        (Some(narrow), ..) => {
            let enumerated = cfg.narrow_enum_hull(raw).map(|(lo, hi)| {
                return (lo, hi, storage_enum_name(target));
            });
            StoragePlan::of(
                raw,
                Base::Narrow {
                    ty: narrow,
                    enumerated,
                },
            )
        }
        (_, Some((lo, hi)), ..) => {
            StoragePlan::of(raw, Base::Pattern { lo, hi })
        }
        (_, _, Some(codes), _) => StoragePlan::niche(raw, codes),
        (_, _, _, Some(hull)) => {
            StoragePlan::enumerated(raw, hull, storage_enum_name(target))
        }
        (None, None, None, None) => {
            let plan = StoragePlan::new(raw, cfg.requires_non_zero_storage());
            match cfg.kind {
                Kind::NormalizedFloat => plan.positive_zero(),
                _ => plan,
            }
        }
    };
    if !cfg.generates_unsafe(raw) {
        return Ok(plan);
    }
    let assumed = match plan.base {
        Base::Enum { .. }
        | Base::Pattern { .. }
        | Base::Narrow {
            enumerated: Some(_),
            ..
        } => None,
        Base::Plain | Base::NonZero | Base::Narrow { .. } | Base::Niche(_) => {
            cfg.assumed_hull(raw)
        }
    };
    return Ok(plan.unchecked(assumed, target.ident.span()));
}

/// The name of the generated enum.
fn storage_enum_name(target: &NumericTarget) -> Ident {
    let names = Names::<NumericName>::default().resolve(target.ident.clone());
    return names.get(NumericName::StorageEnum);
}

/// `value` as it is written in code, such as `-5`.
pub(crate) fn int_literal(value: Int) -> TokenStream {
    let magnitude = Literal::u128_unsuffixed(value.magnitude());
    return match value.is_negative() {
        true => quote! { -#magnitude },
        false => quote! { #magnitude },
    };
}

/// Whether `value` is from `lo` to `hi`. This uses `&` instead of `&&`, because
/// LLVM then turns both comparisons into one.
fn hull_test(
    lo: Int,
    hi: Int,
    value: &TokenStream,
) -> TokenStream {
    let lo = int_literal(lo);
    let hi = int_literal(hi);
    return quote! { (#lo <= #value) & (#value <= #hi) };
}

/// Every number from `lo` to `hi`, in order.
fn hull_members(
    lo: Int,
    hi: Int,
) -> Vec<Int> {
    return match (lo, hi) {
        (Int::NonNegative(lo), Int::NonNegative(hi)) => {
            (lo..=hi).map(Int::NonNegative).collect()
        }
        (Int::Negative(lo), Int::NonNegative(hi)) => (1..=lo)
            .rev()
            .map(Int::Negative)
            .chain((0..=hi).map(Int::NonNegative))
            .collect(),
        (Int::Negative(lo), Int::Negative(hi)) => {
            (hi..=lo).rev().map(Int::Negative).collect()
        }
        (Int::NonNegative(_), Int::Negative(_)) => Vec::new(),
    };
}

/// What the field really holds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Base {
    /// The primitive itself.
    Plain,
    /// A `NonZero`, for a domain without 0.
    NonZero,
    /// An enum with one variant for each value from `lo` to `hi`. Nothing else
    /// can be stored, and the compiler knows that (ADR 0012).
    Enum { lo: Int, hi: Int, name: Ident },
    /// A smaller primitive, `ty`, so the type itself gets smaller (the overlay
    /// `narrow_storage`). `enumerated` is an enum of that size, used if there
    /// are few enough values and `unsafe` is allowed. It keeps `Option` small.
    Narrow {
        ty: N,
        enumerated: Option<(Int, Int, Ident)>,
    },
    /// A `NonZero` that holds the value in a changed form, so that a value
    /// outside the domain becomes 0 (the overlay `niche_storage`, ADR 0012).
    Niche([Niche; Width::COUNT]),
    /// A `pattern_type!` from `lo` to `hi`, of any size (the overlay
    /// `pattern_storage`, nightly only).
    Pattern { lo: Int, hi: Int },
}

/// How niche storage changes a value. In each case, a value outside the domain
/// becomes 0.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Niche {
    /// `!raw`: turns the largest value of an unsigned type, or -1, into 0.
    Not,
    /// `raw ^ MIN`: turns the smallest value of a signed type into 0.
    Flip,
    /// `raw.wrapping_sub(e)`: turns `e` into 0.
    Shift(Int),
}

impl Niche {
    /// The expression that changes `raw` for storing, or changes it back
    /// (`decode`).
    fn code(
        self,
        ty: &Num,
        decode: bool,
    ) -> TokenStream {
        return match (self, decode) {
            (Self::Not, _) => quote! { !raw },
            (Self::Flip, _) => quote! { raw ^ #ty::MIN },
            (Self::Shift(excluded), false) => {
                let excluded = int_literal(excluded);
                quote! { raw.wrapping_sub(#excluded) }
            }
            (Self::Shift(excluded), true) => {
                let excluded = int_literal(excluded);
                quote! { raw.wrapping_add(#excluded) }
            }
        };
    }
}

/// How a type stores its value. Every read goes through `extract`, and every
/// write through `storage_expression`.
#[derive(Clone, Debug)]
pub(crate) struct StoragePlan {
    pub(crate) raw: Num,
    pub(crate) base: Base,
    /// `unsafe` is allowed: a value that was already checked or proven is
    /// written without checking it again.
    unchecked: bool,
    /// The range that every stored value is in. Reads tell it to the compiler
    /// (U1).
    assumed: Option<(Int, Int)>,
    /// Where rustc reports the generated `unsafe`: at the name of the type, so
    /// that the `unsafe_code` lint works.
    unsafe_span: Span,
    /// `normalized_float`: every write turns `-0.0` into `+0.0`.
    positive_zero: bool,
}

impl StoragePlan {
    /// Stores the primitive itself.
    pub(crate) fn primitive(raw: impl Into<Num>) -> Self {
        return Self::new(raw, false);
    }

    /// Stores the primitive itself, or a `NonZero`.
    pub(crate) fn new(
        raw: impl Into<Num>,
        non_zero: bool,
    ) -> Self {
        let base = match non_zero {
            true => Base::NonZero,
            false => Base::Plain,
        };
        return Self::of(raw, base);
    }

    /// Enum storage from `lo` to `hi`. `name` is the enum.
    pub(crate) fn enumerated(
        raw: impl Into<Num>,
        (lo, hi): (Int, Int),
        name: Ident,
    ) -> Self {
        return Self::of(raw, Base::Enum { lo, hi, name });
    }

    /// Niche storage, with one way to change the value per pointer width.
    pub(crate) fn niche(
        raw: impl Into<Num>,
        codes: [Niche; Width::COUNT],
    ) -> Self {
        return Self::of(raw, Base::Niche(codes));
    }

    /// Any storage. Writes are checked, and reads assume nothing.
    fn of(
        raw: impl Into<Num>,
        base: Base,
    ) -> Self {
        return Self {
            raw: raw.into(),
            base,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
            positive_zero: false,
        };
    }

    /// The same storage, but every write adds `0.0`. That turns `-0.0` into
    /// `+0.0` and changes no other value.
    fn positive_zero(self) -> Self {
        return Self {
            positive_zero: true,
            ..self
        };
    }

    /// The same storage with `unsafe`: writes are checked only in debug builds,
    /// and reads may assume that the value is in `assumed`. `span` is the name
    /// of the type.
    pub(crate) fn unchecked(
        self,
        assumed: Option<(Int, Int)>,
        span: Span,
    ) -> Self {
        return Self {
            unchecked: true,
            assumed,
            unsafe_span: span,
            ..self
        };
    }

    /// `unsafe { body }`, reported at the name of the type.
    fn unsafe_block(
        &self,
        body: TokenStream,
    ) -> TokenStream {
        return unsafe_block(self.unsafe_span, body);
    }

    /// Whether the field holds something else than the primitive.
    pub(crate) fn rewrites_field(&self) -> bool {
        return self.base != Base::Plain;
    }

    /// Whether a write can panic. Only the primitive takes every value. With
    /// `unsafe`, most storage checks only in debug builds.
    pub(crate) fn write_panics(&self) -> bool {
        return self.rewrites_field();
    }

    /// Which error a write panics with if the value can't be stored.
    pub(crate) fn unstorable(&self) -> Failure {
        return match self.base {
            Base::Enum { .. }
            | Base::Narrow { .. }
            | Base::Niche(_)
            | Base::Pattern { .. } => Failure::Unstorable,
            Base::Plain | Base::NonZero => Failure::Zero,
        };
    }

    /// The primitive that gives the field its size.
    fn held(&self) -> Num {
        return match self.base {
            Base::Narrow { ty, .. } => Num::Int(ty),
            _ => self.raw,
        };
    }

    /// The range, the name and the `repr` of the generated enum, if there is
    /// one.
    fn enum_parts(&self) -> Option<(Int, Int, &Ident, Num)> {
        return match &self.base {
            Base::Enum { lo, hi, name } => Some((*lo, *hi, name, self.raw)),
            Base::Narrow {
                ty,
                enumerated: Some((lo, hi, name)),
            } => Some((*lo, *hi, name, Num::Int(*ty))),
            _ => None,
        };
    }

    /// The name of the matching `NonZero`, such as `NonZeroU8`.
    fn non_zero_name(&self) -> &'static str {
        return self
            .raw
            .int()
            .expect("NonZero storage is integer-only")
            .non_zero_rust_name();
    }

    /// The type of the field.
    pub(crate) fn field_type(&self) -> TokenStream {
        let raw = self.raw;
        return match &self.base {
            Base::NonZero | Base::Niche(_) => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                quote! { ::core::num::#non_zero }
            }
            Base::Enum { name, .. }
            | Base::Narrow {
                enumerated: Some((_, _, name)),
                ..
            } => quote! { #name },
            Base::Narrow { ty, .. } => quote! { #ty },
            Base::Pattern { .. } => self.pattern_type(),
            Base::Plain => quote! { #raw },
        };
    }

    /// The type that pattern storage uses.
    fn pattern_type(&self) -> TokenStream {
        let Base::Pattern { lo, hi } = self.base
        else {
            unreachable!("only pattern storage has a pattern type");
        };
        let raw = self.raw;
        let lo = int_literal(lo);
        let hi = int_literal(hi);
        return quote! { ::core::pat::pattern_type!(#raw is #lo..=#hi) };
    }

    /// Changes `raw` the way niche storage needs it, or changes it back
    /// (`decode`). If the pointer widths differ, each gets its own code.
    fn niche_coded(
        &self,
        raw: TokenStream,
        decode: bool,
    ) -> TokenStream {
        let Base::Niche(codes) = self.base
        else {
            return raw;
        };
        let ty = self.raw;
        let coded = by_width(codes.map(|it| it.code(&ty, decode)));
        let coded = match coded.as_slice() {
            [(_, single)] => single.clone(),
            _ => {
                let lets = coded.iter().map(|(cfg, it)| {
                    return quote! { #cfg let coded = #it; };
                });
                quote! {{ #(#lets)* coded }}
            }
        };
        return quote! {{
            let raw: #ty = #raw;
            #coded
        }};
    }

    /// Whether a write checks the range in release builds too.
    pub(crate) fn tests_hull_on_write(&self) -> bool {
        return match &self.base {
            Base::Enum { .. } => true,
            Base::Narrow {
                enumerated: None, ..
            } => !self.unchecked,
            Base::Plain
            | Base::NonZero
            | Base::Niche(_)
            | Base::Narrow { .. }
            | Base::Pattern { .. } => false,
        };
    }

    /// Turns `raw` into what the field holds. The value was already checked or
    /// proven, so this fails only if that was wrong. It then panics with
    /// `unstorable`.
    ///
    /// With `unsafe`, only debug builds check this again (U2, U5, U6). Enum
    /// storage always does.
    pub(crate) fn storage_expression(
        &self,
        raw: TokenStream,
        unstorable: &str,
    ) -> TokenStream {
        let panic = panic_with(unstorable);
        let checked = |stored: TokenStream| {
            return quote! {
                match #stored {
                    ::core::option::Option::Some(value) => value,
                    ::core::option::Option::None => {
                        #panic
                    }
                }
            };
        };
        return match &self.base {
            Base::NonZero | Base::Niche(_) if self.unchecked => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                let coded = self.niche_coded(raw, false);
                let build = self.unsafe_block(quote! {
                    ::core::num::#non_zero::new_unchecked(value)
                });
                quote! {
                    {
                        let value = #coded;
                        if ::core::cfg!(debug_assertions) && value == 0 {
                            #panic
                        }
                        // SAFETY: validation or a proof (ADR 0005) ruled
                        // zero out, or the value niche storage moves onto
                        // zero; debug builds test it above.
                        #build
                    }
                }
            }
            Base::NonZero | Base::Niche(_) | Base::Enum { .. } => {
                checked(self.refusable(&raw).expect(
                    "safe NonZero, niche and enum storage refuse values",
                ))
            }
            Base::Pattern { lo, hi } => {
                let pattern = self.pattern_type();
                let raw_ty = self.raw;
                let held = hull_test(*lo, *hi, &quote! { value });
                let build = self.unsafe_block(quote! {
                    ::core::mem::transmute::<#raw_ty, #pattern>(value)
                });
                quote! {
                    {
                        let value: #raw_ty = #raw;
                        #[allow(unused_comparisons)]
                        let held = #held;
                        if ::core::cfg!(debug_assertions) && !held {
                            #panic
                        }
                        // SAFETY: validation or a proof (ADR 0005) ruled out
                        // every value outside the hull, which the pattern
                        // type holds (U6); debug builds test it above.
                        #build
                    }
                }
            }
            Base::Narrow {
                ty: narrow,
                enumerated: Some((lo, hi, name)),
            } => {
                let raw_ty = self.raw;
                let held = hull_test(*lo, *hi, &quote! { value });
                let build = self.unsafe_block(quote! {
                    ::core::mem::transmute::<#narrow, #name>(value as #narrow)
                });
                quote! {
                    {
                        let value: #raw_ty = #raw;
                        #[allow(unused_comparisons)]
                        let held = #held;
                        if ::core::cfg!(debug_assertions) && !held {
                            #panic
                        }
                        // SAFETY: validation or a proof (ADR 0005) ruled out
                        // every value outside the hull, each of which is the
                        // discriminant of a variant (U5); debug builds test
                        // it above.
                        #build
                    }
                }
            }
            Base::Narrow { ty: narrow, .. } => {
                let raw_ty = self.raw;
                let guard = match self.unchecked {
                    true => quote! { ::core::cfg!(debug_assertions) && },
                    false => TokenStream::new(),
                };
                quote! {
                    {
                        let value = #raw;
                        if #guard (value as #narrow) as #raw_ty != value {
                            #panic
                        }
                        value as #narrow
                    }
                }
            }
            Base::Plain if self.positive_zero => quote! { (#raw + 0.0) },
            Base::Plain => raw,
        };
    }

    /// Turns `raw` into an `Option` of what the field holds, for storage that
    /// has a safe way to do that. `None` means that the value can't be stored.
    ///
    /// Constructors that check anyway use this. A value the storage refuses is
    /// then reported like any other invalid value, and LLVM merges the two
    /// checks.
    pub(crate) fn refusable(
        &self,
        raw: &TokenStream,
    ) -> Option<TokenStream> {
        return match &self.base {
            Base::NonZero | Base::Niche(_) if !self.unchecked => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                let coded = self.niche_coded(raw.clone(), false);
                Some(quote! { ::core::num::#non_zero::new(#coded) })
            }
            Base::Enum { name, .. } => Some(quote! { #name::store(#raw) }),
            _ => None,
        };
    }

    /// Whether [`refusable`](Self::refusable) gives something.
    pub(crate) fn refuses(&self) -> bool {
        return self.refusable(&TokenStream::new()).is_some();
    }

    /// Whether a function that returns an error can still panic when it stores
    /// the value. Not if a value that can't be stored is never valid anyway.
    pub(crate) fn rejecting_write_panics(
        &self,
        validated: bool,
    ) -> bool {
        return self.write_panics() && !(self.refuses() && validated);
    }

    /// Reads the raw value from the field. If the range is known (`assumed`),
    /// the compiler is told about it, and debug builds check it.
    pub(crate) fn extract(
        &self,
        storage: TokenStream,
    ) -> TokenStream {
        let raw = self.extract_plain(storage);
        let Some((lo, hi)) = self.assumed.filter(|_| self.unchecked)
        else {
            return raw;
        };
        let held = hull_test(lo, hi, &quote! { raw });
        let assume = self.unsafe_block(quote! {
            ::core::hint::assert_unchecked(held)
        });
        return quote! {
            {
                let raw = #raw;
                #[allow(unused_comparisons)]
                let held = #held;
                ::core::debug_assert!(held, "typekin storage invariant violated");
                // SAFETY: every write held a valid value, which lies in the
                // hull (U1); debug builds test it above.
                #assume;
                raw
            }
        };
    }

    /// Reads the raw value without assuming anything.
    fn extract_plain(
        &self,
        storage: TokenStream,
    ) -> TokenStream {
        let raw = self.raw;
        return match self.base {
            Base::NonZero => quote! { (#storage).get() },
            Base::Niche(_) => {
                self.niche_coded(quote! { (#storage).get() }, true)
            }
            Base::Enum { .. } | Base::Narrow { .. } => {
                quote! { ((#storage) as #raw) }
            }
            Base::Pattern { .. } => {
                let pattern = self.pattern_type();
                let read = self.unsafe_block(quote! {
                    ::core::mem::transmute::<#pattern, #raw>(#storage)
                });
                quote! {
                    // SAFETY: every value of the pattern type is a value of
                    // its raw type.
                    #read
                }
            }
            Base::Plain => storage,
        };
    }

    /// A reference to the raw value. `None` if the field doesn't hold the raw
    /// value as it is.
    pub(crate) fn extract_ref(
        &self,
        storage: TokenStream,
    ) -> Option<TokenStream> {
        let raw = self.raw;
        return match self.base {
            Base::Plain => Some(quote! { &#storage }),
            Base::NonZero => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                Some(quote! {
                    <&#raw as ::core::convert::From<&::core::num::#non_zero>>::from(
                        &#storage,
                    )
                })
            }
            Base::Enum { .. }
            | Base::Narrow { .. }
            | Base::Niche(_)
            | Base::Pattern { .. } => None,
        };
    }

    /// The storage as the docs of the type show it, such as `NonZeroU32`.
    pub(crate) fn layout_doc(&self) -> String {
        let raw = self.held().name();
        return match &self.base {
            Base::Plain
            | Base::Narrow {
                enumerated: None, ..
            } => {
                format!("`{raw}`")
            }
            Base::NonZero => format!("`{}`", self.non_zero_name()),
            Base::Enum { .. }
            | Base::Narrow {
                enumerated: Some(_),
                ..
            } => {
                format!("`#[repr({raw})]` enum")
            }
            Base::Niche(codes) => {
                format!(
                    "`{}` ({})",
                    self.non_zero_name(),
                    self.niche_doc(codes)
                )
            }
            Base::Pattern { lo, hi } => {
                format!("`pattern_type!({raw} is {lo}..={hi})`")
            }
        };
    }

    /// How niche storage changes the value, for the docs of the type. Lists
    /// each pointer width if they differ.
    fn niche_doc(
        &self,
        codes: &[Niche; Width::COUNT],
    ) -> String {
        let raw = self.raw.name();
        let code = |niche: &Niche| {
            return match niche {
                Niche::Not => "`!raw`".to_string(),
                Niche::Flip => format!("`raw ^ {raw}::MIN`"),
                Niche::Shift(excluded) => {
                    format!("`raw.wrapping_sub({excluded})`")
                }
            };
        };
        if codes.iter().all(|it| *it == codes[0]) {
            return code(&codes[0]);
        }
        let per_width = Width::ALL
            .iter()
            .zip(codes)
            .map(|(width, niche)| {
                let bits = width.bits();
                return format!("{} on {bits}-bit targets", code(niche));
            })
            .collect::<Vec<_>>();
        return per_width.join(", ");
    }

    /// The generated enum, if the storage has one. It has one variant per
    /// value, in ascending order, so its derived comparisons compare the
    /// values.
    ///
    /// `clone` and `comparisons` are what the type itself derives.
    pub(crate) fn declaration(
        &self,
        clone: &TokenStream,
        comparisons: &TokenStream,
    ) -> TokenStream {
        let Some((lo, hi, name, repr)) = self.enum_parts()
        else {
            return TokenStream::new();
        };
        let members = hull_members(lo, hi);
        let variants = members
            .iter()
            .map(|it| match it {
                Int::NonNegative(magnitude) => format_ident!("V{magnitude}"),
                Int::Negative(magnitude) => format_ident!("M{magnitude}"),
            })
            .collect::<Vec<_>>();
        let values = members.iter().map(|it| int_literal(*it));
        let values = values.collect::<Vec<_>>();
        let store = matches!(self.base, Base::Enum { .. }).then(|| {
            return self.store(lo, hi, name, &variants, &values);
        });
        // `transmute` builds the variants, so nothing names them.
        let dead_code = self.unchecked.then(|| quote! { #[allow(dead_code)] });
        let copy = derive_attr(quote! { ::core::marker::Copy });
        // `repr` needs the plain name, not a path.
        let repr = format_ident!("{}", repr.name());
        return quote! {
            #[doc(hidden)]
            #dead_code
            #copy
            #clone
            #comparisons
            #[repr(#repr)]
            enum #name {
                #(#variants = #values,)*
            }

            #store
        };
    }

    /// The function that turns a raw value into a variant, or returns `None`.
    /// With `unsafe` it checks the range and uses `transmute` (U5). Otherwise it
    /// uses a `match`.
    fn store(
        &self,
        lo: Int,
        hi: Int,
        name: &Ident,
        variants: &[Ident],
        values: &[TokenStream],
    ) -> TokenStream {
        let raw = self.raw;
        let held = hull_test(lo, hi, &quote! { raw });
        let transmute = self.unsafe_block(quote! {
            ::core::mem::transmute::<#raw, Self>(raw)
        });
        let store = match self.unchecked {
            true => quote! {
                if #held {
                    // SAFETY: every value of the hull is the discriminant
                    // of a variant.
                    return ::core::option::Option::Some(#transmute);
                }
                return ::core::option::Option::None;
            },
            false => quote! {
                return match raw {
                    #(#values => ::core::option::Option::Some(Self::#variants),)*
                    _ => ::core::option::Option::None,
                };
            },
        };
        return quote! {
            impl #name {
                #[inline(always)]
                #[allow(unused_comparisons)]
                const fn store(
                    raw: #raw,
                ) -> ::core::option::Option<Self> {
                    #store
                }
            }
        };
    }

    /// The code that stops the build if the type doesn't have the size and
    /// alignment that it should have.
    pub(crate) fn layout_assertions(
        &self,
        target: &TokenStream,
        facet: Option<Facet>,
    ) -> TokenStream {
        let held = self.held();
        if let Some(facet) = facet {
            let assert_layout = facet.item("assert_layout");
            return quote! { #assert_layout::<#target, #held>(); };
        }
        return layout_checks(target, &held);
    }
}

/// Stops the build unless `target` has the size and alignment of `held`. The
/// facet crate's `assert_layout` uses this too.
#[testable]
fn layout_checks(
    target: &TokenStream,
    held: &impl quote::ToTokens,
) -> TokenStream {
    return quote! {
        if !(::core::mem::size_of::<#target>()
            == ::core::mem::size_of::<#held>())
        {
            ::core::panic!(
                "invalid integral storage size"
            );
        };
        if !(::core::mem::align_of::<#target>()
            == ::core::mem::align_of::<#held>())
        {
            ::core::panic!(
                "invalid integral storage alignment"
            );
        };
    };
}

impl Cfg {
    /// Whether reads, writes and arithmetic may use `unsafe`. Only integers do.
    pub(crate) fn generates_unsafe(
        &self,
        raw: Num,
    ) -> bool {
        return self.wide.generates_unsafe() && matches!(raw, Num::Int(_));
    }

    /// Where the overlay for this storage was written, if it was.
    pub(crate) fn storage_span(
        &self,
        kind: Storage,
    ) -> Option<Span> {
        return match self.wide.storage {
            Some((it, span)) if it == kind => Some(span),
            _ => None,
        };
    }

    /// Turns `AsRef<raw>` off, because `storage` doesn't hold the raw value as
    /// it is. Asking for it is an error.
    fn deny_storage_as_ref(
        &mut self,
        storage: Storage,
    ) {
        self.deny_flags(&[NumericFlag::AsRef], |flag| {
            let name = flag.name();
            let storage = storage.name();
            return format!(
                "{name} cannot borrow the raw value of {storage} storage; use \
                the `plain_storage` overlay to keep the primitive"
            );
        });
    }

    /// The range for enum storage, or `None` if the type gets another storage.
    ///
    /// The overlay `enum_storage` asks for it. Without a storage overlay, it is
    /// used if the domain allows it and `unsafe` does too. Otherwise it would
    /// need a `match`, which can become slower than the primitive.
    ///
    /// `TYPEKIN_UNSAFE=always_required` also allows `unsafe` for a type that
    /// didn't ask for it. If that type wants `AsRef`, it keeps its primitive,
    /// so that the variable doesn't break its build.
    pub(crate) fn settle_enum_storage(
        &mut self,
        raw: Num,
    ) -> syn::Result<Option<(Int, Int)>> {
        let explicit = match self.wide.storage {
            Some((Storage::Enum, span)) => Some(span),
            Some(_) => return Ok(None),
            None => None,
        };
        let borrows =
            matches!(self.explicit_flag(NumericFlag::AsRef), Some((true, _)));
        if explicit.is_none()
            && (!self.wide.generates_unsafe()
                || borrows && !self.wide.unsafe_requested)
        {
            return Ok(None);
        }
        let hull = match self.enum_hull(raw, ENUM_STORAGE_MAX) {
            Ok(hull) => hull,
            Err(reason) => {
                return match explicit {
                    Some(span) => {
                        span.fail(format!("enum storage needs {reason}"))
                    }
                    None => Ok(None),
                };
            }
        };
        self.deny_storage_as_ref(Storage::Enum);
        return Ok(Some(hull));
    }

    /// The range that reads may assume (U1). `None` if it is not known or
    /// covers the whole primitive.
    fn assumed_hull(
        &self,
        raw: Num,
    ) -> Option<(Int, Int)> {
        return self.enum_hull(raw, u128::MAX).ok();
    }

    /// The primitive for `narrow_storage`: the smallest one with the same sign
    /// that holds the domain at every pointer width.
    fn settle_narrow_storage(
        &mut self,
        raw: Num,
    ) -> syn::Result<Option<N>> {
        let Some(span) = self.storage_span(Storage::Narrow)
        else {
            return Ok(None);
        };
        let hull = self.enum_hull(raw, u128::MAX).or_else(|reason| {
            span.fail(format!("narrow storage needs {reason}"))
        })?;
        let Num::Int(int) = raw
        else {
            unreachable!("a hull is an integer's");
        };
        // Not `usize` or `isize`: their size depends on the target.
        let narrow = N::items()
            .filter(|it| !matches!(it, N::USIZ | N::ISIZ))
            .filter(|it| {
                return it.is_signed() == int.is_signed()
                    && Width::ALL.into_iter().all(|width| {
                        let (lo, hi) = it.bounds_for_pointer_width(width);
                        return it.bits_for_pointer_width(width)
                            < int.bits_for_pointer_width(width)
                            && lo <= hull.0
                            && hull.1 <= hi;
                    });
            })
            .min_by_key(|it| it.bits_for_pointer_width(Width::W64));
        let Some(narrow) = narrow
        else {
            return span.fail(
                "narrow storage needs a hull that fits a narrower primitive",
            );
        };
        self.deny_storage_as_ref(Storage::Narrow);
        return Ok(Some(narrow));
    }

    /// The range for the enum of narrow storage. `None` if there are too many
    /// values or `unsafe` is not allowed. The smaller primitive is then used as
    /// it is.
    fn narrow_enum_hull(
        &self,
        raw: Num,
    ) -> Option<(Int, Int)> {
        if !self.generates_unsafe(raw) {
            return None;
        }
        return self.enum_hull(raw, ENUM_STORAGE_MAX).ok();
    }

    /// The range for `pattern_storage`. It needs nightly and `unsafe`.
    fn settle_pattern_storage(
        &mut self,
        raw: Num,
    ) -> syn::Result<Option<(Int, Int)>> {
        let Some(span) = self.storage_span(Storage::Pattern)
        else {
            return Ok(None);
        };
        if UNSAFE_POLICY == UnsafePolicy::AlwaysForbidden {
            return span.fail(
                "pattern storage needs `unsafe`, which \
                TYPEKIN_UNSAFE=always_forbidden rules out for this build",
            );
        }
        if !NIGHTLY {
            return span
                .fail("pattern storage needs typekin's `nightly` feature");
        }
        if !self.generates_unsafe(raw) {
            return span.fail(
                "pattern storage needs the `unsafe` overlay: `overlay = \
                [pattern_storage, unsafe]`",
            );
        }
        let hull = self.enum_hull(raw, u128::MAX).or_else(|reason| {
            span.fail(format!("pattern storage needs {reason}"))
        })?;
        self.deny_storage_as_ref(Storage::Pattern);
        return Ok(Some(hull));
    }

    /// How `niche_storage` changes the value, per pointer width. The domain
    /// must include 0, since `NonZero` is enough otherwise, and leave out at
    /// least one other value.
    pub(crate) fn settle_niche_storage(
        &mut self,
        raw: Num,
    ) -> syn::Result<Option<[Niche; Width::COUNT]>> {
        let Some(span) = self.storage_span(Storage::Niche)
        else {
            return Ok(None);
        };
        if self.requires_non_zero_storage() {
            return span.fail(
                "niche storage needs a domain that admits 0; this one \
                excludes 0, so `NonZero` storage already gives `Option` its \
                niche; remove `niche_storage`",
            );
        }
        let codes = self.niche_codes(raw).or_else(|reason| {
            span.fail(format!("niche storage needs {reason}"))
        })?;
        self.deny_storage_as_ref(Storage::Niche);
        return Ok(Some(codes));
    }

    /// How niche storage changes the value, or what the domain is missing.
    fn niche_codes(
        &self,
        raw: Num,
    ) -> Result<[Niche; Width::COUNT], String> {
        let int = self.owns_field(raw)?;
        let excluding = "a domain that excludes a value at every pointer width";
        let domain = self.validation.resolved().ok_or(excluding)?;
        let zero = Int::NonNegative(0);
        if Width::ALL.into_iter().any(|it| !domain.contains(zero, it)) {
            return Err("a domain that admits 0 at every pointer width".into());
        }
        let mut codes = [Niche::Not; Width::COUNT];
        for width in Width::ALL {
            codes[width.index()] = niche_code(domain, int, width)?;
        }
        return Ok(codes);
    }

    /// The integer type of the field. `Err` if it is no integer, or if other
    /// code can write the field. Storage can only change a field that typekin
    /// controls.
    fn owns_field(
        &self,
        raw: Num,
    ) -> Result<N, String> {
        let Num::Int(int) = raw
        else {
            return Err("an integer type".to_string());
        };
        if !self.owns_value() {
            return Err("a private value field".to_string());
        }
        return Ok(int);
    }

    /// The range of the domain if it has at most `limit` values. `Err` says why
    /// the storage can't use it: the range must be the same at every pointer
    /// width, and smaller than the primitive.
    fn enum_hull(
        &self,
        raw: Num,
        limit: u128,
    ) -> Result<(Int, Int), String> {
        let int = self.owns_field(raw)?;
        let same = "a domain with one hull at every pointer width";
        let domain = self.validation.resolved().ok_or(same)?;
        let hulls = Width::ALL.map(|width| domain.values(width).ok()?.hull());
        let Some(hull) = hulls[0]
        else {
            return Err(same.to_string());
        };
        if hulls.iter().any(|it| *it != Some(hull)) {
            return Err(same.to_string());
        }
        let full = Width::ALL
            .into_iter()
            .any(|width| int.bounds_for_pointer_width(width) == hull);
        if full {
            return Err("a domain narrower than the raw type".to_string());
        }
        let values = hull_values(hull).filter(|it| *it <= limit);
        if values.is_none() {
            return Err(format!("a hull of at most {limit} values"));
        }
        return Ok(hull);
    }
}
