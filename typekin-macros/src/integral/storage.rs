//! The storage of the value field: what holds the raw value (`Base`,
//! `Niche`), the one path that reads or writes it (`StoragePlan`), and how
//! a wrapper's configuration settles it (ADR 0011, ADR 0012).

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
use syn::Visibility;

use crate::domain::int::ResolvedDomain;
use crate::integral::cfg::{
    Cfg,
    Storage,
    UnsafeCode,
};
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::maker::{
    IntegralTarget,
    is_private,
};
use crate::zmachinery::zz_flags::Flag as _;
use crate::zmachinery::zz_lib::{
    Failure,
    Named as _,
    derive_attr,
};
use crate::zmachinery::zz_names::Names;
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    Int,
    N,
    Num,
    Width,
    by_width,
};

/// The most values enum storage covers by default (ADR 0012, Q21).
const ENUM_STORAGE_DEFAULT: u128 = 256;

/// The most values enum storage covers with `storage = enum`.
const ENUM_STORAGE_MAX: u128 = 4096;

/// How many values `lo..=hi` holds, where that fits `u128`.
fn hull_values((lo, hi): (Int, Int)) -> Option<u128> {
    let span = match (lo, hi) {
        (Int::NonNegative(lo), Int::NonNegative(hi)) => hi.checked_sub(lo),
        (Int::Negative(lo), Int::NonNegative(hi)) => lo.checked_add(hi),
        (Int::Negative(lo), Int::Negative(hi)) => lo.checked_sub(hi),
        (Int::NonNegative(_), Int::Negative(_)) => None,
    };
    return span?.checked_add(1);
}

/// Niche storage's encoding of `subject` at `width` (ADR 0012): the
/// excluded value moved onto 0 is unsigned `MAX` or signed `-1` (`!raw`),
/// signed `MIN` (`raw ^ MIN`), else the value past the domain's hull, else
/// the excluded value next to a piece of the domain's form nearest to 0
/// (`raw.wrapping_sub(e)`); or what the domain lacks.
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
    // Within a residue, a piece's neighbors are excluded where they exist;
    // a residue without pieces holds the neighbors of the others' ends.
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

/// The storage of the value: what `storage = narrow | pattern | niche`
/// asks for (`Cfg::settle_narrow_storage`, `settle_pattern_storage`,
/// `settle_niche_storage`), else enum storage where
/// `Cfg::settle_enum_storage` chooses it, else `NonZero` or the primitive,
/// inside `Wrapping` or not. Under `unsafe_code = allow` its writes skip
/// the safe test and its reads assume the domain's hull
/// (`Cfg::assumed_hull`) where the storage type does not state it.
pub(crate) fn storage_plan(
    cfg: &mut Cfg,
    target: &IntegralTarget,
    raw: Num,
    field_visibility: &Visibility,
) -> syn::Result<StoragePlan> {
    let private = is_private(field_visibility);
    let narrow = cfg.settle_narrow_storage(raw, private)?;
    let pattern = cfg.settle_pattern_storage(raw, private)?;
    let niche = cfg.settle_niche_storage(raw, private)?;
    let hull = cfg.settle_enum_storage(raw, private)?;
    let plan = match (narrow, pattern, niche, hull) {
        (Some(narrow), ..) => StoragePlan::narrow(raw, narrow),
        (_, Some(hull), ..) => StoragePlan::pattern(raw, hull),
        (_, _, Some(codes), _) => StoragePlan::niche(raw, codes),
        (_, _, _, Some(hull)) => {
            let names = Names::<IntegralName>::default()
                .resolve(target.ident.clone(), target.occupied_names.clone());
            let name = names.get(IntegralName::StorageEnum);
            StoragePlan::enumerated(raw, hull, name)
        }
        (None, None, None, None) => StoragePlan::new(
            raw,
            cfg.requires_non_zero_storage(),
            cfg.requires_wrapping_storage(),
        ),
    };
    if !cfg.generates_unsafe(raw) {
        return Ok(plan);
    }
    let assumed = match plan.base {
        Base::Enum { .. } | Base::Pattern { .. } => None,
        Base::Plain | Base::NonZero | Base::Narrow(_) | Base::Niche(_) => {
            cfg.assumed_hull(raw, private)
        }
    };
    return Ok(plan.unchecked(assumed, target.ident.span()));
}

