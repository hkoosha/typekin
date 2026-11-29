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
use syn::{
    GenericParam,
    Lifetime,
    LifetimeParam,
    Path,
};

use crate::integral::Maker;
use crate::integral_cfg::{
    IntegralFlag,
    IntegralName,
    Translation,
    translate,
};
use crate::integral_compute::{
    Body,
    OpRef,
};
use crate::zz_domain_within::Opaque;
use crate::zz_forward::{
    CoreFwd,
    InDomain,
};
use crate::zz_lib::{
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    Named as _,
    OnInvalid,
    Output,
};
use crate::zz_values::{
    F,
    Num,
    Op,
    OpSpec,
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
            Some(_) => quote! { *it },
            None => quote! { it },
        };
    }

    /// What stands before the type of an item taken by reference.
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

const CORE_FLOAT_CONSTS: &[(&str, &str)] = &[
    ("RADIX", "u32"),
    ("MANTISSA_DIGITS", "u32"),
    ("DIGITS", "u32"),
    ("MIN_EXP", "i32"),
    ("MAX_EXP", "i32"),
    ("MIN_10_EXP", "i32"),
    ("MAX_10_EXP", "i32"),
];

impl Maker {
    /// `core_float` items that are not functions: the float's constants.
    pub(crate) fn make_core_float(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::CoreFloat) {
            return TokenStream::new();
        }

        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        let el = &self.el;
        let consts = CORE_FLOAT_CONSTS.iter().map(|(name, raw)| {
            let name = format_ident!("{}", name);
            let raw = format_ident!("{}", raw);
            return quote! {
                pub const #name: #raw = #el::#name;
            };
        });

