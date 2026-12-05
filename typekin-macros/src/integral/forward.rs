use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use syn::{
    Path,
    parse_quote,
};

use crate::domain::float::MathProvider;
use crate::integral::cfg::{
    IntegralFlag,
    Kind,
    Translation,
    translate,
};
use crate::integral::compute::{
    Body,
    OpRef,
};
use crate::integral::maker::Maker;
use crate::rt::rows::ROW_TRAITS;
use crate::zz_forward::{
    Arg,
    CORE_INT,
    CheckedForm,
    CoreFwd,
    FwdKonst,
    Gate,
    Panics,
    Plain,
    Recv,
    Ret,
    RetEl,
    Sign,
    Table,
    When,
};
use crate::zz_lib::{
    Check,
    Failure,
    FnAttrs,
    Form,
    Forward,
    Konst,
    Konsts,
    Named as _,
    OnInvalid,
    Output,
};
use crate::zz_values::{
    FnName,
    Num,
};

/// The forward tables, each with the flag that generates its rows.
const FORWARDS: [(IntegralFlag, Table); 4] = [
    (IntegralFlag::CoreInt, Table::CoreInt),
    (IntegralFlag::CoreAscii, Table::CoreAscii),
    (IntegralFlag::CoreFloat, Table::CoreFloat),
    (IntegralFlag::FloatMath, Table::FloatMath),
];

/// Where a generated function is written: an inherent function, or under
/// `rt` the override of a runtime trait's default method, whose impl
/// decides its visibility and constness.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Site {
    Inherent,
    Trait,
}

impl Site {
    /// The function's `pub`, `const` (`konst`), and `#[must_use]`: a
    /// trait method has none of its own.
    pub(crate) fn decorations(
        self,
        konst: Option<TokenStream>,
        must_use: Option<TokenStream>,
    ) -> (
        Option<TokenStream>,
        Option<TokenStream>,
        Option<TokenStream>,
    ) {
        return match self {
            Self::Inherent => (Some(quote! { pub }), konst, must_use),
            Self::Trait => (None, None, None),
        };
    }
}

impl Maker {
    /// The inherent items the `core` forwards rely on: the validating
    /// result helpers.
    pub(crate) fn forward_items(&self) -> TokenStream {
        let mut stream = self.make_result_helpers();
        stream.extend(self.make_option_helpers());
        return stream;
    }

    /// The constness of the `core_int` or `core_float` forwards (by kind)
    /// and of their result helpers.
    pub(crate) fn core_konst(&self) -> Option<TokenStream> {
        let family = match self.ctx.cfg.kind {
            Kind::Int => Konsts::CoreInt,
            Kind::Float => Konsts::CoreFloat,
        };
        return Konst::konst(self.ctx.cfg.konst_for(&[
            family,
            Konsts::Value,
        ]));
    }

