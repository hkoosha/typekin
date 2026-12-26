use proc_macro2::{
    Ident,
    Literal,
    TokenStream,
};
use quote::format_ident;
use syn::ext::IdentExt as _;
use syn::{
    GenericParam,
    Lifetime,
    LifetimeParam,
    Path,
};
use typekin_proof::internal::float_within::{
    FloatSet,
    FloatVerdict,
    float_from_float,
    float_from_int,
};
use typekin_proof::{
    FloatFlags,
    FloatKind,
    IntDomain,
};

use crate::domain::float::FloatForm;
use crate::domain::within::Opaque;
use crate::typ::integral::cfg::{
    Kind,
    Translation,
    UnsafeCode,
    translate,
};
use crate::typ::integral::compute::{
    Body,
    OpRef,
};
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::typ::integral::friend_proofs::WithinProof;
use crate::typ::integral::maker::Maker;
use crate::zmachinery::facet::base::{
    DomainConsts,
    Facet,
};
use crate::zmachinery::forward::{
    CoreFwd,
    InDomain,
};
use crate::zmachinery::friend::{
    Capability,
    Friend,
};
use crate::zmachinery::lib::{
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
    panic_with,
    unsafe_block,
};
use crate::zmachinery::lit;
use crate::zmachinery::quote::{
    generated,
    lifetime,
    quote,
};
use crate::zmachinery::runner::MkErr as _;
use crate::zmachinery::values::{
    F,
    FnName,
    N,
    Num,
    Op,
    OpSpec,
    Width,
};

/// `Sum` and `Product`: each one's flag, the operator it folds, its
/// `core::iter` trait and that trait's method.
const FOLDS: [(IntegralFlag, Op, &str, &str); 2] = [
    (IntegralFlag::Sum, Op::Add, "Sum", "sum"),
    (IntegralFlag::Product, Op::Mul, "Product", "product"),
];

/// One impl of `Sum` or `Product`.
struct Fold<'a> {
    /// The operator folded: `+` or `*`.
    spec: &'a OpSpec,
    /// `Sum` or `Product`.
    name: Ident,
    /// `sum` or `product`.
    method: Ident,
    /// The lifetime of items taken by reference; `None` takes them by
    /// value.
    lifetime: Option<&'a Lifetime>,
}