/// `value` as an unsuffixed literal, negated where negative.
fn int_literal(value: Int) -> TokenStream {
    let magnitude = Literal::u128_unsuffixed(value.magnitude());
    return match value.is_negative() {
        true => quote! { -#magnitude },
        false => quote! { #magnitude },
    };
}

/// Whether `value` (an identifier) lies in `lo..=hi`: both compares joined
/// by a non-short-circuit `&`, which LLVM folds into one range compare,
/// where the branch of `&&` can stay a separate test.
fn hull_test(
    lo: Int,
    hi: Int,
    value: &TokenStream,
) -> TokenStream {
    let lo = int_literal(lo);
    let hi = int_literal(hi);
    return quote! { (#lo <= #value) & (#value <= #hi) };
}

/// Every value of `lo..=hi`, in order.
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

/// What holds the raw value, inside `Wrapping` or not.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Base {
    /// The raw type itself.
    Plain,
    /// `::core::num::NonZero*`: zero cannot be stored.
    NonZero,
    /// The enum `name`, `#[repr(raw)]`, with one variant per value of
    /// `lo..=hi`: rustc and LLVM know the hull, and nothing outside it can
    /// be stored (ADR 0012).
    Enum { lo: Int, hi: Int, name: Ident },
    /// The narrower primitive `ty` of the raw type's signedness, which
    /// holds the hull (`storage = narrow`): `size_of` shrinks.
    Narrow(N),
    /// `::core::num::NonZero*` holding the raw value encoded per pointer
    /// width so that an excluded value lands on 0 (`storage = niche`, ADR
    /// 0034): `Option` takes that niche.
    Niche([Niche; Width::COUNT]),
    /// `pattern_type!(raw is lo..=hi)` (`storage = pattern`, U6 of ADR
    /// 0039): rustc and LLVM know the hull at any size.
    Pattern { lo: Int, hi: Int },
}

/// How niche storage encodes the raw value at one pointer width (ADR 0012):
/// the excluded value it moves onto 0 decides.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Niche {
    /// `!raw`: unsigned `MAX` or signed `-1` is excluded.
    Not,
    /// `raw ^ MIN`: signed `MIN` is excluded.
    Flip,
    /// `raw.wrapping_sub(e)`: the excluded `e`.
    Shift(Int),
}

impl Niche {
    /// The stored value of `raw` (`decode`: the raw value of the stored
    /// `raw`), both of the raw type `ty`.
    fn code(
        self,
        ty: &Ident,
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

/// How a wrapper stores its raw value. Every read of the field goes through
/// `extract`, every write through `storage_expression`.
#[derive(Clone, Debug)]
pub(crate) struct StoragePlan {
    pub(crate) raw: Num,
    pub(crate) base: Base,
    pub(crate) wrapping: bool,
    /// `unsafe_code = allow` (ADR 0011): writes that validation or a proof
    /// already checked skip the storage's safe test (U2, U5, U6), and
    /// `NonZero` storage lends the raw value by a pointer cast (U7).
    unchecked: bool,
    /// The hull every stored value lies in, which reads assume (U1).
    assumed: Option<(Int, Int)>,
    /// Where the storage's `unsafe` blocks are reported: the annotated
    /// type's name, so rustc's `unsafe_code` lint sees them
    /// (`zz_lib::unsafe_block`).
    unsafe_span: Span,
}

impl StoragePlan {
    pub(crate) fn primitive(raw: impl Into<Num>) -> Self {
        return Self::new(raw, false, false);
    }

    pub(crate) fn new(
        raw: impl Into<Num>,
        non_zero: bool,
        wrapping: bool,
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: match non_zero {
                true => Base::NonZero,
                false => Base::Plain,
            },
            wrapping,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Enum storage over `lo..=hi`, in the enum `name`.
    pub(crate) fn enumerated(
        raw: impl Into<Num>,
        (lo, hi): (Int, Int),
        name: Ident,
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Enum { lo, hi, name },
            wrapping: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Narrow storage: the raw value in the primitive `narrow`.
    pub(crate) fn narrow(
        raw: impl Into<Num>,
        narrow: N,
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Narrow(narrow),
            wrapping: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Niche storage, encoding per pointer width as `codes` say.
    pub(crate) fn niche(
        raw: impl Into<Num>,
        codes: [Niche; Width::COUNT],
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Niche(codes),
            wrapping: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Pattern-type storage over `lo..=hi`: it exists only under
    /// `unsafe_code = allow`, so `storage_plan` always makes it
    /// `unchecked` (U6).
    pub(crate) fn pattern(
        raw: impl Into<Num>,
        (lo, hi): (Int, Int),
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Pattern { lo, hi },
            wrapping: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// This storage under `unsafe_code = allow`: writes skip the safe test
    /// (behind a debug-build check), reads assume `assumed`, the hull every
    /// valid value lies in, and each `unsafe` block is reported at `span`,
    /// the annotated type's name.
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

    /// `unsafe { body }` reported at the annotated type's name.
    fn unsafe_block(
        &self,
        body: TokenStream,
    ) -> TokenStream {
        return crate::zmachinery::zz_lib::unsafe_block(self.unsafe_span, body);
    }

    pub(crate) fn rewrites_field(&self) -> bool {
        return self.base != Base::Plain || self.wrapping;
    }

    /// Whether writing a raw value to the storage can panic: `NonZero`
    /// tests it for zero, niche storage its encoding, enum, narrow and
    /// pattern storage their range, also after validation or a proof ruled
    /// the value out (unchecked writes: in debug builds).
    pub(crate) fn write_panics(&self) -> bool {
        return self.base != Base::Plain;
    }

    /// What a write the storage cannot hold panics with.
    pub(crate) fn unstorable(&self) -> Failure {
        return match self.base {
            Base::Enum { .. }
            | Base::Narrow(_)
            | Base::Niche(_)
            | Base::Pattern { .. } => Failure::Unstorable,
            Base::Plain | Base::NonZero => Failure::Zero,
        };
    }

    /// The primitive the field holds: the raw type, or narrow storage's.
    fn held(&self) -> Ident {
        return match self.base {
            Base::Narrow(narrow) => format_ident!("{}", narrow.name()),
            _ => format_ident!("{}", self.raw.name()),
        };
    }

    fn non_zero_name(&self) -> &'static str {
        return self
            .raw
            .int()
            .expect("NonZero storage is integer-only")
            .non_zero_rust_name();
    }

    pub(crate) fn field_type(&self) -> TokenStream {
        let raw = format_ident!("{}", self.raw.name());
        let storage = match &self.base {
            Base::NonZero | Base::Niche(_) => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                quote! { ::core::num::#non_zero }
            }
            Base::Enum { name, .. } => quote! { #name },
            Base::Narrow(narrow) => {
                let narrow = format_ident!("{}", narrow.name());
                quote! { #narrow }
            }
            Base::Pattern { .. } => self.pattern_type(),
            Base::Plain => quote! { #raw },
        };

        return if self.wrapping {
            quote! { ::core::num::Wrapping<#storage> }
        }
        else {
            storage
        };
    }

    /// The pattern type of pattern storage: the raw type over the hull.
    fn pattern_type(&self) -> TokenStream {
        let Base::Pattern { lo, hi } = self.base
        else {
            unreachable!("only pattern storage has a pattern type");
        };
        let raw = format_ident!("{}", self.raw.name());
        let lo = int_literal(lo);
        let hi = int_literal(hi);
        return quote! { ::core::pat::pattern_type!(#raw is #lo..=#hi) };
    }

    /// `raw` as niche storage stores it (`decode`: the raw value of the
    /// stored `raw`), per pointer width where the encodings differ.
    fn niche_coded(
        &self,
        raw: TokenStream,
        decode: bool,
    ) -> TokenStream {
        let Base::Niche(codes) = self.base
        else {
            return raw;
        };
        let ty = format_ident!("{}", self.raw.name());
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

    /// The storage holding `raw`. `NonZero` storage checks for zero with the
    /// safe constructor (niche storage the encoded value), enum storage for
    /// its hull with the enum's constructor, narrow storage that the value
    /// survives the narrowing, each panicking with the literal
    /// `unstorable`, whether or not validation already ruled the value out;
    /// a validating constructor takes `refusable` instead where there is
    /// one. Under `unsafe_code = allow`, `NonZero` and niche storage are
    /// built with `new_unchecked` (U2), narrow storage casts, and pattern
    /// storage transmutes (U6), each testing only in debug builds; enum
    /// storage keeps its hull test under every level.
    pub(crate) fn storage_expression(
        &self,
        raw: TokenStream,
        unstorable: &str,
    ) -> TokenStream {
        let panic = crate::zmachinery::zz_lib::panic_with(unstorable);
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
        let storage = match &self.base {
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
                let raw_ty = format_ident!("{}", self.raw.name());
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
            Base::Narrow(narrow) => {
                let narrow = format_ident!("{}", narrow.name());
                let raw_ty = format_ident!("{}", self.raw.name());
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
            Base::Plain => raw,
        };

        return self.holding(storage);
    }

    /// The safe constructor of the field's content from `raw`, an
    /// `Option`, where a write can be refused: `NonZero` and niche storage
    /// outside `unsafe_code = allow`, and enum storage. A validating
    /// constructor rejects its `None` with the values validation rejects
    /// (`Validation::construct_stored`), so LLVM merges the storage's test
    /// into validation's own tests rather than keeping a panic where it
    /// cannot see that validation excludes the value (a `mul` atom).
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
            Base::Enum { name, .. } => {
                Some(quote! { #name::__typekin_store(#raw) })
            }
            _ => None,
        };
    }

    /// Whether the storage has a `refusable` constructor.
    pub(crate) fn refuses(&self) -> bool {
        return self.refusable(&TokenStream::new()).is_some();
    }

    /// The field holding `content`, the storage's own value: in `Wrapping`
    /// or not.
    pub(crate) fn holding(
        &self,
        content: TokenStream,
    ) -> TokenStream {
        return if self.wrapping {
            quote! { ::core::num::Wrapping(#content) }
        }
        else {
            content
        };
    }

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

    /// The raw value in `storage`, without assumptions.
    fn extract_plain(
        &self,
        storage: TokenStream,
    ) -> TokenStream {
        let storage = if self.wrapping {
            quote! { (#storage).0 }
        }
        else {
            storage
        };

        let raw = format_ident!("{}", self.raw.name());
        return match self.base {
            Base::NonZero => quote! { (#storage).get() },
            Base::Niche(_) => {
                self.niche_coded(quote! { (#storage).get() }, true)
            }
            Base::Enum { .. } | Base::Narrow(_) => {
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

    /// A borrow of the raw value in `storage`: the raw type itself lends
    /// one, `NonZero` storage under `unsafe_code = allow` by a pointer cast
    /// (U7, documented on the borrowing method by
    /// `borrow_doc`). `None` where the storage lends none: enum, narrow,
    /// niche and pattern storage hold no raw value, and safe `NonZero`
    /// storage has no safe borrow; `Cfg::settle` turns `AsRef` off for
    /// them, with a diagnostic where it was asked for (a plan an
    /// `ekran_with` caller builds can still lack one).
    pub(crate) fn extract_ref(
        &self,
        storage: TokenStream,
    ) -> Option<TokenStream> {
        let field = match self.wrapping {
            true => quote! { (#storage).0 },
            false => storage,
        };
        let raw = format_ident!("{}", self.raw.name());
        return match self.base {
            Base::Plain => Some(quote! { &#field }),
            Base::NonZero if self.unchecked => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                // U7 goes once `rust-version` (Cargo.toml) reaches 1.101,
                // which stabilizes `impl From<&NonZero<T>> for &T`
                // (`more_from_nonzero`): borrow through it instead, for
                // `unsafe_code = deny` too, and drop the `deny` rejection in
                // `Cfg::settle_as_ref`.
                let cast = self.unsafe_block(quote! {
                    &*::core::ptr::from_ref(non_zero).cast::<#raw>()
                });
                Some(quote! {
                    {
                        let non_zero: &::core::num::#non_zero = &#field;
                        // SAFETY: `NonZero<T>` has the layout of `T` and its
                        // values are valid `T`s, so a shared borrow of one
                        // reads as a `T` (U7); debug builds compare below.
                        let raw = #cast;
                        ::core::debug_assert!(
                            *raw == non_zero.get(),
                            "typekin storage invariant violated",
                        );
                        raw
                    }
                })
            }
            Base::NonZero
            | Base::Enum { .. }
            | Base::Narrow(_)
            | Base::Niche(_)
            | Base::Pattern { .. } => None,
        };
    }

    /// The doc line of a method that borrows through `extract_ref`, where
    /// that is a pointer cast (U7): when the cast goes.
    pub(crate) fn borrow_doc(&self) -> Option<&'static str> {
        return (self.base == Base::NonZero && self.unchecked).then_some(
            " Borrows out of `NonZero` storage by a pointer cast (typekin's \
            `unsafe_code = allow`); once typekin's `rust-version` reaches \
            1.101, which stabilizes `impl From<&NonZero<T>> for &T`, this \
            becomes that safe conversion.",
        );
    }

    /// What the storage holds, for the annotated type's `# Layout` doc
    /// paragraph: the stored type, which bit patterns are valid, and the
    /// key that keeps the primitive. `None` where the field holds the raw
    /// type (or `Wrapping` of it) and reads assume nothing.
    pub(crate) fn layout_doc(&self) -> Option<String> {
        let raw = self.raw.name();
        let assumed = self.assumed.filter(|_| self.unchecked);
        let assumes = assumed.map(|(lo, hi)| {
            format!(
                ", and every read assumes `{lo}..={hi}` \
                (`unsafe_code = allow`)"
            )
        });
        let drop =
            assumed.map(|_| "; `unsafe_code = deny` drops the read assumption");
        let (stored, valid, primitive) = match &self.base {
            Base::Plain => {
                let (lo, hi) = assumed?;
                return Some(format!(
                    " Stored as `{raw}`, but every read assumes \
                    `{lo}..={hi}` (`unsafe_code = allow`): a stored value \
                    outside it, which only `unsafe` code builds \
                    (`transmute`, FFI, `bytemuck`), is undefined behavior. \
                    `unsafe_code = deny` drops the assumption."
                ));
            }
            Base::NonZero => {
                let non_zero = self.non_zero_name();
                let stored = match self.wrapping {
                    true => format!("`Wrapping<{non_zero}>`"),
                    false => format!("`{non_zero}`"),
                };
                let valid = "the bit pattern 0 is invalid".to_string();
                (stored, valid, "without = non_zero")
            }
            Base::Enum { lo, hi, .. } => (
                format!("a `#[repr({raw})]` enum over `{lo}..={hi}`"),
                format!("only the bit patterns of `{lo}..={hi}` are valid"),
                "storage = default",
            ),
            Base::Narrow(narrow) => {
                let narrow = narrow.name();
                (
                    format!("`{narrow}`"),
                    format!("its size is that of `{narrow}`, not `{raw}`"),
                    "storage = default",
                )
            }
            Base::Niche(codes) => (
                format!("`{}`", self.non_zero_name()),
                format!(
                    "it holds {}, not the value, so the bit pattern 0 is \
                    invalid",
                    self.niche_doc(codes)
                ),
                "storage = default",
            ),
            Base::Pattern { lo, hi } => (
                format!("`pattern_type!({raw} is {lo}..={hi})`"),
                format!("only the bit patterns of `{lo}..={hi}` are valid"),
                "storage = default",
            ),
        };
        let assumes = assumes.unwrap_or_default();
        let drop = drop.unwrap_or_default();
        return Some(format!(
            " Stored as {stored}: {valid}{assumes}. Building it from other \
            bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and \
            rustc's `improper_ctypes` lints do not flag this type: pass the \
            raw `{raw}` across FFI and build it with `try_make`. \
            `{primitive}` keeps the primitive{drop}."
        ));
    }

    /// The encoding of niche storage `codes` as documentation text: one
    /// expression, or one per pointer width where they differ.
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

    /// The enum of enum storage, declared beside the item: one variant per
    /// value of the hull, `#[repr(raw)]`, and its `const` constructor, which
    /// tests the hull and builds the variant with a `match`, or under
    /// `unsafe_code = allow` with `transmute` (U5), which LLVM
    /// folds where the `match` became a jump table. It derives `Copy`,
    /// `clone` and `partial_eq` (the wrapper's own derives, const where
    /// those are) and `Eq`: the wrapper's traits go through `raw()`.
    pub(crate) fn declaration(
        &self,
        clone: &TokenStream,
        partial_eq: &TokenStream,
    ) -> TokenStream {
        let Base::Enum { lo, hi, name } = &self.base
        else {
            return TokenStream::new();
        };
        let raw = format_ident!("{}", self.raw.name());
        let members = hull_members(*lo, *hi);
        let variants = members
            .iter()
            .map(|it| match it {
                Int::NonNegative(magnitude) => format_ident!("V{magnitude}"),
                Int::Negative(magnitude) => format_ident!("M{magnitude}"),
            })
            .collect::<Vec<_>>();
        let values = members.iter().map(|it| int_literal(*it));
        let values = values.collect::<Vec<_>>();
        let held = hull_test(*lo, *hi, &quote! { raw });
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
        // Built by `transmute`, the variants are never named.
        let dead_code = self.unchecked.then(|| quote! { #[allow(dead_code)] });
        let copy = derive_attr(quote! { ::core::marker::Copy });
        let eq = derive_attr(quote! { ::core::cmp::Eq });
        return quote! {
            #[doc(hidden)]
            #dead_code
            #copy
            #clone
            #partial_eq
            #eq
            #[repr(#raw)]
            enum #name {
                #(#variants = #values,)*
            }

            impl #name {
                #[inline(always)]
                #[allow(unused_comparisons)]
                const fn __typekin_store(
                    raw: #raw,
                ) -> ::core::option::Option<Self> {
                    #store
                }
            }
        };
    }

    pub(crate) fn layout_assertions(
        &self,
        target: TokenStream,
    ) -> TokenStream {
        let raw = self.held();
        return quote! {
            if !(::core::mem::size_of::<#target>()
                == ::core::mem::size_of::<#raw>())
            {
                ::core::panic!(
                    "invalid integral storage size"
                );
            };
            if !(::core::mem::align_of::<#target>()
                == ::core::mem::align_of::<#raw>())
            {
                ::core::panic!(
                    "invalid integral storage alignment"
                );
            };
        };
    }
}

impl Cfg {
    /// `NonZero` storage lends `&raw` only by a pointer cast (ADR 0011,
    /// U7), so under `unsafe_code = deny` `AsRef` defaults off there, and
    /// asking for it is an error.
    pub(crate) fn settle_as_ref(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if !self.requires_non_zero_storage() || self.generates_unsafe(raw) {
            return Ok(());
        }
        return self.deny_flags(&[IntegralFlag::AsRef], |flag| {
            let name = flag.name();
            return format!(
                "{name} cannot borrow the raw value of NonZero storage under \
                `unsafe_code = deny`; use `unsafe_code = allow` to borrow it \
                by a pointer cast, or `without = non_zero` to store the \
                primitive"
            );
        });
    }

    /// The span of `storage = kind`, when `storage` asks for `kind`.
    pub(crate) fn storage_span(
        &self,
        kind: Storage,
    ) -> Option<Span> {
        return match self.wide.storage {
            Some((it, span)) if it == kind => Some(span),
            _ => None,
        };
    }

    /// Turns `AsRef<raw>` off beside `storage`, which holds no raw value to
    /// lend; asking for it is an error.
    fn deny_storage_as_ref(
        &mut self,
        storage: Storage,
    ) -> syn::Result<()> {
        return self.deny_flags(&[IntegralFlag::AsRef], |flag| {
            let name = flag.name();
            let storage = storage.name();
            return format!(
                "{name} cannot borrow the raw value of {storage} storage; use \
                `storage = default` to keep the primitive"
            );
        });
    }

    /// The hull `lo..=hi` enum storage covers, or `None` for another
    /// storage. `storage = enum` asks for it, up to `ENUM_STORAGE_MAX`
    /// values. Without `storage`, it is chosen where the domain's hull is
    /// the same at every pointer width, narrower than the raw type, and
    /// holds at most `ENUM_STORAGE_DEFAULT` values, except under
    /// `unsafe_code = deny`, where the safe construction's `match` can
    /// compile to a table. It needs the field to itself: a private field,
    /// no `Wrapping` storage, no hand-written field access. `AsRef<raw>` is
    /// then off, and asking for it is an error.
    pub(crate) fn settle_enum_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<(Int, Int)>> {
        let explicit = match self.wide.storage {
            Some((Storage::Enum, span)) => Some(span),
            Some(_) => return Ok(None),
            None => None,
        };
        let deny = self.wide.unsafe_code() == UnsafeCode::Deny;
        if explicit.is_none() && deny {
            return Ok(None);
        }
        let limit = match explicit {
            Some(_) => ENUM_STORAGE_MAX,
            None => ENUM_STORAGE_DEFAULT,
        };
        let hull = match self.enum_hull(raw, private, limit) {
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
        self.deny_storage_as_ref(Storage::Enum)?;
        return Ok(Some(hull));
    }

    /// Whether generated code uses `unsafe` (ADR 0011): integers under
    /// `unsafe_code = allow`.
    pub(crate) fn generates_unsafe(
        &self,
        raw: Num,
    ) -> bool {
        return matches!(raw, Num::Int(_))
            && self.wide.unsafe_code() == UnsafeCode::Allow;
    }

    /// The hull reads may assume (U1): the domain's, where enum storage
    /// could cover it at any size and it is narrower than the raw type.
    pub(crate) fn assumed_hull(
        &self,
        raw: Num,
        private: bool,
    ) -> Option<(Int, Int)> {
        return self.enum_hull(raw, private, u128::MAX).ok();
    }

    /// The narrower primitive `storage = narrow` stores the value in: the
    /// narrowest of the raw type's signedness that holds the domain's hull
    /// at every pointer width. It needs what enum storage needs and turns
    /// `AsRef<raw>` off as it does.
    pub(crate) fn settle_narrow_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<N>> {
        let Some(span) = self.storage_span(Storage::Narrow)
        else {
            return Ok(None);
        };
        let hull =
            self.enum_hull(raw, private, u128::MAX).or_else(|reason| {
                span.fail(format!("narrow storage needs {reason}"))
            })?;
        let Num::Int(int) = raw
        else {
            unreachable!("a hull is an integer's");
        };
        // Fixed widths only: a pointer-sized field would change size per
        // target.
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
        self.deny_storage_as_ref(Storage::Narrow)?;
        return Ok(Some(narrow));
    }

    /// The hull `storage = pattern` stores the value over, as
    /// `pattern_type!(raw is lo..=hi)` (U6): it needs what enum storage
    /// needs, at any hull size, and `unsafe_code = allow`, and turns
    /// `AsRef<raw>` off as enum storage does.
    pub(crate) fn settle_pattern_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<(Int, Int)>> {
        let Some(span) = self.storage_span(Storage::Pattern)
        else {
            return Ok(None);
        };
        if !self.flags.has(IntegralFlag::Nightly) {
            return span.fail(
                "pattern storage is a nightly feature; add `with = nightly`",
            );
        }
        if !self.generates_unsafe(raw) {
            return span.fail("pattern storage needs `unsafe_code = allow`");
        }
        let hull =
            self.enum_hull(raw, private, u128::MAX).or_else(|reason| {
                span.fail(format!("pattern storage needs {reason}"))
            })?;
        self.deny_storage_as_ref(Storage::Pattern)?;
        return Ok(Some(hull));
    }

    /// How `storage = niche` encodes the value at each pointer width (ADR
    /// 0034): in `NonZero`, with an excluded value moved onto 0. It needs a
    /// domain that admits 0 (one that excludes it has `NonZero` storage
    /// already) and excludes a value at every width, and the field to
    /// itself as enum storage does, and turns `AsRef<raw>` off as it does.
    pub(crate) fn settle_niche_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<[Niche; Width::COUNT]>> {
        let Some(span) = self.storage_span(Storage::Niche)
        else {
            return Ok(None);
        };
        if self.requires_non_zero_storage() {
            return span.fail(
                "niche storage needs a domain that admits 0; this one \
                excludes 0, so `NonZero` storage already gives `Option` its \
                niche; remove `storage = niche`",
            );
        }
        let codes = self.niche_codes(raw, private).or_else(|reason| {
            span.fail(format!("niche storage needs {reason}"))
        })?;
        self.deny_storage_as_ref(Storage::Niche)?;
        return Ok(Some(codes));
    }

    /// Niche storage's encoding at every pointer width, or what it lacks.
    fn niche_codes(
        &self,
        raw: Num,
        private: bool,
    ) -> Result<[Niche; Width::COUNT], String> {
        let int = self.owns_field(raw, private)?;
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

    /// The integer type of a field that rewritten storage (enum, narrow,
    /// niche, pattern) has to itself, or what it lacks: a private field,
    /// no `Wrapping` storage, no hand-written field access.
    fn owns_field(
        &self,
        raw: Num,
        private: bool,
    ) -> Result<N, String> {
        let Num::Int(int) = raw
        else {
            return Err("an integer type".to_string());
        };
        if !private {
            return Err("a private value field".to_string());
        }
        if self.wrapping_storage {
            return Err("a field outside `Wrapping` storage".to_string());
        }
        return Ok(int);
    }

    /// The hull enum storage would cover, or what it lacks.
    fn enum_hull(
        &self,
        raw: Num,
        private: bool,
        limit: u128,
    ) -> Result<(Int, Int), String> {
        let int = self.owns_field(raw, private)?;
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
