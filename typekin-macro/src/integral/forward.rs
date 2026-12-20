use proc_macro2::TokenStream;
use quote::format_ident;
use syn::{
    Path,
    parse_quote,
};

use crate::domain::float::MathProvider;
use crate::integral::cfg::{
    Kind,
    Translation,
    translate,
};
use crate::integral::compute::{
    Body,
    OpRef,
    Placement,
};
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::maker::Maker;
use crate::integral::proof::Proving;
use crate::zmachinery::facet::rows::{
    CORE_ALIASES,
    CoreOps,
    CoreSlot,
    core_slots,
};
use crate::zmachinery::zz_forward::{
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
use crate::zmachinery::zz_lib::{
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
use crate::zmachinery::zz_quote::{
    binding,
    quote,
    quote_into,
};
use crate::zmachinery::zz_values::FnName;

/// The forward tables in emission order; `IntegralFlag::of_table` names
/// the flag that generates each one's rows.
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

/// Where a generated function is written: an inherent function, or under
/// `external` the override of a facet trait's default method, whose impl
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

/// The result constructors referenced by the bodies emitted so far.
#[derive(Default)]
pub(crate) struct OptionHelpers {
    result: bool,
    make: bool,
    proven: bool,
}

/// A section of emitted methods or impls, recording its helper calls as it
/// writes them. Facet defaults emit no body and record no calls.
pub(crate) struct CheckedItems<'a> {
    pub(crate) tokens: TokenStream,
    pub(crate) helpers: &'a mut OptionHelpers,
}

impl OptionHelpers {
    pub(crate) fn section(&mut self) -> CheckedItems<'_> {
        return CheckedItems {
            tokens: TokenStream::new(),
            helpers: self,
        };
    }
}

impl Maker {
    /// The constness of the integer or `core_float` forwards (by kind) and
    /// of their result helpers.
    fn core_konst(
        &self,
        validating: bool,
    ) -> bool {
        let family = match self.ctx.cfg.kind {
            Kind::Int => Konsts::CoreInt,
            Kind::Float => Konsts::CoreFloat,
        };
        let groups = [
            family,
            Konsts::Value,
        ];
        return if validating {
            self.ctx.cfg.konst_validating(&groups)
        }
        else {
            self.ctx.cfg.konst_for(&groups)
        };
    }

    /// `BITS`, inherent wherever `core_bits` keeps its const reads.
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

    /// The integer forward row for `name` with the flag of its group, when
    /// this wrapper has the function.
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

    /// `name`'s group flag is on, and its row applies to this wrapper and
    /// has a form.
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

