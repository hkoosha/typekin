//! The parts of a float type that integers don't have, or that work
//! differently.
//!
//! - What the type publishes about its values, and the proofs for its friends.
//!   Unlike for integers, a value can also be lost by rounding: not every `u64`
//!   fits exactly into an `f64`.
//! - `make_clamped`, and methods whose answer is already known, such as
//!   `is_nan` if NaN is never valid.
//! - `Sum` and `Product`.
//! - `expand_float`, which the float entry points in `lib.rs` call.

use proc_macro2::{
    Ident,
    Literal,
    TokenStream,
};
use quote::format_ident;
use syn::ext::IdentExt as _;
use syn::parse::{
    ParseStream,
    Parser as _,
};
use syn::{
    GenericParam,
    ItemStruct,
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
    Cfg,
    Kind,
    Translation,
    UnsafeCode,
    translate,
};
use crate::typ::integral::compute::{
    Body,
    OpRef,
    fold_of_nothing,
};
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::typ::integral::friend_proofs::WithinProof;
use crate::typ::integral::items::CLAMPED_DOC;
use crate::typ::integral::maker::{
    Maker,
    ekran,
};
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
use crate::zmachinery::hide::expand_hideable;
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

/// Expands a float entry point, whose configuration `parse` reads.
pub(crate) fn expand_float(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    parse: fn(ParseStream) -> syn::Result<Cfg>,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        |attr| parse.parse2(attr),
        |attr, item: ItemStruct| ekran(Box::new(attr), item),
    );
}

/// `Sum` and `Product`: the flag, the operator, and the names of the trait and
/// its method.
const FOLDS: [(IntegralFlag, Op, &str, &str); 2] = [
    (IntegralFlag::Sum, Op::Add, "Sum", "sum"),
    (IntegralFlag::Product, Op::Mul, "Product", "product"),
];

/// One impl of `Sum` or `Product`.
struct Fold<'a> {
    /// `+` or `*`.
    spec: &'a OpSpec,
    /// `Sum` or `Product`.
    name: Ident,
    /// `sum` or `product`.
    method: Ident,
    /// The lifetime of the items, if they are references. `None` if they are
    /// values.
    lifetime: Option<&'a Lifetime>,
}

