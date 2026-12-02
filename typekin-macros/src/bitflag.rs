use std::collections::{
    BTreeMap,
    BTreeSet,
};

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    ToTokens as _,
    format_ident,
    quote,
};
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
    Parser,
};
use syn::spanned::Spanned;
use syn::{
    Fields,
    ItemEnum,
    Visibility,
    bracketed,
    parse_quote,
};

use crate::integral_cfg::{
    Enforcement,
    IntegralFlag,
    IntegralName,
    UnsafeCode,
};
use crate::zz_flags::{
    Flag,
    FlagGrammar,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zz_friend::{
    BITFLAG_ROOT,
    Capability,
    Friend,
    Protocol,
    ProtocolCapability,
    ProtocolFriend,
    TryMakeWith,
    upsert_friend,
};
use crate::zz_hide::{
    Envelope,
    HideCfg,
    HideIn,
};
use crate::zz_lib::{
    Failure,
    FnAttrs,
    Key,
    Konst,
    KonstFamily,
    Konsts,
    Messages,
    NUMERIC_LINTS,
    Named as _,
    Output,
    derive_attr,
    lint_scope,
    reject_generics,
    repr_transparent,
    unit_error,
};
use crate::zz_lit::LitMacro;
use crate::zz_methods_bitflag::{
    self,
    BitOps,
    FlagSite,
    IterKind,
};
use crate::zz_names::{
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zz_rt::Rt;
use crate::zz_runner::{
    self,
    MkErr,
    MySpanned,
    ToCollection,
};
use crate::zz_values::{
    N,
    OPS,
    Op,
    OpKind,
    OpSpec,
};
use crate::{
    integral,
    integral_cfg,
    marker_tree,
    zz_lib as zz,
};

/// The whole bitflag expansion: the enum first, then its generated code.
pub(crate) fn ekran(
    attr: Box<Cfg>,
    mut item: ItemEnum,
) -> syn::Result<TokenStream> {
    let attributes = derive_attributes(&attr);

    let attrs = &item.attrs;
    let span = item.span();
    let item_repr = zz::find_repr_n(attrs, &span)?;
    let repr = resolve_repr(attr.repr, item_repr, span)?;
    let repr_attr = attr.repr.map(|it| {
        let it = format_ident!("{}", it.name());
        quote! { #[repr(#it)] }
    });
    let ty = item.ident.clone();
    let items = item.variants.iter().map(|it| it.ident.clone()).vec();

    reject_generics(&item.generics, "bitflag does not support generic enums")?;
    reject_non_unit_variants(&item)?;

    let outer = item.vis.clone();
    let mut envelope = Envelope::new(&attr.hide_in, &item, &item.vis);
    envelope.prepare(&mut item, attr.tree.as_ref())?;

    let makes_value = attr.bit.has(BitFlag::MakeValue);
    let rt = attr.bit.has(BitFlag::Rt);
    let mut maker = Maker::new(ty, repr, attr, items);
    // Under `rt`, `FlagSet::Flag` names the enum in the value type's impl,
    // so the value type is no more visible than the enum; otherwise it is
    // declared `pub` (`ekran_vl`).
    let exported = match rt {
        true => {
            maker.value_vis = envelope.beside();
            outer
        }
        false => syn::parse_quote! { pub },
    };
    let value = maker.vl.clone();
    let lit = lit_macro(&maker, envelope.declared(), makes_value)?;
    if makes_value {
        envelope.export(exported.clone(), value.clone());
    }
    let lit_items = lit.as_ref().map(|lit| {
        let guard = lit.guard(quote! {}, &value, quote! {});
        let definition = envelope.lit_definition(lit);
        quote! { #definition #guard }
    });
    let (stream, error_names) = maker.ekran()?;
    for name in error_names {
        envelope.export(exported.clone(), name);
    }

    return Ok(envelope.finish(
        quote! { #attributes #repr_attr },
        item,
        quote! { #stream #lit_items },
    ));
}

/// The enum's derives; `Clone` and the comparisons follow `konst`.
fn derive_attributes(cfg: &Cfg) -> TokenStream {
    let derive_clone = cfg
        .bit
        .has(BitFlag::Clone)
        .then(|| cfg.konst.derive(quote! { ::core::clone::Clone }));
    let derive_comparison = cfg.konst.derive(quote! {
        ::core::cmp::Eq,
        ::core::cmp::PartialEq,
        ::core::cmp::Ord,
        ::core::cmp::PartialOrd
    });
    let derive_copy = cfg
        .bit
        .has(BitFlag::Copy)
        .then(|| derive_attr(quote! { ::core::marker::Copy }));
    let derive_hash = cfg
        .bit
        .has(BitFlag::Hash)
        .then(|| derive_attr(quote! { ::core::hash::Hash }));
    let derive_debug = cfg
        .bit
        .has(BitFlag::Debug)
        .then(|| derive_attr(quote! { ::core::fmt::Debug }));

    return quote! {
        #derive_clone
        #derive_comparison
        #derive_copy
        #derive_hash
        #derive_debug
    };
}

/// Bitflag variants carry no data.
fn reject_non_unit_variants(item: &ItemEnum) -> syn::Result<()> {
    if let Some(bad) = item
        .variants
        .iter()
        .find(|it| !matches!(it.fields, Fields::Unit))
    {
        return bad.fail("only unit variants are supported");
    }

    return Ok(());
}

/// The value type's literal macro, if generated; requesting it without a
/// generated value type fails.
fn lit_macro(
    maker: &Maker,
    declared: &Visibility,
    makes_value: bool,
) -> syn::Result<Option<LitMacro>> {
    let int = &maker.cfg.int;
    return match makes_value && maker.cfg.bit.has(BitFlag::ImplValue) {
        true if int.lit_macro()? => Ok(Some(LitMacro::new(
            &maker.vl,
            &syn::Generics::default(),
            declared,
            int.lit_name.as_ref(),
            int.lit_path.as_ref(),
            maker.messages.head(Failure::Literal),
        )?)),
        true => Ok(None),
        false => match int.lit_requested() {
            Some(span) => {
                span.fail("the literal macro needs the generated value type")
            }
            None => Ok(None),
        },
    };
}

pub(crate) fn resolve_repr(
    attr_repr: Option<N>,
    item_repr: Option<N>,
    span: impl Spanned,
) -> syn::Result<N> {
    if attr_repr.is_some() && item_repr.is_some() {
        return span
            .fail("repr cannot be specified on both bitflag and the enum");
    }

    return match attr_repr.or(item_repr) {
        Some(repr) => Ok(repr),
        None => span.fail(
            "bitflag requires `repr = <numeric type>` or \
             `#[repr(<numeric type>)]` on the enum",
        ),
    };
}

/// Value text impls that bitflag emits itself; the nested integral never
/// does.
struct ValueText {
    /// `Display for #vl`: integral `display` or bitflag `display`.
    display: bool,
    /// `FromStr` for the enum and the value type: integral `from_str`.
    from_str: bool,
}

/// `const`, or nothing, for each group of generated items.
struct FlagKonst {
    /// `[Value, Bit]`: the value type's and the enum's methods.
    value: Option<TokenStream>,
    /// `[Not, Bit]`: `Not` for the value type and the enum.
    not: Option<TokenStream>,
    /// `[Conversion]`: `from_name`.
    conversion: Option<TokenStream>,
    /// `[Iterator]`: the iterators and the methods returning them.
    iterator: Option<TokenStream>,
}

impl FlagKonst {
    fn new(int: &integral_cfg::Cfg) -> Self {
        let konst = |flags: &[Konsts]| Konst::konst(int.konst_for(flags));
        return Self {
            value: konst(&[
                Konsts::Value,
                Konsts::Bit,
            ]),
            not: konst(&[
                Konsts::Not,
                Konsts::Bit,
            ]),
            conversion: konst(&[Konsts::Conversion]),
            iterator: konst(&[Konsts::Iterator]),
        };
    }
}

pub(crate) struct Maker {
    repr: N,
    el: Ident,
    ty: Ident,
    vl: Ident,
    cfg: Box<Cfg>,
    items: Vec<Ident>,
    names: ResolvedNames<BitflagName>,
    /// The root friend protocol's seal (`FlagSeal`).
    seal: Ident,
    /// The seal's conversion (`conv_{snake}`).
    fn_conv: Ident,
    /// The value type's raw accessor: `get_raw`, else `#vl::raw`.
    raw: TokenStream,
    /// The unsigned type of the repr's width, for hexadecimal bits.
    unsigned: Ident,
    konst: FlagKonst,
    value_text: ValueText,
    /// The value type's failure messages.
    messages: Messages,
    /// `{Value}ParseError`, the value type's `FromStr` error under `error =
    /// Name`.
    parse_error: Option<Ident>,
    /// The value type's storage: the primitive, or enum or niche storage
    /// where the nested `integral = [with = enum_storage]` or
    /// `[with = niche_storage]` asks for it.
    storage: integral::StoragePlan,
    /// The value type's declared visibility: `pub`, or under `rt` the
    /// enum's.
    value_vis: Visibility,
}

impl Maker {
    pub(crate) fn new(
        ty: Ident,
        repr: N,
        mut cfg: Box<Cfg>,
        items: Vec<Ident>,
    ) -> Self {
        // `value_name` and `suffix` choose the value type's name.
        let mut names = Names::default();
        match (cfg.value_name.as_str(), cfg.suffix.as_str()) {
            ("", "") => {}
            ("", suffix) => names
                .choose(BitflagName::Value, format_ident!("{}{}", ty, suffix)),
            (prefix, "") => {
                names.choose(BitflagName::Value, format_ident!("{}", prefix));
            }
            (prefix, suffix) => names.choose(
                BitflagName::Value,
                format_ident!("{}{}", prefix, suffix),
            ),
        }
        let names = names.resolve(ty.clone(), BTreeSet::new());
        let vl = names.get(BitflagName::Value);
        let raw = match &cfg.int.get_raw {
            Some(it) => quote! { #it },
            None => quote! { #vl::raw },
        };
        let value_text = Self::override_nested(&mut cfg);
        let messages = Messages::new(
            &vl,
            cfg.int.verdict(),
            format!("{} names and hex bits", ty.unraw()),
            &cfg.int.wide.wording,
        );
        let parse_error = cfg.int.wide.error.named().map(|_| {
            return Names::<IntegralName>::default()
                .resolve(vl.clone(), BTreeSet::new())
                .get(IntegralName::ParseError);
        });
        let mut this = Self {
            seal: names.get(BitflagName::SealTrait),
            fn_conv: names.get(BitflagName::Conversion),
            raw,
            unsigned: format_ident!("{}", repr.unsigned().name()),
            konst: FlagKonst::new(&cfg.int),
            value_text,
            messages,
            parse_error,
            storage: integral::StoragePlan::primitive(repr),
            value_vis: syn::parse_quote! { pub },
            vl,
            el: format_ident!("{}", repr.name()),
            repr,
            ty,
            cfg,
            items,
            names,
        };

        this.fix_friendship();

        return this;
    }

    /// The nested integral's overrides, in one place: bitflag's own `Not`
    /// replaces integral's, bitflag emits the value text impls itself,
    /// bitflag serde replaces integral's, and a value type the user declares
    /// takes no derive.
    fn override_nested(cfg: &mut Cfg) -> ValueText {
        let value_text = ValueText {
            display: cfg.int.flags.has(IntegralFlag::Display)
                || cfg.bit.has(BitFlag::Display),
            from_str: cfg.int.flags.has(IntegralFlag::FromStr),
        };
        // Value types keep primitive storage, and publish no domain
        // constants (their variants' constants share the namespace) and no
        // clamping constructors (a set of flags has no nearest value),
        // unless the user opts in.
        let enum_storage =
            cfg.int.explicit_flag(IntegralFlag::EnumStorage).is_some();
        let domain_consts =
            cfg.int.explicit_flag(IntegralFlag::DomainConsts).is_some();
        let clamped = IntegralFlag::CLAMPED
            .iter()
            .filter(|it| cfg.int.explicit_flag(**it).is_none())
            .copied()
            .collect::<Vec<_>>();
        let flags = &mut cfg.int.flags;
        for flag in [
            IntegralFlag::MathNot,
            IntegralFlag::Display,
            IntegralFlag::FromStr,
        ] {
            flags.set(flag, false);
        }
        if !enum_storage {
            flags.set(IntegralFlag::EnumStorage, false);
        }
        if !domain_consts {
            flags.set(IntegralFlag::DomainConsts, false);
        }
        flags.clear(&clamped);
        if cfg.serde.is_some() {
            flags.set(IntegralFlag::Serde, false);
        }
        cfg.int.user_declared = !cfg.bit.has(BitFlag::MakeValue);

        return value_text;
    }

    fn fix_friendship(&mut self) {
        let ty = &self.ty;
        let vl = &self.vl;

        // enum :: enum, Bit.
        upsert_friend(&mut self.cfg.friends, Friend::from(ty), |req| {
            req.capabilities.insert(Capability::Bit.ident());
            req.conv = Some(parse_quote! { #ty::raw });
        });

        // enum :: value, Bit.
        upsert_friend(&mut self.cfg.friends, Friend::from(vl), |req| {
            req.capabilities.insert(Capability::Bit.ident());
            req.conv = Some(parse_quote! { #vl::raw });
        });

        // value :: enum, Make & Bit.
        self.cfg.int.add_friend(
            ty,
            [
                Capability::Bit.ident(),
                Capability::Make.ident(),
            ],
            parse_quote! { #ty::raw },
        );
    }

    /// `with = domain_consts` names `MIN`, `MAX`, and `DOMAIN` beside the
    /// constant of each variant: none may be a variant's name.
    fn check_domain_consts(&self) -> syn::Result<()> {
        if !self.cfg.int.flags.has(IntegralFlag::DomainConsts) {
            return Ok(());
        }
        let names = Names::<IntegralName>::default()
            .resolve(self.vl.clone(), BTreeSet::new());
        for key in [
            IntegralName::MinConst,
            IntegralName::MaxConst,
            IntegralName::DomainConst,
        ] {
            let name = names.get(key);
            if let Some(variant) = self.items.iter().find(|it| **it == name) {
                return variant.fail(format!(
                    "`with = domain_consts` generates `{}::{name}`, the name \
                    of this variant's constant; rename the variant or remove \
                    `with = domain_consts`",
                    self.vl,
                ));
            }
        }
        return Ok(());
    }

    /// The value type, its error types, then the lint scope; and the error
    /// types' names, which `hide_in` re-exports.
    pub(crate) fn ekran(mut self) -> syn::Result<(TokenStream, Vec<Ident>)> {
        self.cfg.int.validation.resolve(
            crate::zz_values::Num::Int(self.repr),
            crate::zz_domain_float::MathProvider::Core,
        )?;
        let private = self.cfg.bit.has(BitFlag::MakeValue);
        let repr = crate::zz_values::Num::Int(self.repr);
        let niche = self.cfg.int.settle_niche_storage(repr, private)?;
        let hull = self.cfg.int.settle_enum_storage(repr, private)?;
        if let Some(codes) = niche {
            self.storage = integral::StoragePlan::niche(self.repr, codes);
        }
        if let Some(hull) = hull {
            let name = Names::<IntegralName>::default()
                .resolve(self.vl.clone(), BTreeSet::new())
                .get(IntegralName::StorageEnum);
            self.storage =
                integral::StoragePlan::enumerated(self.repr, hull, name);
        }
        if self.cfg.int.generates_unsafe(repr) {
            self.storage = self.storage.clone().unchecked(None);
        }
        // The parse-time check covers domains that exclude zero regardless of
        // the type; this one covers the rest (`count_zeros == 8`).
        if self.cfg.int.validation.domain_excludes_zero()
            || self.cfg.int.requires_non_zero_storage()
        {
            return self.ty.fail("bitflag integral domain must include zero");
        }
        self.check_domain_consts()?;
        if let Some(error) = self.cfg.int.wide.error.named()
            && !self.cfg.bit.has(BitFlag::ImplValue)
        {
            return error.fail(
                "`error` configures the value type's integral impls, which \
                `without = impl_value` removes",
            );
        }
        if self.cfg.int.rt().is_some() && !self.cfg.bit.has(BitFlag::ImplValue)
        {
            return self.ty.fail(
                "`rt` implements the runtime's traits beside the value type's \
                integral impls, which `without = impl_value` removes",
            );
        }
        let validation = self.cfg.int.validation.emit(&quote! { bits });
        let vl = self.ekran_vl();
        let vl_impl = self.ekran_vl_impl();
        let vl_impls = self.ekran_vl_impls();
        let ty_delegate = self.ekran_ty_delegate();
        let ty_impl = self.ekran_ty_impl();
        let ty_impls = self.ekran_ty_impls();
        let iter_impl = self.ekran_iter();
        let rt_flags = self.make_rt_flags();
        let rt_imports = self.rt_imports();
        let friends = self.ekran_friendship();
        let vl_display = self.vl_display_impl();
        let (from_str, parse_error) = self.ekran_from_str(&validation);
        let serde_impls = self.ekran_serde(&validation);

        let value_vis = self.value_vis.clone();
        let core = match self.cfg.bit.has(BitFlag::ImplValue) {
            false => integral::Expansion::default(),
            true => {
                let storage = self.vl_storage();
                integral::ekran_with(
                    self.vl,
                    self.el,
                    self.cfg.int,
                    storage,
                    &value_vis,
                )?
            }
        };
        let impl_int = &core.scoped;

        let scope = lint_scope(
            NUMERIC_LINTS,
            quote! {
                #rt_imports

                #impl_int

                #vl_impl

                #vl_impls

                #ty_impl

                #ty_delegate

                #ty_impls

                #iter_impl

                #rt_flags

                #friends

                #vl_display

                #from_str

                #serde_impls
            },
        );
        let errors = &core.errors;
        let parse_error_type = parse_error.as_ref().map(|(it, _)| it);
        let it = quote::quote! {
            #vl

            #errors
            #parse_error_type

            #scope
        };
        let mut error_names = core.error_names;
        error_names.extend(parse_error.map(|(_, name)| name));

        return Ok((it, error_names));
    }

    // ---------------------------------

    /// The value type, when bitflag declares it, and its storage enum; its
    /// structural `PartialEq` comes with the integral impls.
    fn ekran_vl(&self) -> TokenStream {
        let ty_value = &self.vl;
        let value_vis = &self.value_vis;
        let derive_clone = self
            .cfg
            .int
            .wide
            .konst
            .derive(quote! { ::core::clone::Clone });
        let derive_eq = self
            .cfg
            .bit
            .has(BitFlag::ImplValue)
            .then(|| self.cfg.int.derive_partial_eq(false))
            .flatten();
        let repr = repr_transparent(self.cfg.bit.has(BitFlag::Repr));
        let field = self.storage.field_type();
        let derive_copy = derive_attr(quote! { ::core::marker::Copy });
        let storage_eq = derive_eq.clone().unwrap_or_else(|| {
            return derive_attr(quote! { ::core::cmp::PartialEq });
        });
        let storage_enum = self.storage.declaration(&derive_clone, &storage_eq);

        return match self.cfg.bit.has(BitFlag::MakeValue) {
            true => quote! {
                #derive_clone
                #derive_eq
                #derive_copy
                #repr
                #value_vis struct #ty_value(#field);

                #storage_enum
            },
            false => TokenStream::new(),
        };
    }

    /// The value type's inherent methods: the variants' constants, then,
    /// without `rt`, the method table's inline instance.
    fn ekran_vl_impl(&self) -> TokenStream {
        let vl = &self.vl;
        let named = self.vl_named_values();
        let methods = match self.cfg.int.rt() {
            Some(_) => Vec::new(),
            None => self.inline_site().methods(),
        };
        let methods = methods.iter().map(|it| &it.tokens);

        return quote! {
            impl #vl {
                #named
                #(#methods)*
            }
        };
    }

    /// The method table's inline instance: the value type's own functions
    /// on its repr, through its private iterators.
    fn inline_site(&self) -> FlagSite {
        let ty = &self.ty;
        let el = &self.el;
        let raw = &self.raw;
        return FlagSite {
            visibility: Some(quote! { pub }),
            konst: self.konst.value.clone(),
            konst_conversion: self.konst.conversion.clone(),
            konst_iterator: self.konst.iterator.clone(),
            track_caller: self.track_retain(),
            raw: quote! { #el },
            flag: quote! { #ty },
            bits: quote! { #raw(self) },
            from_bits: self.vl_from_bits_body(),
            all: quote! { #ty::all() },
            zero: quote! { 0 },
            iter_flags: quote! { IterFlags },
            iter_values: quote! { IterValues },
            items: quote! { #ty::iter() },
            ops: BitOps { int: None },
        };
    }

    /// One `const` per variant, named like it.
    fn vl_named_values(&self) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        return self
            .items
            .iter()
            .map(|it| {
                return quote! {
                    #[allow(non_upper_case_globals)]
                    pub const #it: Self = Self::_or_panic(#ty::#it as #el);
                };
            })
            .collect();
    }

    /// The value type's storage.
    fn vl_storage(&self) -> integral::StoragePlan {
        return self.storage.clone();
    }

    /// `constructor`, a path of the value type, applied to the validated
    /// `bits`.
    fn vl_of_bits(
        &self,
        constructor: TokenStream,
    ) -> TokenStream {
        let unstorable = self.messages.panic(self.storage.unstorable());
        let storage = self
            .storage
            .storage_expression(quote! { bits }, &unstorable);
        return quote! { #constructor(#storage) };
    }

    /// `from_bits_retain`'s body: `try_make`-or-panic with validation,
    /// `Self::_or_panic(bits)` without.
    fn vl_from_bits_body(&self) -> TokenStream {
        if !self.cfg.int.validation.has_validation() {
            return quote! { Self::_or_panic(bits) };
        }

        return zz::unwrap_or_panic(
            quote! { Self::try_make(bits) },
            &self.messages.panic(Failure::Value),
        );
    }

    /// `#[track_caller]` for a function that builds a value through
    /// `from_bits_retain`, itself or in a function it calls: that panics on
    /// bits the nested validation rejects.
    fn track_retain(&self) -> Option<TokenStream> {
        let validated = self.cfg.int.validation.has_validation();
        return FnAttrs::of(validated, Output::Unmarked).track_caller;
    }

    /// The body of a `Display` for flag bits: the names of the set flags
    /// joined by ` | `, then the remaining bits in hexadecimal; under `rt`,
    /// `rt::flags::format`. Shared by `Display for #vl` (`self.bits()`) and
    /// `SerdeFlagValue` (`self.0.bits()`).
    fn flag_format_body(
        &self,
        bits: TokenStream,
    ) -> TokenStream {
        let ty = &self.ty;
        if let Some(rt) = self.cfg.int.rt() {
            let flags = rt.item("flags");
            return quote! {
                return #flags::format::<#ty>(#bits, formatter);
            };
        }
        let unsigned = &self.unsigned;
        return zz_methods_bitflag::format_body(
            &quote! { #ty },
            &bits,
            &BitOps { int: None },
            |remaining| quote! { #remaining as #unsigned },
        );
    }

    /// The body that parses `source`, `|`-separated flag names and
    /// hexadecimal bits, into `bits`; under `rt`, through
    /// `rt::flags::parse`. Shared by `FromStr for #vl` and
    /// `SerdeFlagValueVisitor::visit_str`; `fail` builds each error from its
    /// message, and the body ends by validating `bits`: `ok`, else `fail`
    /// with the value type's `Value` message.
    fn flag_parse_body(
        &self,
        validation: &zz::Validation,
        fail: impl Fn(Message) -> TokenStream,
        ok: TokenStream,
    ) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let unsigned = &self.unsigned;
        let parsed = validation.construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(fail(Message::Literal(
                &self.messages.panic(Failure::Value),
            ))),
            ok,
        );
        let parts = match self.cfg.int.rt() {
            Some(rt) => {
                let flags = rt.item("flags");
                let rejected =
                    fail(Message::Rejection(quote! { rejection.message() }));
                quote! {
                    let bits = match #flags::parse::<#ty>(source) {
                        ::core::result::Result::Ok(bits) => bits,
                        ::core::result::Result::Err(rejection) => {
                            return ::core::result::Result::Err(#rejected);
                        }
                    };
                }
            }
            None => zz_methods_bitflag::parse_body(
                &quote! { #ty },
                &quote! { #el },
                &quote! { 0 },
                &BitOps { int: None },
                |it| fail(Message::Literal(it.name())),
                |hex, invalid| {
                    return quote! {
                        match <#unsigned>::from_str_radix(#hex, 16) {
                            ::core::result::Result::Ok(value) => {
                                value as #el
                            }
                            ::core::result::Result::Err(_) => {
                                return ::core::result::Result::Err(#invalid);
                            }
                        }
                    };
                },
            ),
        };

        return quote! {
            let source = source.trim();
            #parts

            #parsed
        };
    }

    /// `Display for #vl` (integral or bitflag `display`).
    fn vl_display_impl(&self) -> Option<TokenStream> {
        if !self.value_text.display {
            return None;
        }

        let vl = &self.vl;
        let body = self.flag_format_body(quote! { self.bits() });
        return Some(quote! {
            impl ::core::fmt::Display for #vl {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    #body
                }
            }
        });
    }

    /// `FromStr` for the enum (a name), failing with `()`, and the value
    /// type (integral `from_str`), failing with `()` or, under `error =
    /// Name`, with `{Value}ParseError`: that type and its name come second.
    fn ekran_from_str(
        &self,
        validation: &zz::Validation,
    ) -> (Option<TokenStream>, Option<(TokenStream, Ident)>) {
        if !self.value_text.from_str {
            return (None, None);
        }

        let ty = &self.ty;
        let vl = &self.vl;
        let error = match &self.parse_error {
            Some(name) => quote! { #name },
            None => quote! { () },
        };
        let body = self.flag_parse_body(
            validation,
            |_| error.clone(),
            self.vl_of_bits(quote! { Self }),
        );
        let impls = quote! {
            impl ::core::str::FromStr for #ty {
                type Err = ();

                #[inline]
                fn from_str(
                    source: &str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    return Self::from_name(source.trim()).ok_or(());
                }
            }

            impl ::core::str::FromStr for #vl {
                type Err = #error;

                #[inline]
                fn from_str(
                    source: &str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    #body
                }
            }
        };
        let parse_error = self.parse_error.as_ref().map(|name| {
            let doc = format!(" Why text did not parse as a [`{vl}`].");
            let error = unit_error(
                name,
                &self.value_vis.to_token_stream(),
                &doc,
                &self.messages.panic(Failure::Parse),
                self.cfg.int.konst_for(&[Konsts::TryMake]),
            );
            return (error, name.clone());
        });
        return (Some(impls), parse_error);
    }

    /// Bitflag serde: the name and value helpers, then `Serialize` and
    /// `Deserialize` for the enum and the value type; under `rt`, the four
    /// impls forward to `rt::serde`, which holds the helpers.
    fn ekran_serde(
        &self,
        validation: &zz::Validation,
    ) -> TokenStream {
        let Some(repr) = self.cfg.serde
        else {
            return TokenStream::new();
        };
        if let Some(rt) = self.cfg.int.rt() {
            return self.rt_serde(&rt, repr);
        }

        let flag_value = self.serde_flag_value();
        let visitors = self.serde_visitors(validation);
        let ty_impls = self.serde_ty_impls(repr);
        let vl_impls = self.serde_vl_impls(repr, validation);

        return quote! {
            #flag_value
            #visitors
            #ty_impls
            #vl_impls
        };
    }

    /// Under `rt`, `Serialize` and `Deserialize` for the enum and the value
    /// type, through `rt::serde` with the representation `repr`.
    fn rt_serde(
        &self,
        rt: &Rt,
        repr: SerdeRepr,
    ) -> TokenStream {
        let ty = &self.ty;
        let vl = &self.vl;
        let serde = rt.item("serde");
        let variant = format_ident!(
            "{}",
            match repr {
                SerdeRepr::Auto => "Auto",
                SerdeRepr::Name => "Name",
                SerdeRepr::Value => "Value",
            }
        );
        let repr = quote! { #serde::FlagRepr::#variant };
        let impls = [
            (ty, quote! { serialize_flag }, quote! { deserialize_flag }),
            (vl, quote! { serialize_flags }, quote! { deserialize_flags }),
        ]
        .map(|(it, serialize, deserialize)| {
            return quote! {
                impl ::serde::Serialize for #it {
                    fn serialize<S>(
                        &self,
                        serializer: S,
                    ) -> ::core::result::Result<S::Ok, S::Error>
                    where
                        S: ::serde::Serializer,
                    {
                        return #serde::#serialize(self, serializer, #repr);
                    }
                }

                impl<'de> ::serde::Deserialize<'de> for #it {
                    fn deserialize<D>(
                        deserializer: D,
                    ) -> ::core::result::Result<Self, D::Error>
                    where
                        D: ::serde::Deserializer<'de>,
                    {
                        return #serde::#deserialize(deserializer, #repr);
                    }
                }
            };
        });
        return quote! { #(#impls)* };
    }

    /// `SerdeFlagValue`: a value type's names, through `Display`.
    fn serde_flag_value(&self) -> TokenStream {
        let vl = &self.vl;
        let body = self.flag_format_body(quote! { self.0.bits() });

        return quote! {
            struct SerdeFlagValue(#vl);

            impl ::core::fmt::Display for SerdeFlagValue {
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    #body
                }
            }
        };
    }

    /// `SerdeFlagVisitor` (a flag by name) and `SerdeFlagValueVisitor` (a
    /// value by names and hexadecimal bits). A rejection appends the text
    /// it read.
    fn serde_visitors(
        &self,
        validation: &zz::Validation,
    ) -> TokenStream {
        let ty = &self.ty;
        let vl = &self.vl;
        let body = self.flag_parse_body(
            validation,
            |message| {
                return match message {
                    Message::Literal(message) => {
                        let head = format!("{message}: ");
                        quote! { E::custom(::core::format_args!("{}{}", #head, source)) }
                    }
                    Message::Rejection(message) => quote! {
                        E::custom(::core::format_args!("{}: {}", #message, source))
                    },
                };
            },
            self.vl_of_bits(quote! { #vl }),
        );

        return quote! {
            struct SerdeFlagVisitor;

            impl<'de> ::serde::de::Visitor<'de> for SerdeFlagVisitor {
                type Value = #ty;

                fn expecting(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return formatter.write_str("a declared flag name");
                }

                fn visit_str<E>(
                    self,
                    value: &str,
                ) -> ::core::result::Result<Self::Value, E>
                where
                    E: ::serde::de::Error,
                {
                    return #ty::from_name(value).ok_or_else(|| {
                        E::custom(::core::format_args!(
                            "unknown flag name: {}",
                            value,
                        ))
                    });
                }
            }

            struct SerdeFlagValueVisitor;

            impl<'de> ::serde::de::Visitor<'de> for SerdeFlagValueVisitor {
                type Value = #vl;

                fn expecting(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return formatter.write_str(
                        "a string of flag names and hexadecimal bits separated by |",
                    );
                }

                fn visit_str<E>(
                    self,
                    source: &str,
                ) -> ::core::result::Result<Self::Value, E>
                where
                    E: ::serde::de::Error,
                {
                    #body
                }
            }
        };
    }

    /// `Serialize` and `Deserialize` for the enum: its name or its raw value.
    fn serde_ty_impls(
        &self,
        repr: SerdeRepr,
    ) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let serialize_as_name = repr.as_name(quote! { serializer });
        let deserialize_as_name = repr.as_name(quote! { deserializer });

        return quote! {
            impl ::serde::Serialize for #ty {
                fn serialize<S>(
                    &self,
                    serializer: S,
                ) -> ::core::result::Result<S::Ok, S::Error>
                where
                    S: ::serde::Serializer,
                {
                    if #serialize_as_name {
                        return serializer.serialize_str(self.name());
                    }
                    return <#el as ::serde::Serialize>::serialize(
                        &self.raw(),
                        serializer,
                    );
                }
            }

            impl<'de> ::serde::Deserialize<'de> for #ty {
                fn deserialize<D>(
                    deserializer: D,
                ) -> ::core::result::Result<Self, D::Error>
                where
                    D: ::serde::Deserializer<'de>,
                {
                    if #deserialize_as_name {
                        return deserializer.deserialize_str(SerdeFlagVisitor);
                    }

                    let bits =
                        <#el as ::serde::Deserialize<'de>>::deserialize(
                            deserializer,
                        )?;
                    let items = Self::items();
                    let mut index = 0;
                    while index < items.len() {
                        let flag = items[index];
                        if flag.raw() == bits {
                            return ::core::result::Result::Ok(flag);
                        }
                        index += 1;
                    }
                    return ::core::result::Result::Err(
                        <D::Error as ::serde::de::Error>::custom(
                            ::core::format_args!(
                                "raw value is not a declared flag: {}",
                                bits,
                            ),
                        ),
                    );
                }
            }
        };
    }

    /// `Serialize` and `Deserialize` for the value type: its names or its
    /// bits.
    fn serde_vl_impls(
        &self,
        repr: SerdeRepr,
        validation: &zz::Validation,
    ) -> TokenStream {
        let vl = &self.vl;
        let el = &self.el;
        let serialize_as_name = repr.as_name(quote! { serializer });
        let deserialize_as_name = repr.as_name(quote! { deserializer });
        let head = self.messages.head(Failure::Value);
        let deserialized = validation.construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(quote! {
                <D::Error as ::serde::de::Error>::custom(
                    ::core::format_args!("{}{}", #head, bits),
                )
            }),
            self.vl_of_bits(quote! { Self }),
        );

        return quote! {
            impl ::serde::Serialize for #vl {
                fn serialize<S>(
                    &self,
                    serializer: S,
                ) -> ::core::result::Result<S::Ok, S::Error>
                where
                    S: ::serde::Serializer,
                {
                    if #serialize_as_name {
                        return serializer.collect_str(&SerdeFlagValue(*self));
                    }
                    return <#el as ::serde::Serialize>::serialize(
                        &self.bits(),
                        serializer,
                    );
                }
            }

            impl<'de> ::serde::Deserialize<'de> for #vl {
                fn deserialize<D>(
                    deserializer: D,
                ) -> ::core::result::Result<Self, D::Error>
                where
                    D: ::serde::Deserializer<'de>,
                {
                    if #deserialize_as_name {
                        return deserializer.deserialize_str(
                            SerdeFlagValueVisitor,
                        );
                    }

                    let bits =
                        <#el as ::serde::Deserialize<'de>>::deserialize(
                            deserializer,
                        )?;
                    #deserialized
                }
            }
        };
    }

    fn ekran_vl_impls(&self) -> TokenStream {
        let ty = &self.ty;
        let vl = &self.vl;
        let konst = &self.konst.not;
        let track_caller = self.track_retain();

        return quote! {
            impl ::core::convert::From<#ty> for #vl {
                #[inline(always)]
                #track_caller
                fn from(flag: #ty) -> Self {
                    return flag.into_value();
                }
            }

            #konst impl ::core::ops::Not for #vl {
                type Output = Self;

                #[inline(always)]
                #track_caller
                fn not(self) -> Self::Output {
                    return self.complemented();
                }
            }
        };
    }

    // ---------------------------------

    fn ekran_ty_delegate(&self) -> TokenStream {
        if self.cfg.int.rt().is_some() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let vl = &self.vl;
        let el = &self.el;
        let konst = &self.konst.value;
        let track_caller = self.track_retain();

        return quote! {
            impl #ty {
                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn from_bits_retain(bits: #el) -> #vl {
                    return #vl::from_bits_retain(bits);
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn empty() -> #vl {
                    return #vl::empty();
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn all_named() -> #vl {
                    return #vl::all();
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn all_known() -> #vl {
                    return #vl::all();
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn all_unknown() -> #vl {
                    return #vl::from_bits_retain(!#vl::all().bits());
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn from_bits(
                    bits: #el,
                ) -> ::core::option::Option<#vl> {
                    return #vl::from_bits(bits);
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn from_bits_truncate(bits: #el) -> #vl {
                    return #vl::from_bits_truncate(bits);
                }

                #[inline(always)]
                pub fn iter_defined_names(
                ) -> impl ::core::iter::Iterator<Item = (&'static str, #vl)> {
                    return #vl::iter_defined_names();
                }
            }
        };
    }

    /// `name`, `items`, `from_name`, and `raw`: the inline enum's functions
    /// and the runtime's `FlagEnum` items, with `visibility`, their
    /// constness, and `must_use`.
    fn ty_required(
        &self,
        visibility: Option<TokenStream>,
        konst: Option<&TokenStream>,
        from_konst: Option<&TokenStream>,
        must_use: Option<TokenStream>,
    ) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let name_arms = self
            .items
            .iter()
            .map(|it| {
                let name = it.to_string();
                return quote! { #ty::#it => #name, };
            })
            .vec();

        let from_name_arms = self
            .items
            .iter()
            .map(|it| {
                let name = it.to_string();
                return quote! {
                    #name => ::core::option::Option::Some(#ty::#it),
                };
            })
            .vec();

        let item_items = self.items.iter().map(|it| quote! { #ty::#it }).vec();

        return quote! {
            #[inline(always)]
            #must_use
            #visibility #konst fn name(self) -> &'static str {
                return match self {
                    #(#name_arms)*
                };
            }

            #[inline(always)]
            #must_use
            #visibility #konst fn items() -> &'static [Self] {
                const ITEMS: &'static [#ty] = &[#(#item_items),*];

                return ITEMS;
            }

            #[inline]
            #must_use
            #visibility #from_konst fn from_name(
                name: &str,
            ) -> ::core::option::Option<Self> {
                return match name {
                    #(#from_name_arms)*

                    _ => ::core::option::Option::None,
                };
            }

            #[inline(always)]
            #must_use
            #visibility #konst fn raw(self) -> #el {
                return self as #el;
            }
        };
    }

    /// The union of the variants' bits.
    fn all_bits(&self) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let all_bits = self.items.iter();
        return quote! { 0 as #el #(| (#ty::#all_bits as #el))* };
    }

    fn ekran_ty_impl(&self) -> TokenStream {
        if self.cfg.int.rt().is_some() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let vl = &self.vl;
        let konst = &self.konst.value;
        let iterator_konst = &self.konst.iterator;
        let track_caller = self.track_retain();
        let required = self.ty_required(
            Some(quote! { pub }),
            konst.as_ref(),
            self.konst.conversion.as_ref(),
            Some(quote! { #[must_use] }),
        );
        let all_bits = self.all_bits();

        return quote! {
            impl #ty {
                #required

                #[inline(always)]
                #track_caller
                #[must_use]
                pub #konst fn into_value(self) -> #vl {
                    return #vl::from_bits_retain(self.raw());
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn all() -> #vl {
                    #[allow(clippy::unnecessary_cast)]
                    return #vl::from_bits_retain(#all_bits);
                }

                #[inline(always)]
                pub #iterator_konst fn iter(
                ) -> impl ::core::iter::Iterator<Item = Self> {
                    return IterItems { index: 0 };
                }

                #[inline(always)]
                #track_caller
                pub #iterator_konst fn iter_values(
                ) -> impl ::core::iter::Iterator<Item = #vl> {
                    return #vl::all().iter();
                }

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn inserted(self, that: Self) -> #vl {
                    return self.into_value().inserted(that.into_value());
                }
            }
        };
    }

    /// The enum's operator and comparison impls, in output order.
    fn ekran_ty_impls(&self) -> TokenStream {
        let display = self.ty_display_impl();
        let operators = self.ty_operator_impls();
        let comparisons = self.ty_comparison_impls();
        let not = self.ty_not_impl();

        return quote! {
            #display
            #operators
            #comparisons
            #not
        };
    }

    /// `Display for #ty`: the flag's name (bitflag `display`).
    fn ty_display_impl(&self) -> Option<TokenStream> {
        if !self.cfg.bit.has(BitFlag::Display) {
            return None;
        }

        let ty = &self.ty;
        return Some(quote! {
            impl ::core::fmt::Display for #ty {
                #[inline(always)]
                fn fmt(
                    &self,
                    f: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(self.name(), f);
                }
            }
        });
    }

    /// The enum's binary operators whose `math_*` flag is on, in `OPS`
    /// order, each through the value type.
    fn ty_operator_impls(&self) -> TokenStream {
        let flags = &self.cfg.int.flags;
        return OPS
            .iter()
            .filter(|op| flags.has(IntegralFlag::of_op(op.op).math))
            .map(|op| {
                return match op.kind {
                    OpKind::Bitwise => self.ty_bit_operator_impl(op),
                    OpKind::Shift => self.ty_shift_impl(op),
                    OpKind::Arith | OpKind::Unary => TokenStream::new(),
                };
            })
            .collect();
    }

    /// `Shl<usize>` or `Shr<usize>` for the enum, through the value type.
    fn ty_shift_impl(
        &self,
        op: &OpSpec,
    ) -> TokenStream {
        let ty = &self.ty;
        let value = &self.vl;
        let konst = Konst::konst(self.cfg.int.konst_for(&op.konsts()));
        let operator = format_ident!("{}", op.trait_name);
        let method = format_ident!("{}", op.method);
        let symbol = op.token();
        // The value type's shift can panic by itself: rustc checks the
        // amount.
        let arithmetic = self.cfg.int.profile.arithmetic();
        let panics = self.cfg.int.validation.has_validation()
            || crate::integral_compute::arithmetic_panics(arithmetic, op);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(panics, Output::Unmarked);
        return quote! {
            #konst impl ::core::ops::#operator<usize> for #ty {
                type Output = #value;

                #[inline(always)]
                #track_caller
                fn #method(self, rhs: usize) -> Self::Output {
                    return self.into_value() #symbol rhs;
                }
            }
        };
    }

    /// `BitAnd`, `BitOr` or `BitXor` for the enum: any `FlagBit` friend on
    /// the right, combined through the value type's set method.
    fn ty_bit_operator_impl(
        &self,
        op: &OpSpec,
    ) -> TokenStream {
        let ty = &self.ty;
        let value = &self.vl;
        let seal = &self.seal;
        let fn_conv = &self.fn_conv;
        let bit_capability = self.names.get(BitflagName::BitTrait);
        let is_konst = self.cfg.int.konst_for(&op.konsts());
        let konst = Konst::konst(is_konst);
        let bounds = Konst::bound(is_konst, quote! { #seal });
        let operator = format_ident!("{}", op.trait_name);
        let method = format_ident!("{}", op.method);
        let set_method = set_method(op.op);
        let track_caller = self.track_retain();
        return quote! {
            #konst impl<T> ::core::ops::#operator<T> for #ty
            where
                T: #bit_capability + #bounds,
            {
                type Output = #value;

                #[inline(always)]
                #track_caller
                fn #method(self, rhs: T) -> Self::Output {
                    let rhs = #seal::#fn_conv(rhs);
                    return self.into_value().#set_method(
                        #value::from_bits_retain(rhs)
                    );
                }
            }
        };
    }

    /// `PartialEq<#vl>` and `PartialOrd<#vl>` for the enum.
    fn ty_comparison_impls(&self) -> TokenStream {
        let ty = &self.ty;
        let value = &self.vl;
        let int = &self.cfg.int;

        let eq = int.flags.has(IntegralFlag::PartialEq).then(|| {
            let konst = Konst::konst(int.konst_for(&[
                Konsts::PartialEq,
                Konsts::Comparison,
            ]));
            return quote! {
                #konst impl ::core::cmp::PartialEq<#value> for #ty {
                    #[inline(always)]
                    fn eq(&self, rhs: &#value) -> bool {
                        return self.raw() == rhs.raw();
                    }
                }
            };
        });

        let ord = int.flags.has(IntegralFlag::PartialOrd).then(|| {
            let konst = Konst::konst(int.konst_for(&[
                Konsts::PartialOrd,
                Konsts::Comparison,
            ]));
            return quote! {
                #konst impl ::core::cmp::PartialOrd<#value> for #ty {
                    #[inline(always)]
                    fn partial_cmp(
                        &self,
                        rhs: &#value,
                    ) -> ::core::option::Option<::core::cmp::Ordering> {
                        return self.raw().partial_cmp(&rhs.raw());
                    }
                }
            };
        });

        return quote! {
            #eq
            #ord
        };
    }

    /// `Not for #ty`: the complement of the flag's value (always).
    fn ty_not_impl(&self) -> TokenStream {
        let ty = &self.ty;
        let value = &self.vl;
        let konst = &self.konst.not;
        let track_caller = self.track_retain();

        return quote! {
            #konst impl ::core::ops::Not for #ty {
                type Output = #value;

                #[inline(always)]
                #track_caller
                fn not(self) -> Self::Output {
                    return self.into_value().complemented();
                }
            }
        };
    }

    // ---------------------------------

    fn ekran_iter(&self) -> TokenStream {
        if self.cfg.int.rt().is_some() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let vl = &self.vl;
        let konst = &self.konst.iterator;
        let raw = &self.raw;
        let track_caller = self.track_retain();
        let ops = BitOps { int: None };
        let value_bits = quote! { #raw(self.value) };
        let [
            items,
            flags,
            values,
        ] = [
            IterKind::Items,
            IterKind::Flags,
            IterKind::Values,
        ]
        .map(|kind| {
            return zz_methods_bitflag::iter_fns(
                kind,
                &quote! { #ty },
                &value_bits,
                &ops,
                track_caller.as_ref(),
            );
        });

        return quote! {
            struct IterItems {
                index: usize,
            }

            #konst impl ::core::iter::Iterator for IterItems {
                type Item = #ty;

                #items
            }

            struct IterFlags {
                value: #vl,
                index: usize,
            }

            #konst impl ::core::iter::Iterator for IterFlags {
                type Item = #ty;

                #flags
            }

            pub struct IterValues {
                value: #vl,
                index: usize,
            }

            #konst impl ::core::iter::Iterator for IterValues {
                type Item = #vl;

                #values
            }
        };
    }

    /// Under `rt`, the runtime's traits for the enum (`FlagEnum`, whose
    /// required items are the inline enum's, and `FlagEnumNonConst`) and for
    /// the value type (`FlagSet`, whose `ALL` is the variants' union, and
    /// `FlagSetNonConst`); the value type's integral impls bring
    /// `Typekin`. `FlagEnum` and `FlagSet` are `const impl` by `konst_rt`.
    fn make_rt_flags(&self) -> TokenStream {
        let Some(rt) = self.cfg.int.rt()
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let vl = &self.vl;
        let el = &self.el;
        let konst = Konst::konst(self.cfg.int.konst_for(&[Konsts::Rt]));
        let [
            flag_enum,
            flag_enum_non_const,
            flag_set,
            flag_set_non_const,
        ] = [
            "FlagEnum",
            "FlagEnumNonConst",
            "FlagSet",
            "FlagSetNonConst",
        ]
        .map(|it| rt.item(it));
        let required = self.ty_required(None, None, None, None);
        let all_bits = self.all_bits();
        return quote! {
            #konst impl #flag_enum for #ty {
                type Value = #vl;

                #required
            }

            impl #flag_enum_non_const for #ty {}

            #konst impl #flag_set for #vl {
                type Flag = #ty;

                #[allow(clippy::unnecessary_cast)]
                const ALL: #el = #all_bits;
            }

            impl #flag_set_non_const for #vl {}
        };
    }

    /// Under `rt`, the runtime's flag traits in scope for the generated
    /// code, which calls their methods.
    fn rt_imports(&self) -> TokenStream {
        let Some(rt) = self.cfg.int.rt()
        else {
            return TokenStream::new();
        };
        let traits = [
            "FlagEnum",
            "FlagEnumNonConst",
            "FlagSet",
            "FlagSetNonConst",
        ]
        .map(|it| rt.item(it));
        return quote! {
            #(use #traits as _;)*
        };
    }

    fn ekran_friendship(&self) -> TokenStream {
        let relation_ident = &self.el;
        let relation: syn::Type = parse_quote! { #relation_ident };
        let friends = self
            .cfg
            .friends
            .iter()
            .map(|friend| self.protocol_friend(friend))
            .vec();
        let target = &self.ty;

        return crate::zz_friend::emit_protocol(Protocol {
            target: quote! { #target },
            generics: syn::Generics::default(),
            relation,
            seal: self.seal.clone(),
            conversion: self.fn_conv.clone(),
            capabilities: vec![
                ProtocolCapability {
                    capability: Capability::Bit,
                    name: self.names.get(BitflagName::BitTrait),
                },
            ],
            friends,
            emit_seal: true,
            target_conversion: None,
            construction: None,
            konst: self.cfg.int.konst_friendship(),
        });
    }

    /// A root friend: its validated capabilities and its conversion to the
    /// repr.
    fn protocol_friend(
        &self,
        friend: &Friend,
    ) -> ProtocolFriend {
        let capabilities = friend
            .capabilities
            .iter()
            .map(|written| {
                let capability = Capability::of(written)
                    .expect("bitflag root capabilities are validated");
                // Root friends hold `Bit` only; keep its span.
                let mut name = self.names.get(BitflagName::BitTrait);
                name.set_span(written.span());
                return (name, capability);
            })
            .collect::<BTreeMap<_, _>>();
        let relation = &self.el;
        let conversion = match &friend.conv {
            Some(conv) if conv.is_ident("self") => quote! {
                let relation: #relation = self;
                return relation;
            },
            Some(conv) => quote! {
                return #conv(self);
            },
            None => quote! {
                let relation: #relation = self.into();
                return relation;
            },
        };

        let ty = friend.ty.path();
        return ProtocolFriend {
            ty: syn::parse_quote! { #ty },
            capabilities,
            conversion: Some(conversion),
            seal_cfg: TokenStream::new(),
            capability_cfgs: Default::default(),
            doc: None,
            make_with: None,
            try_make_with: TryMakeWith::Target,
            make_panics: false,
            try_make_panics: false,
            rescale: None,
        };
    }
}

/// The value type's set method behind each bit operator on the enum.
fn set_method(op: Op) -> Ident {
    let name = match op {
        Op::BitAnd => "intersection",
        Op::BitOr => "union",
        Op::BitXor => "symmetric_difference",
        Op::Add
        | Op::Sub
        | Op::Mul
        | Op::Div
        | Op::Rem
        | Op::Shl
        | Op::Shr
        | Op::Neg
        | Op::Not => unreachable!("not a bit operator: {op:?}"),
    };
    return format_ident!("{}", name);
}

// =============================================================================

/// The `with`/`without` grammar of a bitflag root.
const GRAMMAR: FlagGrammar = FlagGrammar {
    konsts: Some(KonstFamily::Integral),
    removals: &[],
};

/// A message a parse failure reports: a literal, or under `rt` the
/// expression of the runtime's `Rejection::message()`.
enum Message<'a> {
    Literal(&'a str),
    Rejection(TokenStream),
}

/// How bitflag serde represents the enum and the value type.
#[derive(Clone, Copy, Debug)]
enum SerdeRepr {
    /// `serde` or `serde_with_auto`: names in human-readable formats, the
    /// raw value otherwise.
    Auto,
    /// `serde_with_name`.
    Name,
    /// `serde_with_value`.
    Value,
}

impl SerdeRepr {
    /// Whether to use names: `true`, `false`, or the format's choice through
    /// `#receiver.is_human_readable()`.
    fn as_name(
        self,
        receiver: TokenStream,
    ) -> TokenStream {
        return match self {
            Self::Auto => quote! { #receiver.is_human_readable() },
            Self::Name => quote! { true },
            Self::Value => quote! { false },
        };
    }
}

#[derive(Debug)]
pub(crate) struct Cfg {
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) bit: BitFlags,
    /// The serde representation; `None`: no bitflag serde impls.
    serde: Option<SerdeRepr>,
    pub(crate) int: Box<integral_cfg::Cfg>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    repr: Option<N>,
    konst: Konst,
    /// `enforcement = ...`, forwarded to the value type.
    enforcement: Option<(Enforcement, Span)>,
    /// `unsafe_code = ...`, forwarded to the value type.
    unsafe_code: Option<(UnsafeCode, Span)>,
    /// `noun = "..."` and `message = "..."`, forwarded to the value type.
    wording: zz::Wording,
    settings: FlagSettings<BitFlag>,
    /// `value_name = "..."`: the value type's name, else the enum's.
    value_name: String,
    /// `suffix = "..."`: appended to the value type's name.
    suffix: String,
    pub(crate) hide_in: crate::zz_hide::HideIn,
    /// `rt_path = PATH` (its tokens), forwarded to the value type.
    rt_path: Option<TokenStream>,
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            friends: Default::default(),
            bit: BitFlags::default(),
            serde: None,
            int: Box::new(integral_cfg::Cfg::without_konst()),
            tree: None,
            repr: None,
            konst: Konst::default(),
            enforcement: None,
            unsafe_code: None,
            wording: zz::Wording::default(),
            settings: FlagSettings::default(),
            value_name: String::new(),
            suffix: "Value".to_string(),
            hide_in: Default::default(),
            rt_path: None,
        };

        let mut nested = false;
        zz::parse_inner(input, zz::Site::Root, |attr, rest| {
            nested |= attr == Key::Integral;
            return this.parse_attr(attr, rest);
        })?;
        this.settings.apply(&mut this.bit);
        // Without `integral = [..]`, the value type resolves exactly as with
        // `integral = []`.
        if !nested {
            *this.int = parse_integral.parse2(TokenStream::new())?;
        }

        this.serde = this.serde_repr(input)?;

        let outer = integral_cfg::WrapperWide {
            konst: this.konst,
            konsts: this.settings.konsts().clone(),
            enforcement: this.enforcement,
            unsafe_code: this.unsafe_code,
            wording: this.wording.clone(),
            ..Default::default()
        };
        this.int.wide.embed(&outer)?;
        outer.validate()?;
        // Named values are `const` items built through `_or_panic`.
        this.int.const_validation_required = true;
        // The nested integral emits into the root's module, hidden or not.
        this.int.hide_in = this.hide_in.clone();
        // The root's `rt` and `rt_path` are the value type's.
        let rt_path = match this.rt_path.take() {
            Some(path) => Some(syn::parse2(path)?),
            None => None,
        };
        this.int.embed_rt(
            this.bit.has(BitFlag::Rt),
            rt_path,
            this.settings.konsts(),
        )?;

        return Ok(this);
    }
}

