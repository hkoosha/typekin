//! Gives a type the methods of its primitive, such as `count_ones`, `midpoint`
//! and `wrapping_add`. In the code, such a method is called a forward.
//!
//! Each one gets the raw value, calls the method of the primitive, and checks
//! the result if it is a value of the type. The tables of methods are in
//! `zmachinery::forward`.

use std::fmt::Display;

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use syn::{
    Path,
    parse_quote,
};

use crate::domain::float::MathProvider;
use crate::typ::integral::cfg::{
    Kind,
    Translation,
    translate,
};
use crate::typ::integral::compute::{
    Body,
    OpRef,
    Placement,
};
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::typ::integral::maker::Maker;
use crate::zmachinery::facet::rows::{
    CORE_ALIASES,
    CoreOps,
    CoreSlot,
    core_slots,
};
use crate::zmachinery::forward::{
    Arg,
    CheckedForm,
    CoreFwd,
    FwdKonst,
    Gate,
    INT_TABLES,
    Panics,
    Plain,
    Recv,
    Ret,
    RetEl,
    Sign,
    Table,
    When,
};
use crate::zmachinery::lib::{
    Check,
    Failure,
    FnAttrs,
    Form,
    Konst,
    Konsts,
    Named as _,
    OnInvalid,
    Output,
};
use crate::zmachinery::quote::{
    binding,
    quote,
    quote_into,
};
use crate::zmachinery::values::FnName;

/// The tables of methods, in the order they are written. Each one has a flag
/// that turns it on, such as `core_math`.
const FORWARDS: [Table; 10] = [
    Table::CoreBits,
    Table::CoreBytes,
    Table::CoreMath,
    Table::CoreWrapping,
    Table::CoreSaturating,
    Table::CoreOverflowing,
    Table::CoreStrict,
    Table::CoreAscii,
    Table::CoreFloat,
    Table::FloatMath,
];

/// Where a method is written: on the type itself, or in an impl of a facet
/// trait.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Site {
    Inherent,
    Trait,
}

impl Site {
    /// The `pub`, `const` and `#[must_use]` of a method. In a trait impl it
    /// can't have them.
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

/// Which of the private helper functions are used. Only those are written.
#[derive(Default)]
pub(crate) struct OptionHelpers {
    /// `result_or_panic`: `None` if it is not used, otherwise whether it must
    /// be `const`.
    result: Option<bool>,
    /// The same for `make`.
    make: Option<bool>,
    /// Whether `make_proven` is used.
    proven: bool,
}

/// The code written so far, and the helper functions it uses.
pub(crate) struct CheckedItems<'a> {
    pub(crate) tokens: TokenStream,
    pub(crate) helpers: &'a mut OptionHelpers,
}

impl OptionHelpers {
    /// Starts a new piece of code.
    pub(crate) fn section(&mut self) -> CheckedItems<'_> {
        return CheckedItems {
            tokens: TokenStream::new(),
            helpers: self,
        };
    }
}

impl Maker {
    /// Whether these methods are `const`.
    fn core_konst(&self) -> bool {
        let family = match self.ctx.cfg.kind {
            Kind::Int => Konsts::CoreInt,
            Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat => {
                Konsts::CoreFloat
            }
        };
        return self.ctx.cfg.konst_for(&[
            family,
            Konsts::Value,
        ]);
    }

