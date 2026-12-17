use proc_macro2::{
    Ident,
    Literal,
    TokenStream,
};
use quote::format_ident;
use syn::{
    GenericParam,
    Lifetime,
    LifetimeParam,
    Path,
};

use crate::domain::within::Opaque;
use crate::integral::cfg::{
    Translation,
    translate,
};
use crate::integral::compute::{
    Body,
    OpRef,
};
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::maker::Maker;
use crate::zmachinery::rt::base::DomainConsts;
use crate::zmachinery::zz_forward::{
    CoreFwd,
    InDomain,
};
use crate::zmachinery::zz_lib::{
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
};
use crate::zmachinery::zz_quote::{
    generated,
    lifetime,
    quote,
};
use crate::zmachinery::zz_values::{
    F,
    FnName,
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
    /// The wrapper value of the item `it`.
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

impl Maker {
    /// A float type's `MIN` and `MAX`, the least and the greatest valid
    /// number (the infinities without a domain), built without validation;
    /// or why they are not found at expansion.
    pub(crate) fn float_bounds(&self) -> Result<DomainConsts, String> {
        let Num::Float(float) = self.num
        else {
            unreachable!("float bounds are a float's");
        };
        let (least, greatest) = match self.ctx.cfg.validation.float_domain() {
            Some(domain) => domain.extremes()?,
            None => (f64::NEG_INFINITY, f64::INFINITY),
        };
        return Ok(DomainConsts::new(
            self.written_domain(),
            [Some((least, greatest)); Width::COUNT],
            |value| self.construct_self(self.float_value(value, float)),
        ));
    }

    /// `value`, a `float` value widened to `f64` exactly: the infinities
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
                let literal = match float {
                    F::F032 => Literal::f32_unsuffixed(it as f32),
                    F::F064 => Literal::f64_unsuffixed(it),
                };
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
        let Num::Float(float) = self.num
        else {
            unreachable!("float clamping is a float's");
        };
        if self.fixed_form().is_none() {
            return Err(
                "panics on NaN, which the `checked` profile leaves out"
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
        // Only a value field the wrapper owns keeps every live value valid.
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