    /// The row's sign and gate hold for this wrapper.
    fn core_fwd_exists(
        &self,
        when: When,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        let gate = match when.gate {
            Gate::Always => true,
            Gate::Nightly => cfg.flags.has(IntegralFlag::Nightly),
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

    /// One forward from a row of `flag`'s table: the
    /// signature and the attributes around `core_fwd_body`. A forward is an
    /// inherent function that returns a value. It can panic where the
    /// primitive function does (the row's `panics`), and one that builds
    /// `Self` also as its form does.
    fn core_fwd_tokens(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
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
        let output = row.ret.output(|it| it.concrete(self.num));
        let konst = Konst::konst(self.fwd_konst(row, body.fails));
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
            self.core_fwd_body(row, flag, translation, body, out.helpers);

        quote_into! { &mut out.tokens =>
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(#(#parameters),*) -> #output {
                #body
            }
        };
    }

    /// A forward's `const`: by its row, and for a result that may fail
    /// validation (`fails`) as a function calling the callbacks does.
    fn fwd_konst(
        &self,
        row: &CoreFwd,
        fails: bool,
    ) -> bool {
        return match row.konst {
            FwdKonst::Always => true,
            FwdKonst::Setting => self.core_konst(fails),
            FwdKonst::Never => false,
        };
    }

    /// The parameters' declarations after the receiver.
    fn core_fwd_parameters(
        &self,
        row: &CoreFwd,
    ) -> impl Iterator<Item = TokenStream> {
        let params = row.params(|it| it.concrete(self.num));
        return params.into_iter().map(|(name, ty)| {
            let name = binding(&format!("__{name}"));
            return quote! { #name: #ty };
        });
    }

    /// The argument a forward passes on for a parameter.
    fn core_fwd_passed(
        &self,
        arg: Arg,
    ) -> TokenStream {
        let raw_fn = &self.ctx.raw_fn;
        return match arg {
            Arg::Wrapped(name) => {
                let name = binding(&format!("__{name}"));
                quote! { #raw_fn(#name) }
            }
            Arg::Ref(name) => {
                let name = binding(&format!("__{name}"));
                quote! { &#raw_fn(*#name) }
            }
            Arg::Plain(name, _) => {
                let name = binding(&format!("__{name}"));
                quote! { #name }
            }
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

    /// A row's result needs no validation: by its closure proof, or by
    /// the domain's shape where validation that it may skip is configured
    /// (a domain and the generated `or_panic`) over a value field the
    /// wrapper owns (`Cfg::owns_value`).
    pub(crate) fn core_fwd_closed(
        &self,
        row: &CoreFwd,
        view: Proving,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        let proven = row.proof.is_some_and(|(op, policy)| {
            return self.proven(op, row.rhs(), policy, view);
        });
        return proven
            || row.structural.is_some_and(|it| {
                return cfg.validation.has_validation()
                    && cfg.owns_value()
                    && it.closed(self.proof_validation(view));
            });
    }

    /// The constructor of an `Option` result: the carrier's `make`, whose
    /// `None` reports an invalid value. A result that cannot fail skips
    /// validation through `make_proven` where the type has `proven`.
    pub(crate) fn option_constructor(
        &self,
        fails: bool,
        helpers: &mut OptionHelpers,
    ) -> Path {
        let items = &self.ctx.items;
        return match !fails && self.closure_proofs() {
            true => {
                helpers.proven = true;
                parse_quote! { #items::make_proven }
            }
            false => {
                helpers.make = true;
                parse_quote! { #items::make }
            }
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
        helpers: &mut OptionHelpers,
    ) -> (TokenStream, TokenStream) {
        if let Some(decided) = self.decided_query(row) {
            return decided;
        }
        let call = &body.tokens;
        if matches!(row.ret, Ret::Wrap | Ret::Pair(..))
            && (body.fails || !self.ctx.cfg.validation.has_validation())
        {
            helpers.result = true;
        }
        // The doc line belongs to the rows closure proofs cover, where
        // validation exists and the result cannot fail it.
        let doc = self.proof_doc(
            row.proof.is_some()
                && self.ctx.cfg.validation.has_validation()
                && !body.fails,
            |view| self.core_fwd_closed(row, view),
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
                let result = constructed(quote! { __it });
                quote! {
                    let __it = #call;
                    return #result;
                }
            }
            Ret::Wrap => {
                let result = constructed(quote! { #call });
                quote! { return #result; }
            }
            Ret::Opt => {
                let constructor = self.option_constructor(body.fails, helpers);
                quote! {
                    return match #call {
                        ::core::option::Option::Some(__value @ _) => {
                            #constructor(__value)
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
                        let name = binding(&format!("__{name}"));
                        (quote! { #name }, constructed(quote! { #name }))
                    }
                    RetEl::Bool(name) => {
                        let name = binding(&format!("__{name}"));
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

    /// The forwarded `core` functions of every group flag that is on, in
    /// table order: each row that applies to this wrapper and has a form,
    /// with its generated checked form; then the operators' checked forms.
    /// Runtime checked opt-ins go beside the other trait impls.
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
                        flag,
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

    /// Bundle the facet crate's default map, forward and conversion impls.
    /// A trait with even one proven override keeps its own impl instead.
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
                CoreSlot::Forward(it, wrapper) => {
                    let Some(flag) = self.ctx.cfg.facet_forwards(wrapper.table)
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
                    for row in it.rows_of(wrapper.table, false) {
                        let placement = self.forward_placement(
                            wrapper.table,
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

    /// An inherent forward and its checked twin stay inline if the group
    /// has no facet impl, the row requires `with = nightly`, or a move
    /// would cost constness. The facet trait still serves generic code:
    /// proofs and domain-decided float queries override its defaults.
    pub(crate) fn forward_placement(
        &self,
        table: Table,
        row: &CoreFwd,
        site: Site,
    ) -> Placement {
        let cfg = &self.ctx.cfg;
        if site == Site::Inherent {
            if cfg.facet_forwards(table).is_none()
                || matches!(row.when.gate, Gate::Nightly)
            {
                return Placement::Inline;
            }
            // Only `read` beside callbacks can distinguish a validating
            // body from a read. Avoid asking for a proof otherwise.
            if !cfg.const_facet()
                && (self.fwd_konst(row, true)
                    || (self.fwd_konst(row, false)
                        && !self.forward_fails(row, cfg.wide.panic_at)))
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

    /// Whether validation exists and `row` is closed over the accepted
    /// domain, so its result skips validation.
    fn forward_closed(
        &self,
        row: &CoreFwd,
    ) -> bool {
        return self.ctx.cfg.validation.has_validation()
            && self.core_fwd_closed(row, Proving::Accepted);
    }

    /// The overrides of `row`'s method, a `FacetOverride`
    /// (`forward_placement`), and of its checked form where the row is
    /// closed.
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
        self.core_fwd_tokens(row, flag, translation, &body, Site::Trait, out);
        if closed && row.checked == CheckedForm::Generated {
            self.checked_fwd_tokens(row, flag, Site::Trait, out);
        }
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

    /// The generated `checked_{name}` of a forward: the
    /// call, `None` where the primitive function would panic, validated
    /// into an `Option`. Its parameters and constness are the forward's.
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
        let konst = Konst::konst(self.fwd_konst(row, body.fails));
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        let doc = self.proof_doc(
            row.proof.is_some()
                && self.ctx.cfg.validation.has_validation()
                && !body.fails,
            |view| self.core_fwd_closed(row, view),
        );
        let constructor = self.option_constructor(body.fails, out.helpers);
        let value = &body.tokens;
        quote_into! { &mut out.tokens =>
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(
                #receiver,
                #(#declared),*
            ) -> ::core::option::Option<Self> {
                return match #value {
                    ::core::option::Option::Some(__value @ _) => {
                        #constructor(__value)
                    }
                    ::core::option::Option::None => {
                        ::core::option::Option::None
                    }
                };
            }
        };
    }

    /// `result_or_panic` validates an operation's raw result for the
    /// forwards, `Sum` and `Product`. Its output is fixed, so it only
    /// exists where an invalid value may panic, or where it cannot panic:
    /// an unvalidated type's forwards build through it under `checked` too.
    fn make_result_helpers(
        &self,
        forwards: bool,
    ) -> TokenStream {
        let flags = &self.ctx.cfg.flags;
        let used = forwards
            || flags.has(IntegralFlag::Sum)
            || flags.has(IntegralFlag::Product);
        if !used || (self.fixed_form().is_none() && self.validation_panics()) {
            return TokenStream::new();
        }
        let el = &self.el;
        let konst = Konst::konst(self.core_konst(true));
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

    /// The forwards' result helper, then the `Option` constructors their
    /// bodies and the checked operators call. `make` validates; it is
    /// `const` where its callers are. `make_proven` skips validation.
    pub(crate) fn forward_items(
        &self,
        helpers: OptionHelpers,
    ) -> TokenStream {
        let mut stream = self.make_result_helpers(helpers.result);
        if !helpers.make && !helpers.proven {
            return stream;
        }
        let el = &self.el;
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        if helpers.make {
            let konst = Konst::konst(
                self.core_konst(true) || self.ctx.cfg.helper_konst(),
            );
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
            };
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
            };
        }
        return stream;
    }
}