        return quote! {
            impl #impl_generics #ty #where_clause {
                #(#consts)*
            }
        };
    }

    /// A float type's `MIN` and `MAX`, the least and the greatest valid
    /// number, built without validation; or why they are not found at
    /// expansion.
    pub(crate) fn float_bounds(&self) -> Result<TokenStream, String> {
        let Num::Float(float) = self.num
        else {
            unreachable!("float bounds are a float's");
        };
        let domain = self.ctx.cfg.validation.float_domain();
        let (least, greatest) =
            domain.expect("a float domain is resolved").extremes()?;
        let min = self.ctx.names.get(IntegralName::MinConst);
        let max = self.ctx.names.get(IntegralName::MaxConst);
        let least = self.construct_self(self.float_value(least, float));
        let greatest = self.construct_self(self.float_value(greatest, float));
        return Ok(quote! {
            /// The smallest valid value.
            pub const #min: Self = #least;
            /// The largest valid value.
            pub const #max: Self = #greatest;
        });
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
                quote! { ::core::primitive::#el::INFINITY }
            }
            it if it == max => quote! { ::core::primitive::#el::MAX },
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
    /// panic, so a `panic_at` below `anything` leaves it out; or what it
    /// lacks.
    pub(crate) fn float_make_clamped(&self) -> Result<TokenStream, String> {
        let Num::Float(float) = self.num
        else {
            unreachable!("float clamping is a float's");
        };
        if self.fixed_form().is_none() {
            return Err(format!(
                "panics on NaN, which panic_at = {} leaves out",
                self.ctx.cfg.wide.panic_at.name(),
            ));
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
                if raw < #least {
                    #least
                }
                else
            }
        });
        let above = (greatest != f64::INFINITY).then(|| {
            let greatest = self.float_value(greatest, float);
            quote! {
                if raw > #greatest {
                    #greatest
                }
                else
            }
        });
        let construct = self.construction(
            quote! { raw },
            Check::Guarded(Some(quote! { raw.is_nan() })),
            OnInvalid::Panic(self.message(Failure::Value)),
        );
        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::MakeClampedFn);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(true, Output::Value);
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
        let doc = format!(
            " `raw` clamped into the domain `{}`: `raw` itself where it is \
            valid, else the nearer end.",
            validation.domain_text(),
        );
        return Ok(quote! {
            #[doc = #doc]
            #[doc = ""]
            #[doc = " Cannot fail validation for a number: the domain is one interval (decided by typekin at expansion)."]
            #[doc = ""]
            #[doc = " # Panics"]
            #[doc = ""]
            #[doc = " On NaN, which has no nearest valid value, as `of` does."]
            #must_use
            #[inline(always)]
            #track_caller
            pub #konst fn #name(raw: #el) -> Self {
                let raw = #below #above {
                    raw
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
        // Only a private field keeps every live value valid.
        if row.lens != InDomain::Predicate || self.ctx.cfg.visible_value {
            return None;
        }
        let validation = &self.ctx.cfg.validation;
        let answer = validation.float_domain()?.query(row.name)?;
        let doc = format!(
            " Always `{answer}`: every value in the domain `{}` answers \
            alike (decided by typekin at expansion).",
            validation.domain_text(),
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
        let lifetime = Lifetime::new("'__typekin_item", Span::call_site());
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
    fn fold_impl(
        &self,
        fold: &Fold,
    ) -> TokenStream {
        let get_raw = &self.ctx.get_raw;
        let item = fold.item();
        let items = quote! { iter.map(|it| #get_raw(#item)) };
        let body = self.compute(OpRef::Fold {
            method: &fold.method,
            items: &items,
        });
        let panic_at = self.ctx.cfg.wide.panic_at;
        let Some(translation) = translate(body.fails, panic_at, false)
        else {
            return TokenStream::new();
        };
        let FnAttrs { track_caller, .. } = FnAttrs::of(
            self.form_panics(body.panics, body.fails, translation),
            Output::Unmarked,
        );
        return match self.passed_failure(body.fails, translation) {
            Some(failure) => {
                let constructor = self
                    .result_constructor(body.fails, translation)
                    .expect("a failure is passed on by its constructor");
                self.fold_passing(fold, failure, &constructor, &track_caller)
            }
            None => {
                self.fold_panicking(fold, &body, translation, &track_caller)
            }
        };
    }

    /// A fold as the target's impl: the raw fold of `core`'s float
    /// implementation (`body`), then one construction of the result.
    fn fold_panicking(
        &self,
        fold: &Fold,
        body: &Body,
        translation: Translation,
        track_caller: &Option<TokenStream>,
    ) -> TokenStream {
        let ty = &self.ctx.ty;
        let iterator = self.target.fresh_ident("I");
        let (name, method) = (&fold.name, &fold.method);
        let borrow = fold.borrow();
        // By value the trait's parameter is its default, `Self`.
        let items = fold.lifetime.map(|_| quote! { <#borrow #ty> });
        let raw = &body.tokens;
        let result =
            self.result_constructed(body.fails, translation, quote! { raw });
        return self.impl_trait_with(
            false,
            &fold.parameters(),
            &[],
            quote! { ::core::iter::#name #items },
            quote! {
                #[inline(always)]
                #track_caller
                fn #method<#iterator>(iter: #iterator) -> Self
                where
                    #iterator: ::core::iter::Iterator<Item = #borrow Self>,
                {
                    let raw = #raw;
                    return #result;
                }
            },
        );
    }

    /// A fold as an impl of the `Result` that passes `failure` on: every
    /// step goes through `constructor`, and so does `core`'s fold of no
    /// items, the value of an empty iterator.
    fn fold_passing(
        &self,
        fold: &Fold,
        failure: &TokenStream,
        constructor: &Path,
        track_caller: &Option<TokenStream>,
    ) -> TokenStream {
        let ty = &self.ctx.ty;
        let el = &self.el;
        let iterator = self.target.fresh_ident("I");
        let (name, method) = (&fold.name, &fold.method);
        let borrow = fold.borrow();
        let (impl_generics, where_clause) =
            self.target.impl_header(&fold.parameters(), &[]);
        // `Self` is the `Result` here: the constructor is the target's.
        let constructor = constructor.segments.iter().skip(1);
        let constructor = quote! { <#ty>::#(#constructor)::* };
        let item = fold.item();
        let empty = self.compute(OpRef::Fold {
            method,
            items: &quote! { empty },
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
                #track_caller
                fn #method<#iterator>(iter: #iterator) -> Self
                where
                    #iterator: ::core::iter::Iterator<Item = #borrow #ty>,
                {
                    let mut iter = iter;
                    let mut folded = match iter.next() {
                        ::core::option::Option::Some(it) => #item,
                        ::core::option::Option::None => {
                            let empty = ::core::iter::empty::<#el>();
                            return #constructor(
                                ::core::option::Option::Some(#empty),
                            );
                        }
                    };
                    for it in iter {
                        let value = #step;
                        folded = #constructor(
                            ::core::option::Option::Some(value),
                        )?;
                    }
                    return ::core::result::Result::Ok(folded);
                }
            }
        };
    }
}