impl Cfg {
    /// The serde representation: exactly one `serde_with_*` mode gives that
    /// mode, even with `without = serde`; none with `serde` gives `Auto`.
    fn serde_repr(
        &self,
        input: ParseStream,
    ) -> syn::Result<Option<SerdeRepr>> {
        let mut modes = [
            (BitFlag::SerdeWithAuto, SerdeRepr::Auto),
            (BitFlag::SerdeWithName, SerdeRepr::Name),
            (BitFlag::SerdeWithValue, SerdeRepr::Value),
        ]
        .into_iter()
        .filter(|(flag, _)| self.bit.has(*flag))
        .map(|(_, repr)| repr);

        return match (modes.next(), modes.next()) {
            (Some(_), Some(_)) => Err(syn::Error::new(
                input.span(),
                "bitflag serde representation flags are mutually exclusive",
            )),
            (Some(repr), None) => Ok(Some(repr)),
            (None, _) => {
                Ok(self.bit.has(BitFlag::Serde).then_some(SerdeRepr::Auto))
            }
        };
    }

    fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::Konst => {
                self.konst = rest.parse()?;
            }
            Key::Enforcement => {
                let span = rest.span();
                self.enforcement = Some((zz::parse_choice(rest)?, span));
            }
            Key::UnsafeCode => {
                let span = rest.span();
                self.unsafe_code = Some((zz::parse_choice(rest)?, span));
            }
            Key::Repr => {
                let repr: Ident = rest.parse()?;
                self.repr = N::of(&repr.to_string());
                if self.repr.is_none() {
                    return repr.fail("repr must be a Rust numeric type");
                }
            }
            Key::With => self.settings.parse(rest, true, &GRAMMAR)?,
            Key::Without => self.settings.parse(rest, false, &GRAMMAR)?,
            Key::Friend => self.friends = BITFLAG_ROOT.parse_list(rest)?,
            Key::Tree => {
                self.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
            }
            Key::Suffix => {
                let as_str: syn::LitStr = rest.parse()?;
                if as_str.value().is_empty() {
                    self.suffix = "".to_string();
                }
                else {
                    let as_idn: Ident = syn::parse_str(&as_str.value())?;
                    self.suffix = as_idn.to_string();
                }
            }
            Key::Integral => {
                let content;
                let _ = bracketed!(content in rest);
                *self.int = parse_integral(&content)?;
            }
            Key::ValueName => {
                let as_str: syn::LitStr = rest.parse()?;
                let as_idn: Ident = syn::parse_str(&as_str.value())?;
                self.value_name = as_idn.to_string();
            }
            Key::HideIn => self.hide_in = rest.parse()?,
            Key::RtPath => {
                let path: syn::Path = rest.parse()?;
                self.rt_path = Some(quote! { #path });
            }
            Key::Noun | Key::Message => {
                return self.wording.parse_attr(attr, rest);
            }
            _ => return Ok(false),
        };

        return Ok(true);
    }
}