impl Fold<'_> {
    /// The type value of the item `it`.
    fn item(&self) -> TokenStream {
        return match self.lifetime {
            Some(_) => quote! { *__it },
            None => quote! { __it },
        };
    }

    /// What stands before the type of item taken by reference.
    fn borrow(&self) -> Option<TokenStream> {
        return self.lifetime.map(|it| quote! { &#it });
    }

    /// The generic parameter the impl adds: the items' lifetime.
    fn parameters(&self) -> Vec<GenericParam> {
        return self
            .lifetime
            .map(|it| GenericParam::Lifetime(LifetimeParam::new(it.clone())))
            .into_iter()
            .collect();
    }
}

/// A primitive's proof kind, at expansion and in the emitted constant.
fn proof_kind(float: F) -> FloatKind {
    return match float {
        F::F032 => FloatKind::F32,
        F::F064 => FloatKind::F64,
    };
}

/// Pointer-sized sources must work at every supported width. Name the
/// first failing width only if it changes the verdict.
fn primitive_verdict(
    source: Num,
    target: FloatSet<'_>,
) -> (FloatVerdict, Option<Width>) {
    let int = match source {
        Num::Int(int) => int,
        Num::Float(float) => {
            let source = FloatSet::full(proof_kind(float));
            return (float_from_float(source, target), None);
        }
    };
    let verdict = |width| {
        let bits = int.bits_for_pointer_width(width) as u32;
        let raw = IntDomain::<()>::new(int.is_signed(), bits);
        let form = raw.form().expect("a primitive has its full form");
        return float_from_int(form.pieces(), target);
    };
    if !matches!(int, N::USIZ | N::ISIZ) {
        return (verdict(Width::W16), None);
    }
    let verdicts = Width::ALL.map(verdict);
    let first = verdicts[0];
    if verdicts.iter().all(|it| *it == first) {
        return (first, None);
    }
    let i = verdicts.iter().position(|it| !it.is_proven()).unwrap();
    return (verdicts[i], Some(Width::ALL[i]));
}

/// The targets where a float's `PartialOrd` methods stay written out
/// rather than derived or forwarded to the facet crate (ADR 0019). Core's
/// default `ge` goes through `partial_cmp`, which LLVM does not fold back
/// into one comparison for floats on AArch64 and ARM at opt-levels 1, s,
/// and z (3 against 8 instructions on AArch64, 5 against 11 on ARMv7).
/// Integers, and floats on every other target, compile alike either way.
/// `test_partial_ord_asm.rs` fails once LLVM folds it; then this can go.
pub(crate) fn explicit_float_order() -> TokenStream {
    return quote! { any(target_arch = "aarch64", target_arch = "arm") };
}

/// Float types typekin names but does not support (diagnostic only).
pub(crate) const UNSUPPORTED_FLOATS: [&str; 2] = [
    "f16",
    "f128",
];

impl Maker {
    /// Total order of two non-NaN floats `lhs` and `rhs` (`-0.0 == +0.0`).
    pub(crate) fn float_cmp() -> TokenStream {
        return quote! {
            return if __lhs < __rhs {
                ::core::cmp::Ordering::Less
            }
            else if __lhs > __rhs {
                ::core::cmp::Ordering::Greater
            }
            else {
                ::core::cmp::Ordering::Equal
            };
        };
    }

    fn float_kind(&self) -> FloatKind {
        let Num::Float(float) = self.el
        else {
            unreachable!("a float proof has a float target");
        };
        return proof_kind(float);
    }

    fn float_kind_tokens(&self) -> TokenStream {
        let kind = Facet::proof(self.ctx.cfg.facet.as_ref(), "FloatKind");
        return match self.float_kind() {
            FloatKind::F32 => quote! { #kind::F32 },
            FloatKind::F64 => quote! { #kind::F64 },
        };
    }

    /// The form a source publishes: `proof::FloatForm::f64(&[..], ..)`.
    fn published_float_form(
        &self,
        form: &FloatForm,
    ) -> TokenStream {
        let ty = Facet::proof(self.ctx.cfg.facet.as_ref(), "FloatForm");
        let (constructor, set) = self.float_set_tokens(form);
        return quote! { #ty::#constructor(#set) };
    }

    /// The set a proof checks against, unchecked: its intervals are only
    /// borrowed, since a proof may stand where no constant can be promoted.
    fn float_target_set(
        &self,
        form: &FloatForm,
    ) -> TokenStream {
        let within =
            Facet::internal(self.ctx.cfg.facet.as_ref(), "float_within");
        let kind = self.float_kind_tokens();
        let (_, set) = self.float_set_tokens(form);
        return quote! { #within::FloatSet::new(#kind, #set) };
    }

    /// The constructor of the type's kind, and the intervals and flags of
    /// `form`: `&[..], flags`.
    fn float_set_tokens(
        &self,
        form: &FloatForm,
    ) -> (TokenStream, TokenStream) {
        let interval =
            Facet::proof(self.ctx.cfg.facet.as_ref(), "FloatInterval");
        let kind = self.float_kind();
        let (float, constructor) = match kind {
            FloatKind::F32 => (F::F032, quote! { f32 }),
            FloatKind::F64 => (F::F064, quote! { f64 }),
        };
        let FloatForm { intervals, flags } = form;
        let intervals = intervals.iter().map(|it| {
            let end = |bits| self.float_value(kind.value(bits), float);
            let (lo, hi) = (end(it.lo), end(it.hi));
            return quote! { #interval::#constructor(#lo, #hi) };
        });
        let flags = self.float_flags_tokens(*flags);
        let set = quote! {
            &[#(#intervals),*], #flags
        };
        return (constructor, set);
    }

    /// The constant for the usual flags; else each one by name.
    fn float_flags_tokens(
        &self,
        flags: FloatFlags,
    ) -> TokenStream {
        let ty = Facet::proof(self.ctx.cfg.facet.as_ref(), "FloatFlags");
        let FloatFlags {
            nan,
            neg_zero,
            pos_zero,
        } = flags;
        return match flags {
            FloatFlags::NONE => quote! { #ty::NONE },
            FloatFlags::ZEROS => quote! { #ty::ZEROS },
            FloatFlags::ALL => quote! { #ty::ALL },
            _ => quote! {
                #ty { nan: #nan, neg_zero: #neg_zero, pos_zero: #pos_zero }
            },
        };
    }

    /// Every raw value without a domain; no exact form with callbacks.
    pub(crate) fn float_form(&self) -> Result<Option<FloatForm>, String> {
        let validation = &self.ctx.cfg.validation;
        if !validation.callbacks.is_empty() {
            let why = Opaque::callbacks(&validation.callbacks);
            return Err(why.describe(&self.target.ident.unraw().to_string()));
        }
        return validation.float_domain().map(|it| it.form()).transpose();
    }

    /// The special values the type can hold, where validation accepts
    /// `flags`: `normalized_float` stores an accepted `-0.0` as `+0.0`.
    fn stored_flags(
        &self,
        flags: FloatFlags,
    ) -> FloatFlags {
        if self.ctx.cfg.kind != Kind::NormalizedFloat {
            return flags;
        }
        return FloatFlags {
            neg_zero: false,
            pos_zero: flags.neg_zero || flags.pos_zero,
            ..flags
        };
    }

    /// A visible field can hold any value, independently of ingress. Even
    /// an opaque private domain may exclude NaN or one of the two zeros.
    fn float_source_shape(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if !cfg.owns_value() {
            return TokenStream::new();
        }
        return match self.float_form() {
            Ok(None) => TokenStream::new(),
            Ok(Some(form)) => {
                let form = self.published_float_form(&FloatForm {
                    flags: self.stored_flags(form.flags),
                    ..form
                });
                quote! { .with_form(#form) }
            }
            Err(why) => {
                let flags = cfg.validation.float_domain().map(|domain| {
                    let flags = self.stored_flags(FloatFlags {
                        nan: domain.admits_nan(),
                        neg_zero: domain.admits_zero(true),
                        pos_zero: domain.admits_zero(false),
                    });
                    let flags = self.float_flags_tokens(flags);
                    quote! { .with_flags(#flags) }
                });
                quote! { .without_form(#why) #flags }
            }
        };
    }

    /// `FloatKin` publishes the domain in every mode (ADR 0026).
    pub(crate) fn make_float_kin(
        &self,
        extremes: Option<&DomainConsts>,
    ) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let kin = Facet::proof(cfg.facet.as_ref(), "FloatKin");
        let domain = Facet::proof(cfg.facet.as_ref(), "FloatDomain");
        let kind = self.float_kind_tokens();
        let shape = self.float_source_shape();
        let extremes = extremes.map(|it| it.builder(Width::ALL[0]));
        let dsl = self.domain_dsl();
        let declaration = lit::declaration(&self.target.ident);
        let builder = quote! {
            #domain::new(#kind) #shape #extremes #dsl .with_declaration(#declaration)
        };
        let value = match cfg.wide.unsafe_code {
            UnsafeCode::Deny => builder,
            // SAFETY (U8): the type enforces the published domain on
            // every ingress, or publishes every value of the raw type.
            UnsafeCode::Allow => {
                let promise = unsafe_block(
                    self.target.ident.span(),
                    quote! { __domain.vouched() },
                );
                quote! { { let __domain = #builder; #promise } }
            }
        };
        return self.impl_trait(
            false,
            kin,
            quote! { const DOMAIN: #domain<Self> = #value; },
        );
    }

    fn float_within_head(
        &self,
        friend: &Friend,
    ) -> String {
        return format!(
            "{} not within {}: ",
            friend.spelled(),
            self.target.ident.unraw(),
        );
    }

    /// Primitive proofs run here. An opaque target may still be checked
    /// exhaustively against an 8-bit table by rustc, like an integer target.
    pub(crate) fn plan_float_within(
        &self,
        friend: &Friend,
        index: usize,
    ) -> syn::Result<WithinProof> {
        let Some(source) = friend.source_primitive()
        else {
            return Ok(WithinProof::Compiled {
                index,
                primitive: None,
            });
        };
        let capability = friend
            .capability(Capability::Within)
            .expect("a `Within` friend");
        let kind = self.float_kind();
        let form = self.float_form();
        let target = match &form {
            Ok(Some(form)) => FloatSet::new(kind, &form.intervals, form.flags),
            _ => FloatSet::full(kind),
        };
        let (verdict, width) = primitive_verdict(source, target);
        if !verdict.is_proven() {
            let head = self.float_within_head(friend);
            let message = match width {
                Some(width) => {
                    format!("{head}{verdict} at {width}-bit pointer width")
                }
                None => format!("{head}{verdict}"),
            };
            return capability.fail(message);
        }
        if let Err(why) = form {
            if let Num::Int(primitive @ (N::U008 | N::I008)) = source
                && self.is_valid_konst()
            {
                return Ok(WithinProof::Compiled {
                    index,
                    primitive: Some(primitive),
                });
            }
            return capability.fail(format!(
                "cannot prove {} within {}: {why}",
                friend.spelled(),
                self.target.ident.unraw(),
            ));
        }
        return Ok(WithinProof::Expanded);
    }

    /// The sealed marker selects `IntKin` or `FloatKin` by inference.
    pub(crate) fn float_friend_domain(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let within =
            Facet::internal(self.ctx.cfg.facet.as_ref(), "float_within");
        let path = friend.source_path();
        return quote! { <#path as #within::Source<_>>::DOMAIN };
    }

    /// A lie about the primitive type must not justify rounding a raw value
    /// before validation sees it.
    fn float_proof_source(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        if let Some(Num::Int(primitive)) = friend.source_primitive() {
            let within =
                Facet::internal(self.ctx.cfg.facet.as_ref(), "float_within");
            let source = self.int_within_source(friend, Some(primitive));
            return quote! {
                let __source = &#within::SourceDomain::Int(#source);
            };
        }
        let path = friend.source_path();
        let raw = friend.reader(self.ctx.names.get(IntegralName::RawFn));
        let domain = self.float_friend_domain(friend);
        return quote! {
            let __source = &#domain;
            __source.check_raw(<#path>::#raw);
        };
    }

    /// The proof constant's body. A form proof also checks exactness.
    pub(crate) fn float_within_proof(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let source = self.float_proof_source(friend);
        let kind = self.float_kind_tokens();
        let head = self.float_within_head(friend);
        let within =
            Facet::internal(self.ctx.cfg.facet.as_ref(), "float_within");
        let target = match self.float_form() {
            Ok(None) => quote! { #within::FloatSet::full(#kind) },
            Ok(Some(form)) => self.float_target_set(&form),
            Err(why) => {
                let table = self.float_table_proof(friend, &head, &why);
                return quote! {
                    #source
                    __source.prove_exact(#kind).require(#head);
                    #table
                };
            }
        };
        return quote! {
            #source
            __source.prove(#target).require(#head);
        };
    }

    /// The statements of a constant that fails unless every value of
    /// `friend` converts without rounding.
    pub(crate) fn float_exact(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let source = self.float_proof_source(friend);
        let kind = self.float_kind_tokens();
        let head = format!(
            "{} -> {} is lossy: ",
            friend.spelled(),
            self.target.ident.unraw(),
        );
        return quote! {
            #source
            __source.prove_exact(#kind).require(#head);
        };
    }

    /// Whether `friend` vouches for its values, and every one of them passes
    /// this type's validation.
    pub(crate) fn float_float_within(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let source = self.float_friend_domain(friend);
        let form = self
            .float_form()
            .expect("`implies` found the form")
            .expect("a validated float has a form");
        let target = self.float_target_set(&form);
        return quote! {
            #source.is_vouched() && (&#source).prove(#target).is_proven()
        };
    }

    fn float_table_proof(
        &self,
        friend: &Friend,
        head: &str,
        why: &str,
    ) -> TokenStream {
        let panic = panic_with(&format!("{head}{why}"));
        if !self.is_valid_konst() {
            return quote! { #panic };
        }
        let outside = format!("{head}value outside the target domain: ");
        let walk = self.within_table_walk(friend, &outside);
        return quote! {
            let ::core::option::Option::Some(__table @ _) = __source.table()
            else {
                #panic
            };
            #walk
        };
    }
}

impl Maker {
    /// A float type's extremes, the least and the greatest valid
    /// number (the infinities without a domain), built without validation;
    /// or why they are not found at expansion.
    pub(crate) fn float_bounds(&self) -> Result<DomainConsts, String> {
        let Num::Float(float) = self.el
        else {
            unreachable!("float bounds are a float's");
        };
        let (least, greatest) = match self.ctx.cfg.validation.float_domain() {
            Some(domain) => domain.extremes()?,
            None => (f64::NEG_INFINITY, f64::INFINITY),
        };
        return Ok(DomainConsts::new(
            [Some((least, greatest)); Width::COUNT],
            |value| self.construct_self(self.float_value(value, float)),
        ));
    }

    /// `value`, a float value widened to `f64` exactly: the infinities
    /// and the extreme finite values as `core` constants, else an exact
    /// literal.
    fn float_value(
        &self,
        value: f64,
        float: F,
    ) -> TokenStream {
        let el = &self.el;
        let max = match float {
            F::F032 => f64::from(f32::MAX),
            F::F064 => f64::MAX,
        };
        let magnitude = match value.abs() {
            it if it == f64::INFINITY => {
                quote! { #el::INFINITY }
            }
            it if it == max => quote! { #el::MAX },
            it => {
                // `Literal::f64_unsuffixed` writes out every zero of 5e-324.
                let literal = match float {
                    F::F032 => format!("{:?}", it as f32),
                    F::F064 => format!("{it:?}"),
                };
                let literal = literal.parse::<Literal>().unwrap();
                quote! { #literal }
            }
        };
        return match value.is_sign_negative() {
            true => quote! { -#magnitude },
            false => magnitude,
        };
    }

    /// The float `make_clamped`: `raw` clamped into a domain that is one
    /// interval of numbers (`ResolvedFloatDomain::interval`), built without
    /// validation in release builds, except for NaN, which has no nearest
    /// member and panics with the ingress message in every build. It can
    /// panic, so `checked` leaves it out; or what it
    /// lacks.
    pub(crate) fn float_make_clamped(&self) -> Result<TokenStream, String> {
        let Num::Float(float) = self.el
        else {
            unreachable!("float clamping is a float's");
        };
        if self.fixed_form().is_none() {
            return Err(
                "panics on NaN, which the `checked` overlay leaves out"
                    .to_string(),
            );
        }
        let validation = &self.ctx.cfg.validation;
        let domain = validation
            .float_domain()
            .ok_or("clamps into the domain, but there is none")?;
        let interval = "clamps into a domain that is one interval of numbers";
        if !validation.callbacks.is_empty() {
            let cause = Opaque::callbacks(&validation.callbacks).cause();
            return Err(format!("{interval}, but {cause}"));
        }
        let (least, greatest) = domain.interval().ok_or_else(|| {
            return format!("{interval}, but the domain is not one");
        })?;
        let below = (least != f64::NEG_INFINITY).then(|| {
            let least = self.float_value(least, float);
            quote! {
                if __raw < #least {
                    #least
                }
                else
            }
        });
        let above = (greatest != f64::INFINITY).then(|| {
            let greatest = self.float_value(greatest, float);
            quote! {
                if __raw > #greatest {
                    #greatest
                }
                else
            }
        });
        let construct = self.construction(
            quote! { __raw },
            Check::Guarded(quote! { __raw.is_nan() }),
            OnInvalid::Panic(self.message(Failure::Value)),
        );
        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::MakeClampedFn);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(true, Output::Value);
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
        let doc = self.clamped_doc();
        return Ok(quote! {
            #[doc = #doc]
            #must_use
            #[inline(always)]
            #track_caller
            pub #konst fn #name(__raw: #el) -> Self {
                let __raw = #below #above {
                    __raw
                };
                #construct
            }
        });
    }

    /// A `core_float` query that every valid value answers alike returns
    /// that answer: its doc line and body.
    pub(crate) fn decided_query(
        &self,
        row: &CoreFwd,
    ) -> Option<(TokenStream, TokenStream)> {
        // Only a value field the type owns keeps every live value valid.
        if row.lens != InDomain::Predicate || !self.ctx.cfg.owns_value() {
            return None;
        }
        let validation = &self.ctx.cfg.validation;
        let answer = validation.float_domain()?.query(row.name)?;
        let quantifier = if answer { "every" } else { "no" };
        let property = match row.name {
            FnName::IsNan => "is NaN",
            FnName::IsFinite => "is finite",
            FnName::IsInfinite => "is infinite",
            FnName::IsNormal => "is normal",
            FnName::IsSubnormal => "is subnormal",
            FnName::IsSignPositive => "has a positive sign",
            FnName::IsSignNegative => "has a negative sign",
            _ => unreachable!("only float predicates have decided answers"),
        };
        let doc = format!(
            " Always `{answer}`: {quantifier} value in the type's domain \
             {property}."
        );
        return Some((quote! { #[doc = #doc] }, quote! { return #answer; }));
    }

    pub(crate) fn make_fmt_exp(&self) -> TokenStream {
        return self.make_fmt_traits(&[
            (IntegralFlag::FmtExpLower, "LowerExp"),
            (IntegralFlag::FmtExpUpper, "UpperExp"),
        ]);
    }

    /// `Sum` and `Product` over values and references.
    pub(crate) fn make_iterator_folds(&self) -> TokenStream {
        // `'item`, unless the type has a lifetime of that name.
        let lifetime = match self.target.uses_generic_names(quote! { item }) {
            true => lifetime("__item"),
            false => lifetime("item"),
        };
        let mut stream = TokenStream::new();
        for (flag, op, name, method) in FOLDS {
            if !self.ctx.cfg.flags.has(flag) {
                continue;
            }
            for lifetime in [
                None,
                Some(&lifetime),
            ] {
                stream.extend(self.fold_impl(&Fold {
                    spec: op.spec(),
                    name: format_ident!("{}", name),
                    method: format_ident!("{}", method),
                    lifetime,
                }));
            }
        }
        return stream;
    }

    /// One impl of a fold. Its output is free: where a failure panics,
    /// the impl is the target's; where it is passed on, the `Result`'s.
    /// Only `core` calls the trait's method (`Iterator::sum`), so a
    /// `#[track_caller]` there would name `core`, not the caller: it has
    /// none.
    fn fold_impl(
        &self,
        fold: &Fold,
    ) -> TokenStream {
        let raw_fn = &self.ctx.raw_fn;
        let item = fold.item();
        let items = quote! { __iter.map(|__it| #raw_fn(#item)) };
        let body = self.compute(OpRef::Fold {
            spec: fold.spec,
            items: &items,
        });
        let panic_at = self.ctx.cfg.wide.panic_at;
        let Some(translation) = translate(body.fails, panic_at, false)
        else {
            return TokenStream::new();
        };
        return match self.passed_failure(body.fails, translation) {
            Some(failure) => {
                let construction =
                    self.result_constructor(body.fails, translation);
                let constructor = construction
                    .path()
                    .expect("a failure is passed on by its constructor");
                self.fold_passing(fold, failure, constructor)
            }
            None => self.fold_panicking(fold, &body, translation),
        };
    }

    /// A fold as the target's impl: the raw fold (`body`), then one
    /// construction of the result.
    fn fold_panicking(
        &self,
        fold: &Fold,
        body: &Body,
        translation: Translation,
    ) -> TokenStream {
        let ty = &self.ctx.ty;
        let iterator = generated("__I");
        let (name, method) = (&fold.name, &fold.method);
        let borrow = fold.borrow();
        // By value the trait's parameter is its default, `Self`.
        let items = fold.lifetime.map(|_| quote! { <#borrow #ty> });
        let raw = &body.tokens;
        let result =
            self.result_constructed(body.fails, translation, quote! { __raw });
        let mut stream = TokenStream::new();
        self.append_trait_with(
            false,
            &fold.parameters(),
            &[],
            quote! { ::core::iter::#name #items },
            quote! {
                #[inline(always)]
                fn #method<#iterator>(__iter: #iterator) -> Self
                where
                    #iterator: ::core::iter::Iterator<Item = #borrow Self>,
                {
                    let __raw = #raw;
                    return #result;
                }
            },
            &mut stream,
        );
        return stream;
    }

    /// A fold as an impl of the `Result` that passes `failure` on: every
    /// step goes through `constructor`, and so does the fold of no items,
    /// the value of an empty iterator.
    fn fold_passing(
        &self,
        fold: &Fold,
        failure: &TokenStream,
        constructor: &Path,
    ) -> TokenStream {
        let ty = &self.ctx.ty;
        let el = &self.el;
        let iterator = generated("__I");
        let (name, method) = (&fold.name, &fold.method);
        let borrow = fold.borrow();
        let (impl_generics, where_clause) =
            self.target.impl_header(&fold.parameters(), &[]);
        // `Self` is the `Result` here: the constructor is the carrier's,
        // which names the target without it.
        let item = fold.item();
        let empty = self.compute(OpRef::Fold {
            spec: fold.spec,
            items: &quote! { __empty },
        });
        let step = self.compute(OpRef::FoldStep {
            spec: fold.spec,
            item: &item,
        });
        let (empty, step) = (empty.tokens, step.tokens);
        return quote! {
            impl #impl_generics ::core::iter::#name<#borrow #ty>
                for ::core::result::Result<#ty, #failure>
            #where_clause {
                #[inline(always)]
                fn #method<#iterator>(__iter: #iterator) -> Self
                where
                    #iterator: ::core::iter::Iterator<Item = #borrow #ty>,
                {
                    let mut __iter = __iter;
                    let mut __folded = match __iter.next() {
                        ::core::option::Option::Some(__it @ _) => #item,
                        ::core::option::Option::None => {
                            let __empty = ::core::iter::empty::<#el>();
                            return #constructor(
                                ::core::option::Option::Some(#empty),
                            );
                        }
                    };
                    for __it in __iter {
                        let __value = #step;
                        __folded = #constructor(
                            ::core::option::Option::Some(__value),
                        )?;
                    }
                    return ::core::result::Result::Ok(__folded);
                }
            }
        };
    }
}