    /// `BITS`: the number of bits of the primitive.
    pub(crate) fn make_core_bits(&self) -> TokenStream {
        if !self.ctx.cfg.inherent_bits() {
            return TokenStream::new();
        }
        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        let el = &self.el;

        return quote! {
            impl #impl_generics #ty #where_clause {
                pub const BITS: ::core::primitive::u32 = #el::BITS;
            }
        };
    }

    /// The table row of an integer method, and the flag that turns it on.
    /// `None` if the type can't have the method.
    pub(crate) fn core_forward(
        &self,
        name: FnName,
    ) -> Option<(IntegralFlag, &'static CoreFwd)> {
        return FORWARDS
            .into_iter()
            .filter(|table| INT_TABLES.contains(table))
            .find_map(|table| {
                let flag = IntegralFlag::of_table(table);
                return CoreFwd::of(table.rows(), name).map(|row| (flag, row));
            })
            .filter(|(_, it)| self.core_fwd_exists(it.when));
    }

    /// Whether the type has the method `name`.
    pub(crate) fn forward_generated(
        &self,
        name: FnName,
    ) -> bool {
        return self.core_forward(name).is_some_and(|(flag, row)| {
            if !self.ctx.cfg.flags.has(flag) {
                return false;
            }
            let body = self.compute(OpRef::Forward { row, flag });
            return self.core_fwd_form(row, body.fails).is_some();
        });
    }

    /// Whether a method makes sense for this type. Some are only for signed or
    /// unsigned integers, and some float methods need the standard library.
    fn core_fwd_exists(
        &self,
        when: When,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        let gate = match when.gate {
            Gate::Always => true,
            Gate::Std => cfg.math == MathProvider::Std,
            Gate::Unordered => !cfg.flags.has(IntegralFlag::Ord),
        };
        return self.sign_holds(when.sign) && gate;
    }

    /// Whether the primitive has this sign.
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

    /// What a method does if its result is not valid. `None` if the type can't
    /// have the method: under `checked` nothing may panic, but a method keeps
    /// the return type that it has on the primitive. If it returns an `Option`
    /// anyway, an invalid result is `None`.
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

    /// Writes one method.
    fn core_fwd_tokens(
        &self,
        row: &CoreFwd,
        translation: Translation,
        body: &Body,
        site: Site,
        out: &mut CheckedItems<'_>,
    ) {
        let name = match site {
            Site::Inherent => self.ctx.names.get(IntegralName::from(row.name)),
            Site::Trait => format_ident!("{}", row.name.name()),
        };
        let receiver = row.recv.receiver();
        let declared = self.core_fwd_parameters(row);
        let parameters = receiver.into_iter().chain(declared);
        let output = row.ret.output(|it| it.concrete(self.el));
        let konst = Konst::konst(self.fwd_konst(row));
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
        let (doc, body) =
            self.core_fwd_body(row, translation, body, out.helpers);

        quote_into! { &mut out.tokens =>
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(#(#parameters),*) -> #output {
                #body
            }
        }
    }

    /// Whether a method is `const`. Some methods of the primitive are only
    /// `const` on newer compilers, or never.
    fn fwd_konst(
        &self,
        row: &CoreFwd,
    ) -> bool {
        return match row.konst {
            FwdKonst::Always => true,
            FwdKonst::Setting => self.core_konst(),
            FwdKonst::Requires(group) => {
                self.core_konst() && self.ctx.cfg.konst_for(&[group])
            }
            FwdKonst::Never => false,
        };
    }

    /// The parameters after `self`.
    fn core_fwd_parameters(
        &self,
        row: &CoreFwd,
    ) -> impl Iterator<Item = TokenStream> {
        let params = row.params(|it| it.concrete(self.el));
        return params.into_iter().map(|(name, ty)| {
            let name = local(name);
            return quote! { #name: #ty };
        });
    }

    /// What is passed to the primitive for a parameter. If it is a value of the
    /// type, that is its raw value.
    fn core_fwd_passed(
        &self,
        arg: Arg,
    ) -> TokenStream {
        let raw_fn = &self.ctx.raw_fn;
        return match arg {
            Arg::Wrapped(name) => {
                let name = local(name);
                quote! { #raw_fn(#name) }
            }
            Arg::Ref(name) => {
                let name = local(name);
                quote! { &#raw_fn(*#name) }
            }
            Arg::Plain(name, _) => {
                let name = local(name);
                quote! { #name }
            }
        };
    }

    /// The call of the primitive's method. The methods of `float_math`, such as
    /// `sin`, are in the standard library, or in `core` on nightly.
    pub(crate) fn core_fwd_call(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
    ) -> TokenStream {
        let el = &self.el;
        let raw_fn = &self.ctx.raw_fn;
        let name = format_ident!("{}", row.name.name());
        let passed = row.args.iter().map(|it| self.core_fwd_passed(*it));
        if flag == IntegralFlag::FloatMath {
            match self.ctx.cfg.math {
                MathProvider::Std => {}
                MathProvider::Nightly => {
                    // `::core::fNN::math`, the module of the primitive's
                    // name.
                    let module = format_ident!("{}", self.el.name());
                    return quote! {
                        ::core::#module::math::#name(#raw_fn(self) #(, #passed)*)
                    };
                }
                MathProvider::Core => {
                    unreachable!("float_math is rejected without a provider")
                }
            }
        }
        return match row.recv {
            Recv::Value => quote! { #raw_fn(self).#name(#(#passed),*) },
            Recv::Ref => quote! { #raw_fn(*self).#name(#(#passed),*) },
            Recv::Assoc => quote! { #el::#name(#(#passed),*) },
        };
    }

    /// Whether the result of a method is always valid, so that it needs no
    /// check. Either a proof shows it, or the shape of the domain does: if the
    /// domain is symmetric, `abs` is always valid.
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
                    && cfg.owns_value()
                    && it.closed(&cfg.validation);
            });
    }

    /// The function that makes an `Option` from a result: `make` checks it, and
    /// `make_proven` doesn't need to.
    pub(crate) fn option_constructor(
        &self,
        fails: bool,
        konst: bool,
        helpers: &mut OptionHelpers,
    ) -> Path {
        let items = &self.ctx.items;
        return match !fails && self.closure_proofs() {
            true => {
                helpers.proven = true;
                parse_quote! { #items::make_proven }
            }
            false => {
                *helpers.make.get_or_insert(false) |= konst;
                parse_quote! { #items::make }
            }
        };
    }

    /// The body of a method, and its doc line.
    fn core_fwd_body(
        &self,
        row: &CoreFwd,
        translation: Translation,
        body: &Body,
        helpers: &mut OptionHelpers,
    ) -> (TokenStream, TokenStream) {
        if let Some(decided) = self.decided_query(row) {
            return decided;
        }
        let call = &body.tokens;
        if matches!(row.ret, Ret::Wrap | Ret::Pair(..))
            && (body.fails || !self.ctx.cfg.validation.has_validation())
        {
            *helpers.result.get_or_insert(false) |= self.fwd_konst(row);
        }
        let doc = self.forward_proof_doc(row, body.fails);
        let constructed = |value: TokenStream| {
            return self.result_constructed(body.fails, translation, value);
        };
        let tokens = match row.ret {
            Ret::Raw(_) => quote! { return #call; },
            Ret::Wrap => {
                let result = constructed(quote! { #call });
                quote! { return #result; }
            }
            Ret::Opt => {
                let constructor = self.option_constructor(
                    body.fails,
                    self.fwd_konst(row),
                    helpers,
                );
                let result = map_some(call, &quote! { #constructor(__value) });
                quote! { return #result; }
            }
            Ret::Pair(first, second) => {
                let (names, results): (Vec<_>, Vec<_>) = [
                    first,
                    second,
                ]
                .into_iter()
                .map(|it| match it {
                    RetEl::Wrap(name) => {
                        let name = local(name);
                        (quote! { #name }, constructed(quote! { #name }))
                    }
                    RetEl::Bool(name) => {
                        let name = local(name);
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

    /// The doc line that says that a result is always valid.
    fn forward_proof_doc(
        &self,
        row: &CoreFwd,
        fails: bool,
    ) -> TokenStream {
        return self.proof_doc(
            row.proof.is_some()
                && self.ctx.cfg.validation.has_validation()
                && !fails,
        );
    }

    /// Writes all methods from the tables, and the checked variants of the
    /// operators, such as `checked_add`.
    pub(crate) fn make_forwards(
        &self,
        helpers: &mut OptionHelpers,
        impls: &mut TokenStream,
    ) -> TokenStream {
        let mut forwards = helpers.section();
        for table in FORWARDS {
            let flag = IntegralFlag::of_table(table);
            let cfg = &self.ctx.cfg;
            if !cfg.flags.has(flag) {
                continue;
            }
            let rows = table.rows().iter();
            let rows = rows.filter(|it| self.core_fwd_exists(it.when));
            for it in rows {
                if self.forward_placement(table, it, Site::Inherent)
                    != Placement::Inline
                {
                    continue;
                }
                let body = self.compute(OpRef::Forward { row: it, flag });
                if let Some(translation) = self.core_fwd_form(it, body.fails) {
                    self.core_fwd_tokens(
                        it,
                        translation,
                        &body,
                        Site::Inherent,
                        &mut forwards,
                    );
                }
                if self.has_checked_forward(it) {
                    self.checked_fwd_tokens(
                        it,
                        flag,
                        Site::Inherent,
                        &mut forwards,
                    );
                }
            }
        }
        self.operator_checked_forms(&mut forwards, impls);
        let forwards = forwards.tokens;
        if forwards.is_empty() {
            return forwards;
        }

        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        return quote! {
            impl #impl_generics #ty #where_clause {
                #forwards
            }
        };
    }

    /// Turns on the methods that come from the facet crate. If a method can be
    /// better for this type, such as because it needs no check, the type gets
    /// its own impl of that trait.
    pub(crate) fn make_facet_forwards(
        &self,
        helpers: &mut OptionHelpers,
    ) -> TokenStream {
        let Some(facet) = self.ctx.cfg.facet.as_ref()
        else {
            return TokenStream::new();
        };
        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Facet]);
        let mut stream = TokenStream::new();
        let mut ops = CoreOps::default();
        let map = self.ctx.cfg.flags.has(IntegralFlag::Map);
        for (enabled, slot) in ops.0.iter_mut().zip(core_slots()) {
            let (konst, overrides) = match slot {
                CoreSlot::TryMap => {
                    *enabled = map;
                    continue;
                }
                CoreSlot::Map => {
                    *enabled = map && self.facet_map();
                    continue;
                }
                CoreSlot::TryIntoPrim => {
                    if !self.ctx.cfg.facet_conversions() {
                        continue;
                    }
                    (is_konst, self.facet_conversion_overrides())
                }
                CoreSlot::Forward(it, type_trait) => {
                    let Some(flag) =
                        self.ctx.cfg.facet_forwards(type_trait.table)
                    else {
                        continue;
                    };
                    if !self.core_fwd_exists(When {
                        sign: it.sign,
                        gate: it.gate,
                    }) {
                        continue;
                    }
                    let mut overrides = helpers.section();
                    for row in it.rows_of(type_trait.table) {
                        let placement = self.forward_placement(
                            type_trait.table,
                            row,
                            Site::Trait,
                        );
                        if placement == Placement::FacetOverride {
                            self.facet_overrides(row, flag, &mut overrides);
                        }
                    }
                    (is_konst && it.konst, overrides.tokens)
                }
            };
            *enabled = overrides.is_empty();
            if !*enabled {
                self.append_trait(
                    konst,
                    facet.item(slot.name()),
                    overrides,
                    &mut stream,
                );
            }
        }
        if ops != CoreOps::default() {
            let selection = match CORE_ALIASES.iter().find(|(_, it)| *it == ops)
            {
                Some((name, _)) => facet.item(name),
                None => {
                    let core = facet.item("CoreOps");
                    let flags = ops.0;
                    quote! { #core<#(#flags),*> }
                }
            };
            self.append_trait(
                false,
                facet.item("TypekinCore"),
                quote! { type Operations = #selection; },
                &mut stream,
            );
        }
        return stream;
    }

    /// Where a method is. On the type itself if the facet crate doesn't have
    /// it, or if it would not be `const` there. In the facet trait, the type
    /// uses its own code if the result needs no check, or if the answer is
    /// already known.
    pub(crate) fn forward_placement(
        &self,
        table: Table,
        row: &CoreFwd,
        site: Site,
    ) -> Placement {
        let cfg = &self.ctx.cfg;
        if site == Site::Inherent {
            if cfg.facet_forwards(table).is_none() {
                return Placement::Inline;
            }
            if self.fwd_konst(row) && !(cfg.const_facet() && row.const_trait())
            {
                return Placement::Inline;
            }
        }
        else if self.forward_closed(row) || self.decided_query(row).is_some()
        {
            return Placement::FacetOverride;
        }
        return Placement::FacetDefault;
    }

    /// Whether the type has a domain and the result of the method is always
    /// valid.
    fn forward_closed(
        &self,
        row: &CoreFwd,
    ) -> bool {
        return self.ctx.cfg.validation.has_validation()
            && self.core_fwd_closed(row);
    }

    /// The type's own code for a method of a facet trait, and for its checked
    /// variant.
    fn facet_overrides(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
        out: &mut CheckedItems<'_>,
    ) {
        let closed = self.forward_closed(row);
        let body = self.compute(OpRef::Forward { row, flag });
        let Some(translation) = self.core_fwd_form(row, body.fails)
        else {
            return;
        };
        self.core_fwd_tokens(row, translation, &body, Site::Trait, out);
        if closed && row.checked == CheckedForm::Generated {
            self.checked_fwd_tokens(row, flag, Site::Trait, out);
        }
    }

    /// Whether a method also gets a checked variant, such as
    /// `checked_midpoint`: if it can fail, or if you asked for all of them with
    /// `checked_all`.
    fn has_checked_forward(
        &self,
        row: &CoreFwd,
    ) -> bool {
        let can_fail = self.ctx.cfg.validation.has_validation()
            || row.panics != Panics::Never;
        return row.checked == CheckedForm::Generated
            && (can_fail || self.ctx.cfg.flags.has(IntegralFlag::CheckedAll));
    }

    /// Writes the checked variant of a method. It returns `None` if the result
    /// is not valid, or if the primitive would panic.
    fn checked_fwd_tokens(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
        site: Site,
        out: &mut CheckedItems<'_>,
    ) {
        let name = match site {
            Site::Inherent => self
                .ctx
                .names
                .get(IntegralName::from((Form::Checked, row.name))),
            Site::Trait => format_ident!("checked_{}", row.name.name()),
        };
        let body = self.compute(OpRef::CheckedForward { row, flag });
        let Some(receiver) = row.recv.receiver()
        else {
            unreachable!("a constructor has no checked form");
        };
        let declared = self.core_fwd_parameters(row);
        let is_konst = self.fwd_konst(row);
        let konst = Konst::konst(is_konst);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        let doc = self.forward_proof_doc(row, body.fails);
        let constructor =
            self.option_constructor(body.fails, is_konst, out.helpers);
        let result = map_some(&body.tokens, &quote! { #constructor(__value) });
        quote_into! { &mut out.tokens =>
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(
                #receiver,
                #(#declared),*
            ) -> ::core::option::Option<Self> {
                return #result;
            }
        }
    }

    /// `result_or_panic`: makes a value from a result and panics if it is not
    /// valid. Also used by `Sum` and `Product`.
    fn make_result_helpers(
        &self,
        forwards: Option<bool>,
    ) -> TokenStream {
        let flags = &self.ctx.cfg.flags;
        let used = forwards.is_some()
            || flags.has(IntegralFlag::Sum)
            || flags.has(IntegralFlag::Product);
        if !used || (self.fixed_form().is_none() && self.validation_panics()) {
            return TokenStream::new();
        }
        let el = &self.el;
        let konst = Konst::konst(forwards.unwrap_or(false));
        let body = self.construction(
            quote! { __value },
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
            pub(self) #konst fn result_or_panic(__value: #el) -> Self {
                #body
            }
        };
    }

    /// The private helper functions that are used: `result_or_panic`, `make`
    /// and `make_proven`.
    pub(crate) fn forward_items(
        &self,
        helpers: OptionHelpers,
    ) -> TokenStream {
        let mut stream = self.make_result_helpers(helpers.result);
        if helpers.make.is_none() && !helpers.proven {
            return stream;
        }
        let el = &self.el;
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        if let Some(is_konst) = helpers.make {
            let konst = Konst::konst(is_konst);
            let body = self.construction(
                quote! { __value },
                Check::Validate,
                OnInvalid::None,
            );
            quote_into! { &mut stream =>
                #must_use
                #[inline(always)]
                #track_caller
                pub(self) #konst fn make(
                    __value: #el,
                ) -> ::core::option::Option<Self> {
                    #body
                }
            }
        }
        if helpers.proven {
            let (items, proven) =
                (&self.ctx.items, self.ctx.names.get(IntegralName::ProvenFn));
            quote_into! { &mut stream =>
                #must_use
                #[inline(always)]
                #track_caller
                pub(self) const fn make_proven(
                    __value: #el,
                ) -> ::core::option::Option<Self> {
                    return ::core::option::Option::Some(
                        #items::#proven(__value),
                    );
                }
            }
        }
        return stream;
    }
}

/// The name of a variable in the generated code.
fn local(name: impl Display) -> Ident {
    return binding(&format!("__{name}"));
}

/// Applies `found` to the value in `option`. `found` is code that uses `value`.
pub(crate) fn map_some(
    option: &TokenStream,
    found: &TokenStream,
) -> TokenStream {
    return quote! {
        match #option {
            ::core::option::Option::Some(__value @ _) => #found,
            ::core::option::Option::None => ::core::option::Option::None,
        }
    };
}