/// The nested `integral = [..]` configuration (also `[]` when absent): the
/// default profile, resolved, without facets, `produce`, `non_zero`, narrow
/// or pattern storage, `Neg` or a domain that excludes zero.
fn parse_integral(content: ParseStream) -> syn::Result<integral_cfg::Cfg> {
    let mut int = integral_cfg::Cfg::parse_with_konst_unresolved(content)?;
    if int.facets_present() {
        return content
            .span()
            .fail("bitflag integral configuration does not support facets");
    }
    if !int.ty_out.is_self() {
        return int
            .ty_out
            .my_span()
            .fail("bitflag integral configuration does not support produce");
    }
    if !int.profile.is_default() {
        return content.span().fail(
            "bitflag integral configuration only supports the default profile",
        );
    }
    int.resolve()?;
    if int.non_zero == integral_cfg::NonZeroPolicy::Require {
        return content.span().fail(
            "bitflag integral configuration does not support `non_zero`",
        );
    }
    if int.validation.domain_excludes_zero() {
        return content
            .span()
            .fail("bitflag integral domain must include zero");
    }
    if int.requires_non_zero_storage() {
        return content
            .span()
            .fail("bitflag integral configuration cannot use nonzero storage");
    }
    if let Some((true, span)) = int.explicit_flag(IntegralFlag::NarrowStorage) {
        return span.fail(
            "bitflag value types keep the enum's representation; remove \
            `narrow_storage`",
        );
    }
    if let Some((true, span)) = int.explicit_flag(IntegralFlag::PatternStorage)
    {
        return span.fail(
            "bitflag value types derive `Clone` and `PartialEq`, which a \
            pattern-type field does not support; remove `pattern_storage`",
        );
    }
    if let Some((true, span)) = int.explicit_flag(IntegralFlag::Rt) {
        return span
            .fail("`rt` belongs on the bitflag root, not in integral = [..]");
    }
    // Two's-complement negation means nothing for a set of flags; its
    // complement is `!` (ADR 0009).
    int.deny_flags(IntegralFlag::NEG, |flag| {
        let name = flag.name();
        return format!(
            "bitflag value types have no `{name}`; the complement of a set \
            of flags is `!`"
        );
    })?;
    return Ok(int);
}