    /// `core_int` items that are not functions: `BITS`, which the runtime's
    /// `CoreInt` holds under `rt`.
    pub(crate) fn make_core_int(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if !cfg.flags.has(IntegralFlag::CoreInt)
            || cfg.rt_forwards(Table::CoreInt)
        {
            return TokenStream::new();
        }
        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        let el = &self.el;

        return quote! {
            impl #impl_generics #ty #where_clause {
                /// The number of bits in the wrapped primitive integer.
                pub const BITS: u32 = #el::BITS;
            }
        };
    }

    /// The `CORE_INT` row for `name`, when this wrapper has the function.
    pub(crate) fn core_forward(
        &self,
        name: FnName,
    ) -> Option<&'static CoreFwd> {
        return CoreFwd::of(CORE_INT, name)
            .filter(|it| self.core_fwd_exists(it.when));
    }

    /// `core_int` is on, `name`'s row applies to this wrapper and has a
    /// form, and no `without = fn_{name}` removes it.
    pub(crate) fn forward_generated(
        &self,
        name: FnName,
    ) -> bool {
        let flag = IntegralFlag::CoreInt;
        return self.ctx.cfg.flags.has(flag)
            && self.core_forward(name).is_some_and(|row| {
                let body = self.compute(OpRef::Forward { row, flag });
                return self.core_fwd_form(row, body.fails).is_some();
            })
            && !self.ctx.cfg.removals.removes(name);
    }

    /// Whether the primitive has `function`: always, unless a `CORE_INT`
    /// row of that name does not apply to this wrapper (`checked_isqrt` is
    /// signed only).
    pub(crate) fn has_primitive(
        &self,
        function: FnName,
    ) -> bool {
        return CoreFwd::of(CORE_INT, function)
            .is_none_or(|row| self.core_fwd_exists(row.when));
    }

    /// The row's sign and gate hold for this wrapper.
    fn core_fwd_exists(
        &self,
        when: When,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        let gate = match when.gate {
            Gate::Always => true,
            Gate::NightlyKonst => matches!(cfg.wide.konst, Konst::Nightly),
            Gate::Std => cfg.math == MathProvider::Std,
            Gate::Unordered => !cfg.flags.has(IntegralFlag::Ord),
        };
        return self.sign_holds(when.sign) && gate;
    }

    /// The raw type has `sign`.
    fn sign_holds(
        &self,
        sign: Sign,
    ) -> bool {
        return match sign {
            Sign::Any => true,
            Sign::Signed => self.repr().is_signed(),
            Sign::Unsigned => !self.repr().is_signed(),
        };
    }

    /// What a forward does with a body that `fails`; `None` where it is
    /// not generated. A function never changes its signature, so a
    /// forward's output is fixed: one that would have to report a failure
    /// is left out, be that an invalid `Self` or a raw result the
    /// primitive function would panic for. An `Option` reports it as
    /// `None`.
    fn core_fwd_form(
        &self,
        row: &CoreFwd,
        fails: bool,
    ) -> Option<Translation> {
        return match row.ret {
            Ret::Opt => Some(Translation::Pass),
            Ret::Raw(_) | Ret::Wrap | Ret::Pair(..) => {
                translate(fails, self.ctx.cfg.wide.panic_at, true)
            }
        };
    }

    /// One forward, named `name`, from a row of `flag`'s table: the
    /// signature and the attributes around `core_fwd_body`. A forward is an
    /// inherent function that returns a value. It can panic where the
    /// primitive function does (the row's `panics`), and one that builds
    /// `Self` also as its form does.
    fn core_fwd_tokens(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
        name: &Ident,
        translation: Translation,
        body: &Body,
        site: Site,
    ) -> TokenStream {
        let receiver = match row.recv {
            Recv::Value => Some(quote! { self }),
            Recv::Ref => Some(quote! { &self }),
            Recv::Assoc => None,
        };
        let declared = row.args.iter().map(|it| self.core_fwd_parameter(*it));
        let parameters = receiver.into_iter().chain(declared);
        let output = match row.ret {
            Ret::Raw(ty) => self.core_plain(ty),
            Ret::Wrap => quote! { Self },
            Ret::Opt => quote! { ::core::option::Option<Self> },
            Ret::Pair(first, second) => {
                let types = [
                    first,
                    second,
                ]
                .map(|it| match it {
                    RetEl::Wrap(_) => quote! { Self },
                    RetEl::Bool(_) => quote! { bool },
                });
                quote! { (#(#types),*) }
            }
        };
        let konst = self.fwd_konst(row);
        let panics = match row.ret {
            Ret::Raw(_) => body.panics,
            Ret::Wrap | Ret::Opt | Ret::Pair(..) => {
                self.form_panics(body.panics, body.fails, translation)
            }
        };
        // An iterator is `#[must_use]` itself.
        let returned = match row.ret {
            Ret::Raw(Plain::AsciiEscape) => Output::MustUseType,
            _ => Output::Value,
        };
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(panics, returned);
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        let (doc, body) = self.core_fwd_body(row, flag, translation, body);

        return quote! {
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(#(#parameters),*) -> #output {
                #body
            }
        };
    }

    /// A forward's `const`: by its row.
    fn fwd_konst(
        &self,
        row: &CoreFwd,
    ) -> Option<TokenStream> {
        return match row.konst {
            FwdKonst::Always => Some(quote! { const }),
            FwdKonst::Setting => self.core_konst(),
            FwdKonst::Never => None,
        };
    }

    /// A parameter's declaration.
    fn core_fwd_parameter(
        &self,
        arg: Arg,
    ) -> TokenStream {
        return match arg {
            Arg::Wrapped(name) => {
                let name = format_ident!("{}", name);
                quote! { #name: Self }
            }
            Arg::Ref(name) => {
                let name = format_ident!("{}", name);
                quote! { #name: &Self }
            }
            Arg::Plain(name, ty) => {
                let name = format_ident!("{}", name);
                let ty = self.core_plain(ty);
                quote! { #name: #ty }
            }
        };
    }

    /// The argument a forward passes on for a parameter.
    fn core_fwd_passed(
        &self,
        arg: Arg,
    ) -> TokenStream {
        let get_raw = &self.ctx.get_raw;
        return match arg {
            Arg::Wrapped(name) => {
                let name = format_ident!("{}", name);
                quote! { #get_raw(#name) }
            }
            Arg::Ref(name) => {
                let name = format_ident!("{}", name);
                quote! { &#get_raw(*#name) }
            }
            Arg::Plain(name, _) => {
                let name = format_ident!("{}", name);
                quote! { #name }
            }
        };
    }

    /// A type a forward passes through.
    fn core_plain(
        &self,
        ty: Plain,
    ) -> TokenStream {
        let el = &self.el;
        return match ty {
            Plain::Bool => quote! { bool },
            Plain::U32 => quote! { u32 },
            Plain::I32 => quote! { i32 },
            Plain::OptionU32 => quote! { ::core::option::Option<u32> },
            Plain::Bytes => quote! { [u8; ::core::mem::size_of::<#el>()] },
            Plain::Unsigned => {
                let unsigned = match self.num {
                    Num::Float(it) => format_ident!("u{}", it.bits()),
                    Num::Int(it) if it.is_signed() => {
                        format_ident!("{}", it.unsigned().name())
                    }
                    Num::Int(_) => el.clone(),
                };
                quote! { #unsigned }
            }
            Plain::Signed => {
                let signed = format_ident!("{}", self.repr().signed().name());
                quote! { #signed }
            }
            Plain::Category => quote! { ::core::num::FpCategory },
            Plain::Ordering => quote! { ::core::cmp::Ordering },
            Plain::AsciiEscape => quote! { ::core::ascii::EscapeDefault },
        };
    }

    /// The call of the primitive function of the row's name. `float_math`
    /// follows the `math` provider: `std` has inherent methods, `nightly`
    /// the free functions of `::core::fNN::math`.
    pub(crate) fn core_fwd_call(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
    ) -> TokenStream {
        return self.core_fwd_call_of(row, flag, row.name);
    }

    /// `core_fwd_call` of the primitive function `function`, with the
    /// row's receiver and arguments: the row's own, or its checked twin.
    pub(crate) fn core_fwd_call_of(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
        function: FnName,
    ) -> TokenStream {
        let el = &self.el;
        let get_raw = &self.ctx.get_raw;
        let name = format_ident!("{}", function.name());
        let passed = row.args.iter().map(|it| self.core_fwd_passed(*it));
        if flag == IntegralFlag::FloatMath {
            match self.ctx.cfg.math {
                MathProvider::Std => {}
                MathProvider::Nightly => {
                    return quote! {
                        ::core::#el::math::#name(#get_raw(self) #(, #passed)*)
                    };
                }
                MathProvider::Core => {
                    unreachable!("float_math is rejected without a provider")
                }
            }
        }
        return match row.recv {
            Recv::Value => quote! { #get_raw(self).#name(#(#passed),*) },
            Recv::Ref => quote! { #get_raw(*self).#name(#(#passed),*) },
            Recv::Assoc => quote! { #el::#name(#(#passed),*) },
        };
    }

    /// A row's result needs no validation: by its closure proof, or by
    /// the domain's shape where validation that it may skip is configured
    /// (a domain and the generated `_or_panic`).
    pub(crate) fn core_fwd_closed(
        &self,
        row: &CoreFwd,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        let proven = row.proof.is_some_and(|(op, policy)| {
            return self.proven(op, row.rhs(), policy);
        });
        return proven
            || row.structural.is_some_and(|it| {
                return cfg.validation.has_validation()
                    && cfg.flags.has(IntegralFlag::FnOrPanic)
                    && it.closed(self.proof_validation());
            });
    }

    /// The constructor of an `Option` result: `_make`, whose `None`
    /// reports an invalid value. A result that cannot fail skips validation
    /// through `_make_proven` where the type has `_proven`.
    pub(crate) fn option_constructor(
        &self,
        fails: bool,
    ) -> Path {
        return match !fails && self.proofs_available() {
            true => parse_quote! { Self::_make_proven },
            false => parse_quote! { Self::_make },
        };
    }

    /// A forward's doc line and its body: the primitive call `body`
    /// computes, and the construction `translation` asks for of each
    /// validated `Self` in its result.
    fn core_fwd_body(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
        translation: Translation,
        body: &Body,
    ) -> (TokenStream, TokenStream) {
        if let Some(decided) = self.decided_query(row) {
            return decided;
        }
        let call = &body.tokens;
        // The doc line belongs to the rows closure proofs cover, where
        // validation exists and the result cannot fail it.
        let doc = self.proof_doc(
            row.proof.is_some()
                && self.ctx.cfg.validation.has_validation()
                && !body.fails,
            || self.core_fwd_closed(row),
        );
        let constructed = |value: TokenStream| {
            return self.result_constructed(body.fails, translation, value);
        };
        // A validated `Self` has two spellings: a structural row and the
        // `core_float` methods bind the raw result to `it` first, the
        // other rows pass the call to the constructor.
        let binds = row.structural.is_some()
            || (flag == IntegralFlag::CoreFloat && row.recv != Recv::Assoc);
        let tokens = match row.ret {
            Ret::Raw(_) => quote! { return #call; },
            Ret::Wrap if binds => {
                let result = constructed(quote! { it });
                quote! {
                    let it = #call;
                    return #result;
                }
            }
            Ret::Wrap => {
                let result = constructed(quote! { #call });
                quote! { return #result; }
            }
            Ret::Opt => {
                let constructor = self.option_constructor(body.fails);
                quote! {
                    return match #call {
                        ::core::option::Option::Some(value) => {
                            #constructor(value)
                        }
                        ::core::option::Option::None => {
                            ::core::option::Option::None
                        }
                    };
                }
            }
            Ret::Pair(first, second) => {
                let (names, results): (Vec<_>, Vec<_>) = [
                    first,
                    second,
                ]
                .into_iter()
                .map(|it| match it {
                    RetEl::Wrap(name) => {
                        let name = format_ident!("{}", name);
                        (quote! { #name }, constructed(quote! { #name }))
                    }
                    RetEl::Bool(name) => {
                        let name = format_ident!("{}", name);
                        (quote! { #name }, quote! { #name })
                    }
                })
                .unzip();
                quote! {
                    let (#(#names),*) = #call;
                    return (#(#results),*);
                }
            }
        };
        return (doc, tokens);
    }

    /// The forwarded `core` functions that `without = fn_{name}` keeps, in
    /// table order: each row that applies to this wrapper and has a form,
    /// with its generated checked form; then the operators' checked forms.
    pub(crate) fn make_forwards(&self) -> syn::Result<TokenStream> {
        let mut forwards = Vec::new();
        for (flag, table) in FORWARDS {
            let cfg = &self.ctx.cfg;
            if !cfg.flags.has(flag) || cfg.rt_forwards(table) {
                continue;
            }
            let rows = table.rows().iter();
            let rows = rows.filter(|it| self.core_fwd_exists(it.when));
            for it in rows {
                let body = self.compute(OpRef::Forward { row: it, flag });
                if let Some(translation) = self.core_fwd_form(it, body.fails) {
                    forwards.push(Forward::new(
                        it.name,
                        &self.ctx.names,
                        |name| {
                            return self.core_fwd_tokens(
                                it,
                                flag,
                                name,
                                translation,
                                &body,
                                Site::Inherent,
                            );
                        },
                    ));
                }
                if self.has_checked_forward(it) {
                    forwards.push(Forward::new_in(
                        Form::Checked,
                        it.name,
                        &self.ctx.names,
                        |name| {
                            return self.checked_fwd_tokens(
                                it,
                                flag,
                                name,
                                Site::Inherent,
                            );
                        },
                    ));
                }
            }
        }
        forwards.extend(self.operator_checked_forms());
        let kept = self.ctx.cfg.removals.keep(forwards)?;
        if kept.is_empty() {
            return Ok(kept);
        }

        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        return Ok(quote! {
            impl #impl_generics #ty #where_clause {
                #kept
            }
        });
    }

    /// Under `rt`, the forward tables it moves (`Cfg::rt_forwards`) as
    /// impls of the runtime's wrapper traits (`CoreInt`, …), one per row
    /// trait of the raw type. Their default methods validate every `Self`
    /// result; a row closed over the domain overrides its method and its
    /// checked form with the inline bodies, which skip validation.
    pub(crate) fn make_rt_forwards(&self) -> TokenStream {
        let Some(rt) = self.ctx.cfg.rt()
        else {
            return TokenStream::new();
        };
        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Rt]);
        let mut stream = TokenStream::new();
        for (flag, table) in FORWARDS {
            if !self.ctx.cfg.rt_forwards(table) {
                continue;
            }
            let traits = ROW_TRAITS.iter().filter(|it| {
                return it.table == table
                    && self.core_fwd_exists(When {
                        sign: it.sign,
                        gate: it.gate,
                    });
            });
            for it in traits {
                let overrides = it
                    .rows(false)
                    .map(|row| self.rt_overrides(row, flag))
                    .collect();
                stream.extend(self.impl_trait(
                    is_konst && it.konst,
                    rt.item(it.wrapper.name),
                    overrides,
                ));
            }
        }
        return stream;
    }

    /// The overrides of `row`'s method and its checked form: where
    /// validation exists and the row is closed over the domain, and a float
    /// query the domain decides (`decided_query`), which returns its answer.
    fn rt_overrides(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
    ) -> TokenStream {
        let closed = self.ctx.cfg.validation.has_validation()
            && self.core_fwd_closed(row);
        if !closed && self.decided_query(row).is_none() {
            return TokenStream::new();
        }
        let body = self.compute(OpRef::Forward { row, flag });
        let Some(translation) = self.core_fwd_form(row, body.fails)
        else {
            return TokenStream::new();
        };
        let name = format_ident!("{}", row.name.name());
        let mut stream = self.core_fwd_tokens(
            row,
            flag,
            &name,
            translation,
            &body,
            Site::Trait,
        );
        if closed && row.checked == CheckedForm::Generated {
            let name = format_ident!("checked_{}", row.name.name());
            stream.extend(self.checked_fwd_tokens(
                row,
                flag,
                &name,
                Site::Trait,
            ));
        }
        return stream;
    }

    /// Whether `row` gets a generated `checked_{name}`: where its form can
    /// fail before proofs (an invalid result, or a panicking primitive
    /// function), or `checked_all` asks for one.
    fn has_checked_forward(
        &self,
        row: &CoreFwd,
    ) -> bool {
        let can_fail = self.ctx.cfg.validation.has_validation()
            || row.panics != Panics::Never;
        return row.checked == CheckedForm::Generated
            && (can_fail || self.ctx.cfg.flags.has(IntegralFlag::CheckedAll));
    }

    /// The generated `checked_{name}` of a forward, named `name`: the
    /// call, `None` where the primitive function would panic, validated
    /// into an `Option`. Its parameters and constness are the forward's.
    fn checked_fwd_tokens(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
        name: &Ident,
        site: Site,
    ) -> TokenStream {
        let body = self.compute(OpRef::CheckedForward { row, flag });
        let receiver = match row.recv {
            Recv::Value => quote! { self },
            Recv::Ref => quote! { &self },
            Recv::Assoc => unreachable!("a constructor has no checked form"),
        };
        let declared = row.args.iter().map(|it| self.core_fwd_parameter(*it));
        let konst = self.fwd_konst(row);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        let doc = self.proof_doc(
            row.proof.is_some()
                && self.ctx.cfg.validation.has_validation()
                && !body.fails,
            || self.core_fwd_closed(row),
        );
        let constructor = self.option_constructor(body.fails);
        let value = &body.tokens;
        return quote! {
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(
                #receiver,
                #(#declared),*
            ) -> ::core::option::Option<Self> {
                return match #value {
                    ::core::option::Option::Some(value) => {
                        #constructor(value)
                    }
                    ::core::option::Option::None => {
                        ::core::option::Option::None
                    }
                };
            }
        };
    }

    /// `_result_or_panic` validates an operation's raw result for the
    /// forwards, `Sum` and `Product`. Its output is fixed, so it only
    /// exists where an invalid value may panic: operations that report
    /// failure call none of those.
    fn make_result_helpers(&self) -> TokenStream {
        let flags = &self.ctx.cfg.flags;
        let used = FORWARDS
            .into_iter()
            .filter(|(_, table)| !self.ctx.cfg.rt_forwards(*table))
            .map(|(flag, _)| flag)
            .chain([
                IntegralFlag::Sum,
                IntegralFlag::Product,
            ])
            .any(|it| flags.has(it));
        if !used || self.fixed_form().is_none() {
            return TokenStream::new();
        }
        let el = &self.el;
        let konst = self.core_konst();
        let body = self.construction(
            quote! { value },
            Check::Validate,
            OnInvalid::Panic(self.message(Failure::Result)),
        );

        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.validation_panics(), Output::Value);
        return quote! {
            #must_use
            #[inline(always)]
            #track_caller
            pub(self) #konst fn _result_or_panic(value: #el) -> Self {
                #body
            }
        };
    }

    /// `_make` validates a raw value into an `Option`, for the checked
    /// forms; `_make_proven` builds a proven result. `_make` is `const`
    /// where the forwards are, or where a const item consumes the helpers
    /// (`helper_konst`).
    fn make_option_helpers(&self) -> TokenStream {
        let el = &self.el;
        let konst = Konst::konst(
            self.core_konst().is_some() || self.ctx.cfg.helper_konst(),
        );
        let body = self.construction(
            quote! { value },
            Check::Validate,
            OnInvalid::None,
        );

        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        let mut stream = quote! {
            #must_use
            #[inline(always)]
            #track_caller
            pub(self) #konst fn _make(
                value: #el,
            ) -> ::core::option::Option<Self> {
                #body
            }
        };
        if self.proofs_available() {
            stream.extend(quote! {
                #must_use
                #[inline(always)]
                #track_caller
                pub(self) const fn _make_proven(
                    value: #el,
                ) -> ::core::option::Option<Self> {
                    return ::core::option::Option::Some(
                        Self::_proven(value),
                    );
                }
            });
        }
        return stream;
    }
}