impl Fold<'_> {
    /// The code that reads one item.
    fn item(&self) -> TokenStream {
        return match self.lifetime {
            Some(_) => quote! { *__it },
            None => quote! { __it },
        };
    }

    /// The `&'item` in front of the item type, if they are references.
    fn borrow(&self) -> Option<TokenStream> {
        return self.lifetime.map(|it| quote! { &#it });
    }

    /// The lifetime as a generic parameter of the impl.
    fn parameters(&self) -> Vec<GenericParam> {
        return self
            .lifetime
            .map(|it| GenericParam::Lifetime(LifetimeParam::new(it.clone())))
            .into_iter()
            .collect();
    }
}

/// The float type, as `typekin-proof` names it.
fn proof_kind(float: F) -> FloatKind {
    return match float {
        F::F032 => FloatKind::F32,
        F::F064 => FloatKind::F64,
    };
}

/// Whether every value of a primitive is valid. A `usize` is checked for each
/// pointer width. If only some of them fail, this also returns the first one.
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
        let bits = int.bits_for_pointer_width(width);
        let raw = match int.is_signed() {
            true => IntDomain::<()>::of_signed(bits),
            false => IntDomain::<()>::of_unsigned(bits),
        };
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

/// The targets where a float type gets its own `<`, `<=`, `>` and `>=`, instead
/// of the default ones (ADR 0019). There, the default ones are slower: on
/// AArch64 they need 8 instructions instead of 3.
///
/// `test_partial_ord_asm.rs` fails as soon as the compiler gets better at this.
/// Then this can be removed.
pub(crate) fn explicit_float_order() -> TokenStream {
    return quote! { any(target_arch = "aarch64", target_arch = "arm") };
}

/// Float types that get their own error message.
pub(crate) const UNSUPPORTED_FLOATS: [&str; 2] = [
    "f16",
    "f128",
];

impl Maker {
    /// Compares two floats that are not NaN. `-0.0` and `0.0` are equal.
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

    /// The primitive.
    fn float(&self) -> F {
        let Num::Float(float) = self.el
        else {
            unreachable!("only a float type gets here");
        };
        return float;
    }

    /// The primitive, as `typekin-proof` names it.
    fn float_kind(&self) -> FloatKind {
        return proof_kind(self.float());
    }

    /// The same as code.
    fn float_kind_tokens(&self) -> TokenStream {
        let kind = Facet::proof(self.ctx.cfg.facet.as_ref(), "FloatKind");
        return match self.float_kind() {
            FloatKind::F32 => quote! { #kind::F32 },
            FloatKind::F64 => quote! { #kind::F64 },
        };
    }

    /// The values that the type can hold, as it publishes them.
    fn published_float_form(
        &self,
        form: &FloatForm,
    ) -> TokenStream {
        let ty = Facet::proof(self.ctx.cfg.facet.as_ref(), "FloatForm");
        let (constructor, set) = self.float_set_tokens(form);
        return quote! { #ty::#constructor(#set) };
    }

    /// The values that are valid for this type, as an argument for a proof.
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

    /// The ranges and the flags as code, and the name of the function that
    /// takes them.
    fn float_set_tokens(
        &self,
        form: &FloatForm,
    ) -> (TokenStream, TokenStream) {
        let interval =
            Facet::proof(self.ctx.cfg.facet.as_ref(), "FloatInterval");
        let kind = self.float_kind();
        let constructor = format_ident!("{}", self.el.name());
        let FloatForm { intervals, flags } = form;
        let intervals = intervals.iter().map(|it| {
            let end = |bits| self.float_value(kind.value(bits));
            let (lo, hi) = (end(it.lo), end(it.hi));
            return quote! { #interval::#constructor(#lo, #hi) };
        });
        let flags = self.float_flags_tokens(*flags);
        let set = quote! {
            &[#(#intervals),*], #flags
        };
        return (quote! { #constructor }, set);
    }

    /// The flags as code: whether NaN and the two zeros are included.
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

    /// The valid values as ranges. `None` without a domain. An error if the
    /// domain calls your own functions.
    pub(crate) fn float_form(&self) -> Result<Option<FloatForm>, String> {
        let validation = &self.ctx.cfg.validation;
        if !validation.callbacks.is_empty() {
            let why = Opaque::callbacks(&validation.callbacks);
            return Err(why.describe(&self.target.ident.unraw().to_string()));
        }
        return validation.float_domain().map(|it| it.form()).transpose();
    }

    /// Which of the special values can be stored, if `flags` are the valid
    /// ones. A `normalized_float` stores `-0.0` as `0.0`.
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

    /// What the type publishes about its values. If the field is not private,
    /// it could be anything. Even if there are no ranges, it may be known that
    /// NaN is never valid.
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

    /// The impl of `FloatKin`, which tells other types about the values of this
    /// one (ADR 0026).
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

    /// The beginning of an error message for a `Within` friend.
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

    /// Who proves a `Within` friend. For a primitive, that is done right here.
    /// If the domain calls your own functions, the compiler can try all values
    /// of a `u8` or `i8`.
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

    /// What a friend published. It can be an integer or a float, and the
    /// compiler finds out which.
    pub(crate) fn float_friend_domain(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let within =
            Facet::internal(self.ctx.cfg.facet.as_ref(), "float_within");
        let path = friend.source_path();
        return quote! { <#path as #within::Source<_>>::DOMAIN };
    }

    /// The start of a proof: what the friend published. It also checks that the
    /// friend's `raw` returns the primitive it claims. Otherwise a value could
    /// be rounded before anyone checks it.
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

    /// The proof that every value of a friend is valid, and that none is
    /// rounded.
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

    /// The proof that no value of a friend is rounded.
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

    /// Whether every value of a friend is valid, and its type promises that
    /// what it published is right.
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

    /// The proof for a domain that calls your own functions: the compiler tries
    /// every value of an 8-bit friend.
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
    /// The smallest and the largest valid number, or why they are not known.
    pub(crate) fn float_bounds(&self) -> Result<DomainConsts, String> {
        let (least, greatest) = match self.ctx.cfg.validation.float_domain() {
            Some(domain) => domain.extremes()?,
            None => (f64::NEG_INFINITY, f64::INFINITY),
        };
        return Ok(DomainConsts::new(
            [Some((least, greatest)); Width::COUNT],
            |value| self.construct_self(self.float_value(value)),
        ));
    }

    /// A float as it is written in code. The largest number and infinity are
    /// written by their name.
    fn float_value(
        &self,
        value: f64,
    ) -> TokenStream {
        let el = &self.el;
        let float = self.float();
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
                // `Literal::f64_unsuffixed` would write all zeros of a small
                // number such as 5e-324.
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

    /// `make_clamped` for a float. `None` if the domain is not a single range,
    /// or if nothing may panic: NaN has no nearest value, so it panics.
    pub(crate) fn float_make_clamped(&self) -> Option<TokenStream> {
        let validation = &self.ctx.cfg.validation;
        if self.fixed_form().is_none() || !validation.callbacks.is_empty() {
            return None;
        }
        let (least, greatest) = validation.float_domain()?.interval()?;
        let below = (least != f64::NEG_INFINITY).then(|| {
            let least = self.float_value(least);
            quote! {
                if __raw < #least {
                    #least
                }
                else
            }
        });
        let above = (greatest != f64::INFINITY).then(|| {
            let greatest = self.float_value(greatest);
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
        return Some(quote! {
            #[doc = #CLAMPED_DOC]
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

    /// The answer of a method such as `is_nan`, if it is the same for every
    /// valid value. The method then just returns it.
    pub(crate) fn decided_query(
        &self,
        row: &CoreFwd,
    ) -> Option<(TokenStream, TokenStream)> {
        // If the field is not private, other code could store any value.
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

    /// `{:e}` and `{:E}`.
    pub(crate) fn make_fmt_exp(&self) -> TokenStream {
        return self.make_fmt_traits(&[
            (IntegralFlag::FmtExpLower, "LowerExp"),
            (IntegralFlag::FmtExpUpper, "UpperExp"),
        ]);
    }

    /// `Sum` and `Product`, for values and for references.
    pub(crate) fn make_iterator_folds(&self) -> TokenStream {
        // `'item`, unless the type already uses that name.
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

    /// One impl of `Sum` or `Product`. It has no `#[track_caller]`: the standard
    /// library calls it, so a panic would point there and not to your code.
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
        let translation = translate(body.fails, panic_at, false)
            .expect("the output of a fold is free");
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

    /// The impl for a type that may panic. It adds up the raw numbers, and only
    /// checks the result.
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
        // For values, this is the default of the trait, so it can be left out.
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

    /// The impl under `checked`. It is for `Result`, so that `sum()` can return
    /// an error, and it checks after each step.
    fn fold_passing(
        &self,
        fold: &Fold,
        failure: &TokenStream,
        constructor: &Path,
    ) -> TokenStream {
        let ty = &self.ctx.ty;
        let iterator = generated("__I");
        let (name, method) = (&fold.name, &fold.method);
        let borrow = fold.borrow();
        let (impl_generics, where_clause) =
            self.target.impl_header(&fold.parameters(), &[]);
        // `Self` is the `Result` here, so the constructor is called by its full
        // name.
        let item = fold.item();
        let empty = fold_of_nothing(fold.spec);
        let step = self
            .compute(OpRef::FoldStep {
                spec: fold.spec,
                item: &item,
            })
            .tokens;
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