// =============================================================================

/// A name bitflag generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitflagName {
    /// `FlagSeal`: the root friend protocol's seal.
    SealTrait,
    /// `FlagBit`: the root friend capability for the enum's bit operators.
    BitTrait,
    /// `conv_{snake}`: the seal's conversion.
    Conversion,
    /// `{Enum}Value`: the value type; `value_name` and `suffix` choose it.
    Value,
}

impl NameKey for BitflagName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::SealTrait => "FlagSeal".to_string(),
            Self::BitTrait => Capability::Bit.flag_ident().to_string(),
            Self::Conversion => {
                format!("conv_{}", zz_runner::snake_case_of(&owner.to_string()))
            }
            Self::Value => format!("{}Value", owner.unraw()),
        };
    }

    fn default_span(
        self,
        owner: &Ident,
    ) -> Span {
        return match self {
            Self::Value => owner.span(),
            Self::SealTrait | Self::BitTrait | Self::Conversion => {
                Span::call_site()
            }
        };
    }
}

pub(crate) type BitFlags = Flags<BitFlag>;

/// A bitflag `with`/`without` flag.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitFlag {
    Clone,
    Copy,
    Hash,
    Debug,
    MakeValue,
    ImplValue,
    Display,
    Repr,
    Rt,
    Serde,
    SerdeWithAuto,
    SerdeWithName,
    SerdeWithValue,
}

impl Flag for BitFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Clone, "clone"),
        FlagRow::on(Self::Copy, "copy"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::on(Self::MakeValue, "make_value"),
        FlagRow::on(Self::ImplValue, "impl_value"),
        FlagRow::off(Self::Display, "display"),
        FlagRow::on(Self::Repr, "repr"),
        FlagRow::off(Self::Rt, "rt"),
        FlagRow::off(Self::Serde, "serde"),
        FlagRow::off(Self::SerdeWithAuto, "serde_with_auto"),
        FlagRow::off(Self::SerdeWithName, "serde_with_name"),
        FlagRow::off(Self::SerdeWithValue, "serde_with_value"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = <BitFlag as Flag>::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].flag as usize == index);
        index += 1;
    }
};
